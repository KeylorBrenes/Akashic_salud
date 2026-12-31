use super::*;
use crate::base::base_de_datos::ErrorBase;
use chrono::DateTime;
use dominio::fuentes::{Dato, Dispositivo, Lectura, Medicion};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

#[sqlx::test(migrations = false)]
async fn guardar_configura_diez_segundos_para_el_turno(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = BaseDeDatos::nueva(opciones, Duration::from_secs(15));
    let pool = base.conexiones().await.unwrap();
    sqlx::raw_sql(
        "
        CREATE TABLE espera_observada (plazo interval NOT NULL);
        CREATE FUNCTION anotar_espera() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            INSERT INTO espera_observada VALUES (current_setting('lock_timeout')::interval);
            RETURN NEW;
        END $$;
        CREATE TRIGGER anotar_espera AFTER INSERT ON lecturas
            FOR EACH ROW EXECUTE FUNCTION anotar_espera();
        ",
    )
    .execute(pool)
    .await
    .unwrap();

    let fecha = DateTime::UNIX_EPOCH.fixed_offset();
    guardar(&base, &lote(1), fecha).await.unwrap();
    let segundos: f64 = sqlx::query_scalar(
        "SELECT extract(epoch FROM plazo)::double precision FROM espera_observada",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(segundos, 10.0);
}

async fn esperando(base: &BaseDeDatos, turno: i64) {
    let pool = base.conexiones().await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let bloqueada: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT FROM pg_locks WHERE locktype = 'advisory'
                    AND classid = 0 AND objid::bigint = $1 AND objsubid = 1 AND NOT granted
                    AND database = (SELECT oid FROM pg_database WHERE datname = current_database()))",
            ).bind(turno).fetch_one(pool).await.unwrap();
            if bloqueada { break; }
            tokio::task::yield_now().await;
        }
    }).await.expect("el guardado llegó al bloqueo");
}

#[sqlx::test(migrations = false)]
async fn el_guardado_sigue_cuando_se_libera_el_turno(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = BaseDeDatos::nueva(opciones, Duration::from_secs(15));
    let mut control = base.conexiones().await.unwrap().begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(TURNO)
        .execute(&mut *control)
        .await
        .unwrap();
    let lote = lote(1);
    let fecha = DateTime::UNIX_EPOCH.fixed_offset();
    let mut guardado = std::pin::pin!(guardar(&base, &lote, fecha));
    tokio::select! {
        _ = &mut guardado => panic!("el guardado terminó con el turno ocupado"),
        () = esperando(&base, TURNO) => {}
    }
    assert_eq!(contar(&base).await, 0);
    control.rollback().await.unwrap();
    assert_eq!(guardado.await.unwrap().nuevas, 1);
}

#[sqlx::test(migrations = false)]
async fn un_fallo_y_una_cancelacion_revierten_el_lote(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = BaseDeDatos::nueva(opciones, Duration::from_secs(15));
    let pool = base.conexiones().await.unwrap();
    let lote = lote(2);
    let fecha = DateTime::UNIX_EPOCH.fixed_offset();
    sqlx::raw_sql(
        "
        CREATE FUNCTION probar_escritura() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            IF NEW.momento > 'epoch'::timestamptz THEN
                IF pg_try_advisory_xact_lock(300003) THEN
                    RAISE EXCEPTION 'fallo de prueba';
                END IF;
                PERFORM pg_advisory_xact_lock(300003);
            END IF;
            RETURN NEW;
        END $$;
        CREATE TRIGGER probar_escritura AFTER INSERT ON lecturas
            FOR EACH ROW EXECUTE FUNCTION probar_escritura();
    ",
    )
    .execute(pool)
    .await
    .unwrap();
    assert!(matches!(
        guardar(&base, &lote, fecha).await,
        Err(ErrorLecturas::Base(_))
    ));
    assert_eq!(contar(&base).await, 0);
    let mut control = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(300003)")
        .execute(&mut *control)
        .await
        .unwrap();
    tokio::select! {
        _ = guardar(&base, &lote, fecha) => panic!("terminó la escritura bloqueada"),
        () = esperando(&base, 300003) => {}
    }
    control.rollback().await.unwrap();
    sqlx::query("DROP TRIGGER probar_escritura ON lecturas")
        .execute(pool)
        .await
        .unwrap();
    assert_eq!(contar(&base).await, 0);
    assert_eq!(guardar(&base, &lote, fecha).await.unwrap().nuevas, 2);
}

fn lote(cantidad: i64) -> Lote {
    Lote {
        via: "manual".into(),
        archivo: "a".into(),
        descartes: Vec::new(),
        lecturas: (0..cantidad)
            .map(|i| Lectura {
                dispositivo: Dispositivo::nuevo("Reloj").unwrap(),
                dato: Dato::Medicion(
                    Medicion::pulso(
                        DateTime::from_timestamp_micros(i).unwrap().fixed_offset(),
                        70.0,
                    )
                    .unwrap(),
                ),
            })
            .collect(),
    }
}

#[sqlx::test(migrations = false)]
async fn dos_guardados_simultaneos_de_ocho_mil_no_duplican(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = BaseDeDatos::nueva(opciones, Duration::from_secs(15));
    let lote = lote(8000);
    let fecha = DateTime::UNIX_EPOCH.fixed_offset();
    fn enviar<T: Send>(futuro: T) -> T {
        futuro
    }
    let (a, b) = tokio::join!(
        enviar(guardar(&base, &lote, fecha)),
        guardar(&base, &lote, fecha)
    );
    let a = a.unwrap();
    let b = b.unwrap();
    assert!(matches!(
        (a.nuevas, a.repetidas, b.nuevas, b.repetidas),
        (8000, 0, 0, 8000) | (0, 8000, 8000, 0)
    ));
    assert_eq!(a.corregidas + b.corregidas, 0);
    assert_eq!(contar(&base).await, 8000);
}

async fn contar(base: &BaseDeDatos) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM lecturas")
        .fetch_one(base.conexiones().await.unwrap())
        .await
        .unwrap()
}

#[sqlx::test(migrations = false)]
async fn un_turno_ocupado_vence_y_se_puede_reintentar(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = BaseDeDatos::nueva(opciones, Duration::from_secs(15));
    let mut control = base.conexiones().await.unwrap().begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(TURNO)
        .execute(&mut *control)
        .await
        .unwrap();
    let lote = lote(1);
    let fecha = DateTime::UNIX_EPOCH.fixed_offset();
    let error = guardar_con_espera(&base, &lote, fecha, Duration::from_millis(100))
        .await
        .unwrap_err();
    let ErrorLecturas::Base(ErrorBase::Conexion(sqlx::Error::Database(causa))) = error else {
        panic!("se esperaba un error de bloqueo de la base");
    };
    assert_eq!(causa.code().as_deref(), Some("55P03"));
    assert_eq!(contar(&base).await, 0);
    control.rollback().await.unwrap();
    assert_eq!(guardar(&base, &lote, fecha).await.unwrap().nuevas, 1);
}
