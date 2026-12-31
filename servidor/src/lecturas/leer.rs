use chrono::SubsecRound;
use dominio::fuentes::{
    Actividad, Cantidad, Dato, DatoInvalido, Lectura, Medicion, Momento, Periodo, Resumen, Senal,
};
use dominio::lecturas::{Campo, Contenido, Registro};

use super::ErrorLecturas::Corrupta;
use super::fila::{Fila, nombre_campo, pasos};
use super::{ErrorLecturas, Guardada, Origen};
use crate::base::base_de_datos::BaseDeDatos;

/// Devuelve lo guardado con inicio en [desde, hasta), por momento y dispositivo.
pub async fn guardadas(
    base: &BaseDeDatos,
    senal: Senal,
    desde: Momento,
    hasta: Momento,
) -> Result<Vec<Guardada>, ErrorLecturas> {
    use Campo::*;
    let campos: &[Campo] = match senal {
        Senal::Pulso => &[Pulso],
        Senal::Oxigeno => &[Oxigeno],
        Senal::Pasos => &[Pasos],
        Senal::Actividad => &[
            Actividad,
            ActividadDistancia,
            ActividadCalorias,
            ActividadPasos,
            ActividadPulsoPromedio,
            ActividadPulsoMaximo,
        ],
        Senal::Sueno => return Err(ErrorLecturas::SenalNoAdmitida(senal)),
    };
    let desde = desde.trunc_subsecs(6).to_utc();
    let hasta = hasta.trunc_subsecs(6).to_utc();
    if hasta <= desde {
        return Ok(Vec::new());
    }
    let nombres: Vec<_> = campos.iter().copied().map(nombre_campo).collect();
    let filas = sqlx::query!(
        "
        SELECT dispositivo, campo, momento, desfase_s, fin, fin_desfase_s, valor, tipo,
            fecha_archivo, via, archivo
        FROM lecturas WHERE campo = ANY($1) AND momento >= $2 AND momento < $3
        ORDER BY momento, dispositivo COLLATE \"C\", campo",
        &nombres as _,
        desde,
        hasta,
    )
    .fetch_all(base.conexiones().await?)
    .await?;
    let registros = filas
        .into_iter()
        .map(|f| {
            let fila = Fila {
                dispositivo: f.dispositivo,
                campo: f.campo,
                momento: f.momento,
                desfase_s: f.desfase_s,
                fin: f.fin,
                fin_desfase_s: f.fin_desfase_s,
                valor: f.valor,
                tipo: f.tipo,
                fecha_archivo: f.fecha_archivo,
            };
            let origen = Origen {
                via: f.via,
                archivo: f.archivo,
                fecha: f.fecha_archivo.fixed_offset(),
            };
            Ok((fila.registro()?, origen))
        })
        .collect::<Result<Vec<_>, ErrorLecturas>>()?;
    registros
        .chunk_by(|(a, _), (b, _)| {
            a.clave.instante == b.clave.instante && a.clave.dispositivo == b.clave.dispositivo
        })
        .map(|grupo| {
            let (principal, origen) = &grupo[0];
            let dato = dato(principal, &grupo[1..])?;
            let lectura = Lectura {
                dispositivo: principal.clave.dispositivo.clone(),
                dato,
            };
            Ok(Guardada {
                lectura,
                origen: origen.clone(),
            })
        })
        .collect()
}

fn dato(principal: &Registro, cifras: &[(Registro, Origen)]) -> Result<Dato, ErrorLecturas> {
    let inicio = principal.clave.instante.with_timezone(&principal.desfase);
    let invalido = |_: DatoInvalido| Corrupta("dato inválido");
    match principal.contenido {
        Contenido::Valor(valor) => match principal.clave.campo {
            Campo::Pulso => Medicion::pulso(inicio, valor)
                .map(Dato::Medicion)
                .map_err(invalido),
            Campo::Oxigeno => Medicion::oxigeno(inicio, valor)
                .map(Dato::Medicion)
                .map_err(invalido),
            _ => Err(Corrupta("cifra sin actividad")),
        },
        Contenido::Pasos { fin, pasos } => {
            let periodo = Periodo::nuevo(inicio, fin).map_err(invalido)?;
            Ok(Dato::Cantidad(Cantidad::pasos(periodo, pasos)))
        }
        Contenido::Actividad { fin, tipo } => {
            let periodo = Periodo::nuevo(inicio, fin).map_err(invalido)?;
            Actividad::nueva(tipo, periodo, resumen(cifras)?)
                .map(Dato::Actividad)
                .map_err(invalido)
        }
    }
}

fn resumen(cifras: &[(Registro, Origen)]) -> Result<Resumen, ErrorLecturas> {
    let mut resumen = Resumen::default();
    for (registro, _) in cifras {
        let Contenido::Valor(valor) = registro.contenido else {
            return Err(Corrupta("cifra inválida"));
        };
        match registro.clave.campo {
            Campo::ActividadDistancia => resumen.distancia_m = Some(valor),
            Campo::ActividadCalorias => resumen.calorias = Some(valor),
            Campo::ActividadPasos => resumen.pasos = Some(pasos(valor)?),
            Campo::ActividadPulsoPromedio => resumen.pulso_promedio = Some(valor),
            Campo::ActividadPulsoMaximo => resumen.pulso_maximo = Some(valor),
            _ => return Err(Corrupta("cifra inválida")),
        }
    }
    Ok(resumen)
}

#[cfg(test)]
mod pruebas;
