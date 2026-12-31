#[cfg(test)]
mod pruebas;
use std::collections::HashMap;
use std::time::Duration;

use dominio::fuentes::{Lote, Momento};
use dominio::lecturas::{Clave, Registro, fusionar, registros};
use sqlx::PgConnection;

use super::fila::{Fila, nombre_campo};
use super::{ErrorLecturas, Guardado};
use crate::base::base_de_datos::BaseDeDatos;

const TURNO: i64 = 300_002;
const ESPERA: Duration = Duration::from_secs(10);

/// Guarda las lecturas de un archivo en una transacción.
pub async fn guardar(
    base: &BaseDeDatos,
    lote: &Lote,
    fecha: Momento,
) -> Result<Guardado, ErrorLecturas> {
    guardar_con_espera(base, lote, fecha, ESPERA).await
}

async fn guardar_con_espera(
    base: &BaseDeDatos,
    lote: &Lote,
    fecha: Momento,
    espera: Duration,
) -> Result<Guardado, ErrorLecturas> {
    let entrantes = registros(&lote.lecturas, fecha)?;
    if entrantes.is_empty() {
        return Ok(Guardado::default());
    }
    let mut tx = base.conexiones().await?.begin().await?;
    // El tercer argumento limita el ajuste a esta transacción, como SET LOCAL.
    sqlx::query!(
        "SELECT set_config('lock_timeout', $1, true)",
        format!("{}ms", espera.as_millis())
    )
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query!("SELECT 1 AS turno FROM pg_advisory_xact_lock($1)", TURNO)
        .fetch_one(&mut *tx)
        .await?;
    let previos = previos(&mut tx, &entrantes).await?;
    let fusion = fusionar(&previos, entrantes);
    if !fusion.escribir.is_empty() {
        escribir(&mut tx, lote, &fusion.escribir).await?;
    }
    tx.commit().await?;
    Ok(fusion.resultado)
}

async fn previos(
    conexion: &mut PgConnection,
    entrantes: &[Vec<Registro>],
) -> Result<HashMap<Clave, Registro>, ErrorLecturas> {
    let claves = || entrantes.iter().flatten().map(|registro| &registro.clave);
    let dispositivos: Vec<_> = claves().map(|clave| clave.dispositivo.nombre()).collect();
    let campos: Vec<_> = claves().map(|clave| nombre_campo(clave.campo)).collect();
    let momentos: Vec<_> = claves().map(|clave| clave.instante).collect();
    sqlx::query_as!(
        Fila,
        "
        SELECT DISTINCT l.dispositivo, l.campo, l.momento, l.desfase_s, l.fin,
            l.fin_desfase_s, l.valor, l.tipo, l.fecha_archivo
        FROM lecturas l JOIN UNNEST($1::text[], $2::text[], $3::timestamptz[])
            AS claves(dispositivo, campo, momento) USING (dispositivo, campo, momento)",
        &dispositivos as _,
        &campos as _,
        &momentos,
    )
    .fetch_all(conexion)
    .await?
    .iter()
    .map(|fila| {
        let registro = fila.registro()?;
        Ok((registro.clave.clone(), registro))
    })
    .collect()
}

async fn escribir(
    conexion: &mut PgConnection,
    lote: &Lote,
    registros: &[Registro],
) -> Result<(), ErrorLecturas> {
    let filas: Vec<_> = registros.iter().map(Fila::de_registro).collect();
    let dispositivos: Vec<_> = filas.iter().map(|f| f.dispositivo.as_str()).collect();
    let campos: Vec<_> = filas.iter().map(|f| f.campo.as_str()).collect();
    let momentos: Vec<_> = filas.iter().map(|f| f.momento).collect();
    let desfases: Vec<_> = filas.iter().map(|f| f.desfase_s).collect();
    let fines: Vec<_> = filas.iter().map(|f| f.fin).collect();
    let desfases_fin: Vec<_> = filas.iter().map(|f| f.fin_desfase_s).collect();
    let valores: Vec<_> = filas.iter().map(|f| f.valor).collect();
    let tipos: Vec<_> = filas.iter().map(|f| f.tipo.as_deref()).collect();
    let fechas: Vec<_> = filas.iter().map(|f| f.fecha_archivo).collect();
    sqlx::query!("
        INSERT INTO lecturas (dispositivo, campo, momento, desfase_s, fin, fin_desfase_s,
            valor, tipo, fecha_archivo, via, archivo)
        SELECT filas.*, $10, $11
        FROM UNNEST($1::text[], $2::text[], $3::timestamptz[], $4::integer[],
            $5::timestamptz[], $6::integer[], $7::float8[], $8::text[], $9::timestamptz[]) filas
        ON CONFLICT (dispositivo, campo, momento) DO UPDATE SET
            desfase_s = EXCLUDED.desfase_s, fin = EXCLUDED.fin, fin_desfase_s = EXCLUDED.fin_desfase_s,
            valor = EXCLUDED.valor, tipo = EXCLUDED.tipo, fecha_archivo = EXCLUDED.fecha_archivo,
            via = EXCLUDED.via, archivo = EXCLUDED.archivo",
        &dispositivos as _, &campos as _, &momentos, &desfases, &fines as _,
        &desfases_fin as _, &valores as _, &tipos as _, &fechas, lote.via, lote.archivo,
    ).execute(conexion).await?;
    Ok(())
}
