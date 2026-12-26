//! La base de datos del servicio: conexión, migraciones y comprobación.

use std::time::Duration;

use sqlx::migrate::MigrateError;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{ConnectOptions, Connection};
use tokio::sync::OnceCell;

const CONEXIONES_MAXIMAS: u32 = 10;

#[derive(Debug, thiserror::Error)]
pub enum ErrorBase {
    #[error("la base de datos no contestó en {0:?}")]
    Plazo(Duration),
    #[error("no se pudo usar la base de datos: {0}")]
    Conexion(#[from] sqlx::Error),
    #[error("no se pudo poner al día la base de datos: {0}")]
    Migracion(#[from] MigrateError),
}

pub struct BaseDeDatos {
    opciones: PgConnectOptions,
    plazo: Duration,
    pool: PgPool,
    al_dia: OnceCell<()>,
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
            al_dia: OnceCell::new(),
        }
    }

    /// Si la base responde y está al día en este momento; si le faltan migraciones, las aplica.
    pub async fn comprobar(&self) -> Result<(), ErrorBase> {
        // Una conexión propia, nunca del pool: si la red se cuelga, al vencer el plazo se suelta
        // y el pool no se agota.
        let comprobacion = async {
            let mut conexion = self.opciones.connect().await?;
            // `run_direct` y no `run`: con `run`, el futuro no se puede enviar entre hilos y la
            // ruta no compila (sqlx lo tiene para eso).
            sqlx::migrate!("../migrations")
                .run_direct(None, &mut conexion, false)
                .await?;
            conexion.close().await?;
            Ok(())
        };
        tokio::time::timeout(self.plazo, comprobacion)
            .await
            .map_err(|_| ErrorBase::Plazo(self.plazo))?
    }

    /// La única puerta a los datos: entrega el pool cuando la base ha estado al día una vez.
    pub async fn conexiones(&self) -> Result<&PgPool, ErrorBase> {
        self.al_dia.get_or_try_init(|| self.comprobar()).await?;
        Ok(&self.pool)
    }
}

#[cfg(test)]
mod tests {
    use proptest::test_runner::{Config, TestRunner};
    use sqlx::{AssertSqlSafe, PgConnection, Row};
    use tokio::net::TcpListener;
    use tokio::runtime::Handle;

    use super::*;

    // Holgado: en estas pruebas la base contesta, y el plazo no debe decidir nada.
    const PLAZO: Duration = Duration::from_secs(30);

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
        let oyente = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let puerto = oyente.local_addr().unwrap().port();
        tokio::spawn(async move {
            let mut abiertas = Vec::new();
            loop {
                abiertas.push(oyente.accept().await.unwrap());
            }
        });
        let opciones = PgConnectOptions::new().host("127.0.0.1").port(puerto);
        let base = BaseDeDatos::nueva(opciones, Duration::from_millis(50));

        for _ in 0..=CONEXIONES_MAXIMAS {
            assert!(matches!(base.comprobar().await, Err(ErrorBase::Plazo(_))));
            assert!(matches!(base.conexiones().await, Err(ErrorBase::Plazo(_))));
        }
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
