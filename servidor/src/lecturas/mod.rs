use dominio::fuentes::{DatoInvalido, Lectura, Momento, Senal};
use dominio::lecturas::Rechazo;

use crate::base::base_de_datos::ErrorBase;

mod fila;
mod guardar;
mod leer;

pub use dominio::lecturas::Guardado;
pub use guardar::guardar;
pub use leer::guardadas;

#[derive(Debug, Clone, PartialEq)]
pub struct Guardada {
    pub lectura: Lectura,
    pub origen: Origen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origen {
    pub via: String,
    pub archivo: String,
    pub fecha: Momento,
}

#[derive(Debug, thiserror::Error)]
pub enum ErrorLecturas {
    #[error("todavía no se guarda: {0}")]
    SenalNoAdmitida(Senal),
    #[error(transparent)]
    DatoInvalido(#[from] DatoInvalido),
    #[error("no se pudo usar la base de lecturas")]
    Base(#[from] ErrorBase),
    #[error("lectura guardada corrupta: {0}")]
    Corrupta(&'static str),
}

impl From<Rechazo> for ErrorLecturas {
    fn from(rechazo: Rechazo) -> Self {
        match rechazo {
            Rechazo::SenalNoAdmitida(senal) => Self::SenalNoAdmitida(senal),
            Rechazo::DatoInvalido(dato) => Self::DatoInvalido(dato),
        }
    }
}

impl From<sqlx::Error> for ErrorLecturas {
    fn from(error: sqlx::Error) -> Self {
        ErrorBase::Conexion(error).into()
    }
}
