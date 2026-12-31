use chrono::{DateTime, FixedOffset, Utc};
use dominio::fuentes::{Dispositivo, Medicion, Momento, Periodo, TipoActividad};
use dominio::lecturas::{Campo, Clave, Contenido, Registro};

use super::ErrorLecturas;
use super::ErrorLecturas::Corrupta;

#[derive(Debug, PartialEq)]
pub(super) struct Fila {
    pub dispositivo: String,
    pub campo: String,
    pub momento: DateTime<Utc>,
    pub desfase_s: i32,
    pub fin: Option<DateTime<Utc>>,
    pub fin_desfase_s: Option<i32>,
    pub valor: Option<f64>,
    pub tipo: Option<String>,
    pub fecha_archivo: DateTime<Utc>,
}

pub(super) fn nombre_campo(campo: Campo) -> &'static str {
    match campo {
        Campo::Pulso => "pulso",
        Campo::Oxigeno => "oxigeno",
        Campo::Pasos => "pasos",
        Campo::Actividad => "actividad",
        Campo::ActividadDistancia => "actividad_distancia",
        Campo::ActividadCalorias => "actividad_calorias",
        Campo::ActividadPasos => "actividad_pasos",
        Campo::ActividadPulsoPromedio => "actividad_pulso_promedio",
        Campo::ActividadPulsoMaximo => "actividad_pulso_maximo",
    }
}

fn campo(nombre: &str) -> Result<Campo, ErrorLecturas> {
    use Campo::*;
    [
        Pulso,
        Oxigeno,
        Pasos,
        Actividad,
        ActividadDistancia,
        ActividadCalorias,
        ActividadPasos,
        ActividadPulsoPromedio,
        ActividadPulsoMaximo,
    ]
    .into_iter()
    .find(|campo| nombre_campo(*campo) == nombre)
    .ok_or(Corrupta("campo desconocido"))
}

fn nombre_tipo(tipo: TipoActividad) -> &'static str {
    match tipo {
        TipoActividad::Caminata => "caminata",
        TipoActividad::Carrera => "carrera",
        TipoActividad::Ciclismo => "ciclismo",
        TipoActividad::Otra => "otra",
    }
}

fn tipo(nombre: &str) -> Result<TipoActividad, ErrorLecturas> {
    use TipoActividad::*;
    [Caminata, Carrera, Ciclismo, Otra]
        .into_iter()
        .find(|tipo| nombre_tipo(*tipo) == nombre)
        .ok_or(Corrupta("tipo desconocido"))
}

fn momento_local(instante: DateTime<Utc>, segundos: i32) -> Result<Momento, ErrorLecturas> {
    let desfase = FixedOffset::east_opt(segundos).ok_or(Corrupta("desfase imposible"))?;
    Ok(instante.with_timezone(&desfase))
}

pub(super) fn pasos(valor: f64) -> Result<u32, ErrorLecturas> {
    if (0.0..=f64::from(u32::MAX)).contains(&valor) && valor.fract() == 0.0 {
        Ok(valor as u32)
    } else {
        Err(Corrupta("pasos imposibles"))
    }
}

impl Fila {
    pub(super) fn de_registro(registro: &Registro) -> Self {
        let (fin, valor, tipo) = match registro.contenido {
            Contenido::Valor(valor) => (None, Some(valor), None),
            Contenido::Pasos { fin, pasos } => (Some(fin), Some(f64::from(pasos)), None),
            Contenido::Actividad { fin, tipo } => (Some(fin), None, Some(nombre_tipo(tipo).into())),
        };
        Self {
            dispositivo: registro.clave.dispositivo.nombre().to_owned(),
            campo: nombre_campo(registro.clave.campo).into(),
            momento: registro.clave.instante,
            desfase_s: registro.desfase.local_minus_utc(),
            fin: fin.map(|fin| fin.to_utc()),
            fin_desfase_s: fin.map(|fin| fin.offset().local_minus_utc()),
            valor,
            tipo,
            fecha_archivo: registro.fecha.to_utc(),
        }
    }

    pub(super) fn registro(&self) -> Result<Registro, ErrorLecturas> {
        let campo = campo(&self.campo)?;
        let dispositivo =
            Dispositivo::nuevo(&self.dispositivo).map_err(|_| Corrupta("dispositivo inválido"))?;
        if dispositivo.nombre() != self.dispositivo {
            return Err(Corrupta("dispositivo inválido"));
        }
        let inicio = momento_local(self.momento, self.desfase_s)?;
        let contenido = self.contenido(campo, inicio)?;
        Ok(Registro {
            clave: Clave {
                dispositivo,
                campo,
                instante: self.momento,
            },
            desfase: *inicio.offset(),
            contenido,
            fecha: self.fecha_archivo.fixed_offset(),
        })
    }

    fn contenido(&self, campo: Campo, inicio: Momento) -> Result<Contenido, ErrorLecturas> {
        let fin = match (self.fin, self.fin_desfase_s) {
            (Some(fin), Some(desfase)) => {
                let fin = momento_local(fin, desfase)?;
                Periodo::nuevo(inicio, fin).map_err(|_| Corrupta("período inválido"))?;
                Some(fin)
            }
            (None, None) => None,
            _ => return Err(Corrupta("forma inválida")),
        };
        use Campo::*;
        match (campo, fin, self.valor, self.tipo.as_deref()) {
            (Pasos, Some(fin), Some(valor), None) => Ok(Contenido::Pasos {
                fin,
                pasos: pasos(valor)?,
            }),
            (Actividad, Some(fin), None, Some(nombre)) => Ok(Contenido::Actividad {
                fin,
                tipo: tipo(nombre)?,
            }),
            (
                Pulso
                | Oxigeno
                | ActividadDistancia
                | ActividadCalorias
                | ActividadPasos
                | ActividadPulsoPromedio
                | ActividadPulsoMaximo,
                None,
                Some(valor),
                None,
            ) => {
                match campo {
                    Pulso => {
                        Medicion::pulso(inicio, valor)
                            .map_err(|_| Corrupta("medición inválida"))?;
                    }
                    Oxigeno => {
                        Medicion::oxigeno(inicio, valor)
                            .map_err(|_| Corrupta("medición inválida"))?;
                    }
                    ActividadPasos => {
                        pasos(valor)?;
                    }
                    _ => {}
                }
                Ok(Contenido::Valor(valor))
            }
            _ => Err(Corrupta("forma inválida")),
        }
    }
}

#[cfg(test)]
mod pruebas;
