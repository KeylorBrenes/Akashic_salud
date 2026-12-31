use super::*;
use chrono::DateTime;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use std::time::Duration;

#[sqlx::test(migrations = false)]
async fn los_limites_se_truncan_hacia_el_pasado_al_microsegundo(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = BaseDeDatos::nueva(opciones, Duration::from_secs(10));
    let momento = DateTime::parse_from_rfc3339("1999-01-01T00:00:00Z").unwrap();
    sqlx::query(
        "INSERT INTO lecturas (dispositivo, campo, momento, desfase_s, valor, via, archivo, fecha_archivo)
         VALUES ('Reloj', 'pulso', $1, 0, 70, 'manual', 'a', $1)",
    )
    .bind(momento.to_utc())
    .execute(base.conexiones().await.unwrap())
    .await
    .unwrap();
    let desde = momento + chrono::TimeDelta::nanoseconds(500);
    let hasta = momento + chrono::TimeDelta::microseconds(1);
    let resultado = guardadas(&base, Senal::Pulso, desde, hasta).await.unwrap();
    assert_eq!(resultado.len(), 1);

    let desde = momento - chrono::TimeDelta::microseconds(1);
    let hasta = momento + chrono::TimeDelta::nanoseconds(500);
    let resultado = guardadas(&base, Senal::Pulso, desde, hasta).await.unwrap();
    assert_eq!(resultado.len(), 0);
}

#[sqlx::test(migrations = false)]
async fn una_cifra_sin_actividad_es_corrupcion(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = BaseDeDatos::nueva(opciones, Duration::from_secs(10));
    sqlx::query(
        "INSERT INTO lecturas (dispositivo, campo, momento, desfase_s, valor, via, archivo, fecha_archivo)
         VALUES ('Reloj', 'actividad_pasos', 'epoch', 0, 1, 'manual', 'a', 'epoch')",
    ).execute(base.conexiones().await.unwrap()).await.unwrap();
    let desde = DateTime::UNIX_EPOCH.fixed_offset();
    let hasta = DateTime::from_timestamp_micros(1).unwrap().fixed_offset();
    fn enviar<T: Send>(futuro: T) -> T {
        futuro
    }
    let resultado = enviar(guardadas(&base, Senal::Actividad, desde, hasta)).await;
    assert!(matches!(
        resultado,
        Err(ErrorLecturas::Corrupta("cifra sin actividad"))
    ));
}
