//! La base de datos del servicio: conexión, migraciones y comprobación.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use sqlx::migrate::MigrateError;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{ConnectOptions, Connection};
use tokio::sync::Mutex;
use tokio::task::JoinError;
use tokio::time::Instant;

const CONEXIONES_MAXIMAS: u32 = 10;

#[derive(Debug, thiserror::Error)]
pub enum ErrorBase {
    #[error("la base de datos no contestó en {0:?}")]
    Plazo(Duration),
    #[error("no se pudo usar la base de datos: {0}")]
    Conexion(#[from] sqlx::Error),
    #[error("no se pudo poner al día la base de datos: {0}")]
    Migracion(#[from] MigrateError),
    #[error("la comprobación de la base de datos se interrumpió: {0}")]
    Interrumpida(#[from] JoinError),
}

pub struct BaseDeDatos {
    opciones: PgConnectOptions,
    plazo: Duration,
    pool: PgPool,
    // El turno para comprobar, y cuándo empezó la última comprobación que salió bien.
    ultima_lista: Arc<Mutex<Option<Instant>>>,
    // Si la base estuvo al día alguna vez.
    al_dia: AtomicBool,
}

impl BaseDeDatos {
    /// No conecta todavía: nunca falla, haya base o no.
    pub fn nueva(opciones: PgConnectOptions, plazo: Duration) -> Self {
        let pool = PgPoolOptions::new()
            .max_connections(CONEXIONES_MAXIMAS)
            .acquire_timeout(plazo)
            .connect_lazy_with(opciones.clone());
        Self {
            opciones,
            plazo,
            pool,
            ultima_lista: Arc::new(Mutex::new(None)),
            al_dia: AtomicBool::new(false),
        }
    }

    /// Si la base responde y está al día en este momento; si le faltan migraciones, las aplica.
    /// Contesta dentro del plazo, contado desde la llamada, y solo hay una comprobación a la vez.
    /// Una comprobación empezada no depende de quien la pidió: sigue hasta su propio límite.
    pub async fn comprobar(&self) -> Result<(), ErrorBase> {
        let llegada = Instant::now();
        let en_turno = async {
            let mut ultima_lista = Arc::clone(&self.ultima_lista).lock_owned().await;
            // Una que empezó después de esta llamada describe la base tan bien como una propia.
            if ultima_lista.is_some_and(|inicio| inicio > llegada) {
                return Ok(());
            }
            let opciones = self.opciones.clone();
            // Medio plazo: a quien espera detrás de un intento atascado le queda la otra mitad.
            let limite = self.plazo / 2;
            // La tarea se queda con el turno: si quien la pidió vence, termina igual.
            tokio::spawn(async move {
                let inicio = Instant::now();
                tokio::time::timeout(limite, revisar(opciones, limite))
                    .await
                    .map_err(|_| ErrorBase::Plazo(limite))??;
                *ultima_lista = Some(inicio);
                Ok(())
            })
            .await?
        };
        tokio::time::timeout(self.plazo, en_turno)
            .await
            .map_err(|_| ErrorBase::Plazo(self.plazo))?
    }

    /// La única puerta a los datos: entrega el pool cuando la base ha estado al día una vez.
    pub async fn conexiones(&self) -> Result<&PgPool, ErrorBase> {
        // La marca no protege otros datos: basta `Relaxed`.
        if !self.al_dia.load(Ordering::Relaxed) {
            self.comprobar().await?;
            self.al_dia.store(true, Ordering::Relaxed);
        }
        Ok(&self.pool)
    }
}

// Una conexión propia, nunca del pool: si la red se cuelga y se abandona, el pool no se agota.
async fn revisar(opciones: PgConnectOptions, limite: Duration) -> Result<(), ErrorBase> {
    // El servidor suelta también la sesión abandonada. Para PostgreSQL, 0 es "sin límite".
    let limite_ms = limite.as_millis().max(1);
    let mut conexion = opciones
        .options([("statement_timeout", limite_ms)])
        .connect()
        .await?;
    // `run_direct` y no `run`: con `run`, el futuro no se puede enviar entre hilos y la ruta
    // no compila (sqlx lo tiene para eso).
    sqlx::migrate!("../migrations")
        .run_direct(None, &mut conexion, false)
        .await?;
    conexion.close().await?;
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::VecDeque;
    use std::sync::mpsc::{self, RecvTimeoutError};

    use proptest::prelude::{Just, Strategy, prop_oneof};
    use proptest::test_runner::{Config, TestRunner};
    use sqlx::{AssertSqlSafe, PgConnection, Row};
    use tokio::io::{AsyncReadExt, AsyncWriteExt, copy_bidirectional};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::runtime::{Builder, Handle};
    use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
    use tokio::sync::oneshot;
    use tokio::task::{JoinHandle, JoinSet, yield_now};

    use sqlx::postgres::PgSslMode;
    use tokio::time::Instant;

    use super::*;

    // Holgado: en estas pruebas la base contesta, y el plazo no debe decidir nada.
    const PLAZO: Duration = Duration::from_secs(30);

    // Una espera que, si algo va mal, hace fallar la prueba en vez de colgarla. El límite es de
    // tiempo real y lo cuenta un hilo aparte: con el reloj de Tokio en pausa, un plazo suyo se
    // cumpliría de un salto mientras se espera a la red.
    async fn con_limite<T>(espera: impl Future<Output = T>) -> T {
        let (avisar, vencido) = oneshot::channel();
        // Al soltar `_terminada`, el hilo acaba sin avisar.
        let (_terminada, fin) = mpsc::channel::<()>();
        std::thread::spawn(move || {
            if fin.recv_timeout(Duration::from_secs(5)) == Err(RecvTimeoutError::Timeout) {
                avisar.send(()).ok();
            }
        });
        tokio::select! {
            resultado = espera => resultado,
            Ok(()) = vencido => panic!("la espera no terminó"),
        }
    }

    /// Un servidor TCP local que entrega cada conexión a la prueba. Mientras la prueba no la saque
    /// del canal, está muda: aceptada y sin un solo byte de respuesta.
    pub(crate) async fn oyente() -> (PgConnectOptions, UnboundedReceiver<TcpStream>) {
        let puerto_tcp = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let puerto = puerto_tcp.local_addr().unwrap().port();
        let (entregar, entrantes) = unbounded_channel();
        tokio::spawn(async move {
            while let Ok((conexion, _)) = puerto_tcp.accept().await {
                if entregar.send(conexion).is_err() {
                    break;
                }
            }
        });
        let opciones = PgConnectOptions::new().host("127.0.0.1").port(puerto);
        (opciones, entrantes)
    }

    // El mismo oyente, con las credenciales y la base de `destino`: para ponerse en medio.
    async fn intermediario(
        destino: &PgConnectOptions,
    ) -> (PgConnectOptions, UnboundedReceiver<TcpStream>) {
        let (opciones, entrantes) = oyente().await;
        let puerto = opciones.get_port();
        (destino.clone().host("127.0.0.1").port(puerto), entrantes)
    }

    fn pasar(mut cliente: TcpStream, destino: &PgConnectOptions) {
        let direccion = (destino.get_host().to_owned(), destino.get_port());
        tokio::spawn(async move {
            let mut servidor = TcpStream::connect(direccion).await.unwrap();
            // Un corte de cualquiera de los lados es parte de la prueba.
            copy_bidirectional(&mut cliente, &mut servidor).await.ok();
        });
    }

    // Comprueba con el intermediario abierto: deja pasar a la base cada conexión que llegue antes
    // de la respuesta, incluida la rezagada de quien ya venció.
    async fn comprobar_pasando(
        base: &BaseDeDatos,
        entrantes: &mut UnboundedReceiver<TcpStream>,
        destino: &PgConnectOptions,
    ) -> Result<(), ErrorBase> {
        let comprobacion = base.comprobar();
        tokio::pin!(comprobacion);
        con_limite(async {
            loop {
                tokio::select! {
                    resultado = &mut comprobacion => return resultado,
                    Some(conexion) = entrantes.recv() => pasar(conexion, destino),
                }
            }
        })
        .await
    }

    // Una llamada que debe vencer: cuánto tardó desde que se hizo.
    async fn vencer(base: Arc<BaseDeDatos>, por_conexiones: bool) -> Duration {
        let desde = Instant::now();
        let resultado = if por_conexiones {
            base.conexiones().await.map(drop)
        } else {
            base.comprobar().await
        };
        assert!(
            matches!(resultado, Err(ErrorBase::Plazo(_))),
            "{resultado:?}"
        );
        desde.elapsed()
    }

    fn a_la_vez(base: &Arc<BaseDeDatos>, cuantas: usize) -> Vec<JoinHandle<Duration>> {
        (0..cuantas)
            .map(|i| tokio::spawn(vencer(Arc::clone(base), i % 2 == 0)))
            .collect()
    }

    // El reloj en pausa avanza por milisegundos enteros.
    async fn tardo(llamada: JoinHandle<Duration>, esperado: Duration) {
        let tardo = con_limite(llamada).await.unwrap();
        assert!(
            tardo >= esperado && tardo <= esperado + Duration::from_millis(1),
            "{tardo:?}"
        );
    }

    async fn todas_en_su_plazo(llamadas: Vec<JoinHandle<Duration>>, plazo: Duration) {
        for llamada in llamadas {
            tardo(llamada, plazo).await;
        }
    }

    // La primera tiene el turno y lo suelta a medio plazo; el resto agota el suyo.
    async fn la_del_turno_a_medio_plazo(mut llamadas: Vec<JoinHandle<Duration>>, plazo: Duration) {
        tardo(llamadas.remove(0), plazo / 2).await;
        todas_en_su_plazo(llamadas, plazo).await;
    }

    // Ejecuta una orden desde la base de administración, fuera de la base de la prueba.
    async fn administrar(opciones: &PgConnectOptions, orden: String) {
        let mut admin = opciones
            .clone()
            .database("postgres")
            .connect()
            .await
            .unwrap();
        sqlx::raw_sql(AssertSqlSafe(orden))
            .execute(&mut admin)
            .await
            .unwrap();
    }

    fn nombre(opciones: &PgConnectOptions) -> &str {
        opciones.get_database().unwrap()
    }

    async fn disponible(opciones: &PgConnectOptions, si: bool) {
        let base = nombre(opciones);
        administrar(
            opciones,
            format!("ALTER DATABASE \"{base}\" ALLOW_CONNECTIONS {si}"),
        )
        .await;
        if !si {
            let orden = format!(
                "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = '{base}'"
            );
            administrar(opciones, orden).await;
        }
    }

    async fn al_dia(conexion: &mut PgConnection) -> bool {
        let fila = sqlx::query("SELECT to_regclass('_sqlx_migrations') IS NOT NULL")
            .fetch_one(conexion)
            .await
            .unwrap();
        fila.get(0)
    }

    #[sqlx::test(migrations = false)]
    async fn dos_comprobaciones_a_la_vez_dejan_la_base_al_dia(
        _: PgPoolOptions,
        opciones: PgConnectOptions,
    ) {
        let base = BaseDeDatos::nueva(opciones.clone(), PLAZO);
        let (una, otra) = tokio::join!(base.comprobar(), base.comprobar());
        una.unwrap();
        otra.unwrap();
        assert!(al_dia(&mut opciones.connect().await.unwrap()).await);
    }

    #[sqlx::test(migrations = false)]
    async fn cada_comprobacion_describe_la_base_de_ese_momento(
        _: PgPoolOptions,
        opciones: PgConnectOptions,
    ) {
        let manija = Handle::current();
        let resultado = tokio::task::spawn_blocking(move || {
            let base = manija.block_on(async { BaseDeDatos::nueva(opciones.clone(), PLAZO) });
            let secuencias = proptest::collection::vec(proptest::bool::ANY, 1..8);
            let ajustes = Config {
                cases: 12,
                failure_persistence: None,
                ..Config::default()
            };
            let resultado = TestRunner::new(ajustes).run(&secuencias, |secuencia| {
                for hay_base in secuencia {
                    let lista = manija.block_on(async {
                        disponible(&opciones, hay_base).await;
                        base.comprobar().await.is_ok()
                    });
                    proptest::prop_assert_eq!(lista, hay_base);
                }
                Ok(())
            });
            manija.block_on(disponible(&opciones, true));
            resultado
        })
        .await
        .unwrap();
        resultado.unwrap();
    }

    #[sqlx::test(migrations = false)]
    async fn una_base_recreada_vacia_vuelve_a_estar_al_dia(
        _: PgPoolOptions,
        opciones: PgConnectOptions,
    ) {
        let base = BaseDeDatos::nueva(opciones.clone(), PLAZO);
        base.comprobar().await.unwrap();
        let datos = nombre(&opciones);
        administrar(&opciones, format!("DROP DATABASE \"{datos}\" WITH (FORCE)")).await;
        assert!(base.comprobar().await.is_err());
        administrar(&opciones, format!("CREATE DATABASE \"{datos}\"")).await;

        base.comprobar().await.unwrap();
        assert!(al_dia(&mut opciones.connect().await.unwrap()).await);
    }

    #[sqlx::test(migrations = false)]
    async fn conexiones_falla_sin_base_y_funciona_cuando_aparece(
        _: PgPoolOptions,
        opciones: PgConnectOptions,
    ) {
        let base = BaseDeDatos::nueva(opciones.clone(), PLAZO);
        disponible(&opciones, false).await;
        assert!(base.conexiones().await.is_err());

        disponible(&opciones, true).await;
        let pool = base.conexiones().await.unwrap();
        assert!(al_dia(&mut pool.acquire().await.unwrap()).await);
    }

    #[tokio::test]
    async fn una_base_muda_vence_el_plazo_sin_agotar_el_pool() {
        let (opciones, _mudas) = oyente().await;
        let base = BaseDeDatos::nueva(opciones, Duration::from_millis(50));

        for _ in 0..=CONEXIONES_MAXIMAS {
            assert!(matches!(base.comprobar().await, Err(ErrorBase::Plazo(_))));
            assert!(matches!(base.conexiones().await, Err(ErrorBase::Plazo(_))));
        }
    }

    #[tokio::test(start_paused = true)]
    async fn cada_llamada_vence_en_su_propio_plazo() {
        let (opciones, _mudas) = oyente().await;
        let base = Arc::new(BaseDeDatos::nueva(opciones, PLAZO));

        let primeras = a_la_vez(&base, 20);
        yield_now().await;
        tokio::time::advance(PLAZO / 2).await;
        let tardia = a_la_vez(&base, 2);

        la_del_turno_a_medio_plazo(primeras, PLAZO).await;
        todas_en_su_plazo(tardia, PLAZO).await;
    }

    // Contesta el saludo de PostgreSQL a un cuarto del plazo y después enmudece.
    #[tokio::test(start_paused = true)]
    async fn enmudecer_tras_el_saludo_no_reinicia_el_plazo() {
        let (opciones, mut entrantes) = oyente().await;
        let base = Arc::new(BaseDeDatos::nueva(
            opciones.ssl_mode(PgSslMode::Disable),
            PLAZO,
        ));
        let servidor = tokio::spawn(async move {
            let mut conexion = entrantes.recv().await.unwrap();
            let mut saludo = [0; 1024];
            let leidos = conexion.read(&mut saludo).await.unwrap();
            // El servidor recibe como límite el del intento: medio plazo.
            let saludo = String::from_utf8_lossy(&saludo[..leidos]);
            assert!(saludo.contains("statement_timeout=15000"), "{saludo:?}");
            tokio::time::advance(PLAZO / 4).await;
            // AuthenticationOk y ReadyForQuery.
            conexion
                .write_all(b"R\0\0\0\x08\0\0\0\0Z\0\0\0\x05I")
                .await
                .unwrap();
            // La primera orden llega: el saludo se completó.
            assert!(conexion.read(&mut [0; 1024]).await.unwrap() > 0);
            (conexion, entrantes)
        });

        la_del_turno_a_medio_plazo(a_la_vez(&base, 6), PLAZO).await;
        con_limite(servidor).await.unwrap();
    }

    #[sqlx::test(migrations = false)]
    async fn enmudecer_despues_de_estar_sana_vence_en_el_plazo(
        _: PgPoolOptions,
        destino: PgConnectOptions,
    ) {
        let (opciones, mut entrantes) = intermediario(&destino).await;
        let base = Arc::new(BaseDeDatos::nueva(opciones, PLAZO));
        comprobar_pasando(&base, &mut entrantes, &destino)
            .await
            .unwrap();

        tokio::time::pause();
        let llamadas = (0..6)
            .map(|_| tokio::spawn(vencer(Arc::clone(&base), false)))
            .collect();
        la_del_turno_a_medio_plazo(llamadas, PLAZO).await;

        tokio::time::resume();
        comprobar_pasando(&base, &mut entrantes, &destino)
            .await
            .unwrap();
    }

    // Deja pasar todo hasta que el cliente nombra la tabla de migraciones; ahí enmudece y devuelve
    // las dos conexiones, abiertas.
    async fn enmudecer_en_la_puesta_al_dia(
        mut cliente: TcpStream,
        destino: &PgConnectOptions,
    ) -> (TcpStream, TcpStream) {
        let direccion = (destino.get_host(), destino.get_port());
        let mut servidor = TcpStream::connect(direccion).await.unwrap();
        let (mut del_cliente, mut del_servidor) = ([0; 8192], [0; 8192]);
        loop {
            tokio::select! {
                leidos = cliente.read(&mut del_cliente) => {
                    let mensaje = &del_cliente[..leidos.unwrap()];
                    assert!(!mensaje.is_empty(), "el cliente cerró antes de la puesta al día");
                    let tabla = b"_sqlx_migrations";
                    if mensaje.windows(tabla.len()).any(|trozo| trozo == tabla) {
                        return (cliente, servidor);
                    }
                    servidor.write_all(mensaje).await.unwrap();
                }
                leidos = servidor.read(&mut del_servidor) => {
                    cliente.write_all(&del_servidor[..leidos.unwrap()]).await.unwrap();
                }
            }
        }
    }

    #[sqlx::test(migrations = false)]
    async fn enmudecer_con_la_puesta_al_dia_empezada_no_reinicia_el_plazo(
        _: PgPoolOptions,
        destino: PgConnectOptions,
    ) {
        let (opciones, mut entrantes) = intermediario(&destino).await;
        let base = Arc::new(BaseDeDatos::nueva(opciones, PLAZO));
        let mut llamadas = a_la_vez(&base, 6);
        let conexion = con_limite(entrantes.recv()).await.unwrap();
        let _abiertas = con_limite(enmudecer_en_la_puesta_al_dia(conexion, &destino)).await;
        // Hasta aquí el reloj es el de verdad: por eso las cotas tienen holgura.
        tokio::time::pause();
        let holgura = Duration::from_secs(1);

        let primera = con_limite(llamadas.remove(0)).await.unwrap();
        assert!(primera >= PLAZO / 2 && primera < PLAZO, "{primera:?}");
        for llamada in llamadas {
            let tardo = con_limite(llamada).await.unwrap();
            assert!(tardo >= PLAZO && tardo < PLAZO + holgura, "{tardo:?}");
        }
    }

    // Con menos de 1 ms de límite, el servidor no puede recibir 0, que es "sin límite".
    #[tokio::test]
    async fn el_limite_que_recibe_el_servidor_es_de_1_ms_como_minimo() {
        let (opciones, mut entrantes) = oyente().await;
        let opciones = opciones.ssl_mode(PgSslMode::Disable);
        let revision = tokio::spawn(revisar(opciones, Duration::from_micros(750)));
        let mut conexion = con_limite(entrantes.recv()).await.unwrap();
        let mut saludo = [0; 1024];
        let leidos = con_limite(conexion.read(&mut saludo)).await.unwrap();
        let saludo = String::from_utf8_lossy(&saludo[..leidos]);
        assert!(saludo.contains("statement_timeout=1"), "{saludo:?}");
        revision.abort();
    }

    #[sqlx::test(migrations = false)]
    async fn una_conexion_muerta_no_deja_sin_tiempo_a_quien_pregunta_despues(
        _: PgPoolOptions,
        destino: PgConnectOptions,
    ) {
        let (opciones, mut entrantes) = intermediario(&destino).await;
        let base = Arc::new(BaseDeDatos::nueva(opciones, PLAZO));
        tokio::time::pause();
        let primera = tokio::spawn(vencer(Arc::clone(&base), false));
        // Nunca contesta y sigue abierta; las conexiones siguientes sí llegan a la base.
        let _muda = con_limite(entrantes.recv()).await.unwrap();
        let segunda = comprobar_pasando(&base, &mut entrantes, &destino);
        let soltar_el_turno = async {
            // El reloj en pausa salta solo hasta el fin de la primera.
            tardo(primera, PLAZO / 2).await;
            // Con la base de verdad no se puede usar el reloj en pausa: saltaría sus esperas.
            tokio::time::resume();
        };

        // `biased`: la segunda entra en la cola antes de que la primera suelte el turno.
        let (resultado, ()) = tokio::join!(biased; segunda, soltar_el_turno);

        resultado.unwrap();
    }

    #[sqlx::test(migrations = false)]
    async fn cancelar_a_quien_tiene_el_turno_no_deja_nada_roto(
        _: PgPoolOptions,
        destino: PgConnectOptions,
    ) {
        let (opciones, mut entrantes) = intermediario(&destino).await;
        let base = Arc::new(BaseDeDatos::nueva(opciones, PLAZO));
        tokio::time::pause();
        let primera = tokio::spawn(vencer(Arc::clone(&base), false));
        let _muda = con_limite(entrantes.recv()).await.unwrap();
        let resto = a_la_vez(&base, 4);
        yield_now().await;
        primera.abort();
        todas_en_su_plazo(resto, PLAZO).await;

        tokio::time::resume();
        comprobar_pasando(&base, &mut entrantes, &destino)
            .await
            .unwrap();
    }

    #[sqlx::test(migrations = false)]
    async fn tras_un_corte_con_preguntas_continuas_la_comprobacion_termina(
        _: PgPoolOptions,
        destino: PgConnectOptions,
    ) {
        let (opciones, mut entrantes) = intermediario(&destino).await;
        let base = Arc::new(BaseDeDatos::nueva(opciones, PLAZO));
        tokio::time::pause();
        let segundo = Duration::from_secs(1);
        // Dos comprobaciones atascadas seguidas, y detrás una llamada a la que casi no le quedará
        // plazo cuando le toque el turno.
        let atascadas = a_la_vez(&base, 2);
        let _primera_muda = con_limite(entrantes.recv()).await.unwrap();
        tokio::time::advance(segundo).await;
        let casi_vencida = tokio::spawn(vencer(Arc::clone(&base), false));
        yield_now().await;
        tokio::time::advance(PLAZO / 2 - 2 * segundo).await;
        let detras = tokio::spawn({
            let base = Arc::clone(&base);
            async move { base.comprobar().await }
        });
        let _segunda_muda = con_limite(entrantes.recv()).await.unwrap();
        // La base ya está sana, pero tarda más que lo que le queda a quien tomó el turno.
        let lenta = con_limite(entrantes.recv()).await.unwrap();
        for llamada in atascadas {
            con_limite(llamada).await.unwrap();
        }
        tardo(casi_vencida, PLAZO).await;
        tokio::time::resume();
        pasar(lenta, &destino);

        con_limite(detras).await.unwrap().unwrap();
        assert!(entrantes.try_recv().is_err());
    }

    #[sqlx::test(migrations = false)]
    async fn muchas_comprobaciones_a_la_vez_abren_a_lo_sumo_dos_sesiones(
        _: PgPoolOptions,
        opciones: PgConnectOptions,
    ) {
        let mut conexion = opciones.connect().await.unwrap();
        sqlx::raw_sql(
            "CREATE SEQUENCE sesiones;
             CREATE FUNCTION contar() RETURNS event_trigger LANGUAGE plpgsql SECURITY DEFINER
             AS $$ BEGIN PERFORM nextval('sesiones'); END $$;
             CREATE EVENT TRIGGER al_entrar ON login EXECUTE FUNCTION contar();",
        )
        .execute(&mut conexion)
        .await
        .unwrap();
        let base = Arc::new(BaseDeDatos::nueva(opciones.clone(), PLAZO));

        let mut llamadas = JoinSet::new();
        for _ in 0..50 {
            let base = Arc::clone(&base);
            llamadas.spawn(async move { base.comprobar().await });
        }
        for resultado in con_limite(llamadas.join_all()).await {
            resultado.unwrap();
        }

        assert!(al_dia(&mut conexion).await);
        let abiertas: i64 = sqlx::query_scalar(
            "SELECT CASE WHEN is_called THEN last_value ELSE 0 END FROM sesiones",
        )
        .fetch_one(&mut conexion)
        .await
        .unwrap();
        assert!((1..=2).contains(&abiertas), "{abiertas}");
    }

    #[sqlx::test(migrations = false)]
    async fn una_comprobacion_abandonada_no_deja_su_sesion_en_el_servidor(
        _: PgPoolOptions,
        opciones: PgConnectOptions,
    ) {
        BaseDeDatos::nueva(opciones.clone(), PLAZO)
            .comprobar()
            .await
            .unwrap();
        let mut retiene = opciones.connect().await.unwrap();
        sqlx::raw_sql("BEGIN; LOCK TABLE _sqlx_migrations IN ACCESS EXCLUSIVE MODE")
            .execute(&mut retiene)
            .await
            .unwrap();

        let base = BaseDeDatos::nueva(opciones.clone(), Duration::from_millis(500));
        for _ in 0..3 {
            assert!(matches!(base.comprobar().await, Err(ErrorBase::Plazo(_))));
        }

        // El servidor las suelta por su cuenta: se le pregunta hasta que solo quede quien retiene.
        let solo_queda_una = async {
            let mut observador = opciones
                .clone()
                .database("postgres")
                .connect()
                .await
                .unwrap();
            loop {
                let sesiones: i64 =
                    sqlx::query_scalar("SELECT count(*) FROM pg_stat_activity WHERE datname = $1")
                        .bind(nombre(&opciones))
                        .fetch_one(&mut observador)
                        .await
                        .unwrap();
                if sesiones == 1 {
                    break;
                }
            }
        };
        tokio::time::timeout(PLAZO, solo_queda_una).await.unwrap();
        // La transacción sigue abierta: el bloqueo no se soltó para conseguirlo.
        sqlx::raw_sql("COMMIT").execute(&mut retiene).await.unwrap();
    }

    #[derive(Clone, Copy, Debug)]
    enum Paso {
        Pregunta,
        Cae,
        Vuelve,
        Termina,
    }

    // Recorre los pasos con las comprobaciones retenidas en un intermediario. Devuelve lo que
    // contestó cada pregunta y lo que dice el modelo: una comprobación describe la base de cuando
    // empezó, y su "listo" solo sirve a quien preguntó antes.
    async fn recorrer(pasos: &[Paso], destino: &PgConnectOptions) -> (Vec<bool>, Vec<bool>) {
        let (opciones, mut entrantes) = intermediario(destino).await;
        let base = Arc::new(BaseDeDatos::nueva(opciones, PLAZO));
        let mut hay_base = true;
        let mut reloj = 0;
        // La comprobación retenida: cuándo empezó, si había base y su conexión.
        let mut en_curso: Option<(usize, bool, TcpStream)> = None;
        // Quién espera respuesta y cuándo preguntó; la primera es la que está comprobando.
        let mut cola: VecDeque<(usize, usize)> = VecDeque::new();
        let mut llamadas = Vec::new();
        let mut obtenidas = Vec::new();
        let mut esperadas = Vec::new();

        let mut pendientes: VecDeque<Paso> = pasos.iter().copied().collect();
        loop {
            let paso = match pendientes.pop_front() {
                Some(paso) => paso,
                None if en_curso.is_some() => Paso::Termina,
                None => break,
            };
            match paso {
                Paso::Cae => hay_base = false,
                Paso::Vuelve => hay_base = true,
                Paso::Pregunta => {
                    reloj += 1;
                    cola.push_back((llamadas.len(), reloj));
                    let base = Arc::clone(&base);
                    llamadas.push(Some(tokio::spawn(
                        async move { base.comprobar().await.is_ok() },
                    )));
                    obtenidas.push(false);
                    esperadas.push(false);
                    yield_now().await;
                }
                Paso::Termina => {
                    let Some((inicio, habia, conexion)) = en_curso.take() else {
                        continue;
                    };
                    if habia {
                        pasar(conexion, destino);
                    } else {
                        drop(conexion);
                    }
                    let mut resueltas = vec![cola.pop_front().unwrap().0];
                    while habia && cola.front().is_some_and(|&(_, llegada)| llegada < inicio) {
                        resueltas.push(cola.pop_front().unwrap().0);
                    }
                    for i in resueltas {
                        esperadas[i] = habia;
                        obtenidas[i] = con_limite(llamadas[i].take().unwrap()).await.unwrap();
                    }
                }
            }
            if en_curso.is_none() && !cola.is_empty() {
                reloj += 1;
                let conexion = con_limite(entrantes.recv()).await.unwrap();
                en_curso = Some((reloj, hay_base, conexion));
            }
            // Nunca hay una segunda comprobación abierta.
            assert!(entrantes.try_recv().is_err());
        }
        (obtenidas, esperadas)
    }

    #[sqlx::test(migrations = false)]
    async fn ninguna_pregunta_hereda_un_listo_anterior_a_ella(
        _: PgPoolOptions,
        destino: PgConnectOptions,
    ) {
        use Paso::{Cae, Pregunta, Termina, Vuelve};

        let resultado = tokio::task::spawn_blocking(move || {
            let recorrido = |pasos: &[Paso]| {
                let entorno = Builder::new_current_thread().enable_all().build().unwrap();
                entorno.block_on(recorrer(pasos, &destino))
            };
            // El caso mínimo: la base cae mientras se comprueba y alguien pregunta después.
            let (obtenidas, _) = recorrido(&[Pregunta, Cae, Pregunta, Termina]);
            assert_eq!(obtenidas, [true, false]);

            let paso = prop_oneof![
                3 => Just(Pregunta),
                1 => Just(Cae),
                1 => Just(Vuelve),
                2 => Just(Termina),
            ];
            let ajustes = Config {
                cases: 32,
                failure_persistence: None,
                // Si las esperas vencen, cada intento de reducir el caso cuesta su límite entero.
                max_shrink_time: 5_000,
                ..Config::default()
            };
            let secuencias = proptest::collection::vec(paso.boxed(), 1..16);
            TestRunner::new(ajustes).run(&secuencias, |pasos| {
                let (obtenidas, esperadas) = recorrido(&pasos);
                proptest::prop_assert_eq!(obtenidas, esperadas);
                Ok(())
            })
        })
        .await
        .unwrap();
        resultado.unwrap();
    }

    #[sqlx::test(migrations = false)]
    async fn el_error_muestra_la_causa_sin_la_clave(_: PgPoolOptions, opciones: PgConnectOptions) {
        let base = BaseDeDatos::nueva(opciones.password("centinela-secreta"), PLAZO);
        let mensaje = base.comprobar().await.unwrap_err().to_string();
        assert!(
            mensaje.contains("password authentication failed"),
            "{mensaje}"
        );
        assert!(!mensaje.contains("centinela"), "{mensaje}");
    }
}
