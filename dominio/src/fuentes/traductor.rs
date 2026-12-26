//! Qué dice un archivo, y las reglas para aceptar lo que un traductor entrega.

use super::{ArchivoOriginal, Dato, DatoInvalido, Dispositivo, Senal};

#[derive(Debug, Clone, PartialEq)]
pub struct Lectura {
    pub dispositivo: Dispositivo,
    pub dato: Dato,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MotivoDescarte {
    #[error("{0}")]
    Invalido(DatoInvalido),
    #[error("no se entiende: {0}")]
    Ilegible(&'static str),
}

/// `posicion`: número de fila o de registro dentro del archivo, desde 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Descarte {
    pub posicion: u32,
    pub motivo: MotivoDescarte,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Traduccion {
    pub lecturas: Vec<Lectura>,
    pub descartes: Vec<Descarte>,
}

/// El archivo entero no se puede leer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("el archivo no se puede leer: {0}")]
pub struct Ilegible(pub &'static str);

pub trait Traductor: Send + Sync {
    fn senales(&self) -> &[Senal];
    fn reconoce(&self, archivo: &ArchivoOriginal) -> bool;
    fn traducir(&self, archivo: &ArchivoOriginal) -> Result<Traduccion, Ilegible>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lote {
    /// La del archivo.
    pub via: String,
    /// El nombre del archivo.
    pub archivo: String,
    pub lecturas: Vec<Lectura>,
    pub descartes: Vec<Descarte>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErrorTraduccion {
    #[error("ningún traductor reconoce el archivo")]
    NoReconocido,
    #[error("más de un traductor reconoce el archivo")]
    Ambiguo,
    #[error("{0}")]
    Ilegible(Ilegible),
    #[error("el traductor entregó una señal que no declaró: {0}")]
    SenalNoDeclarada(Senal),
    #[error("ninguna fila del archivo sirve (descartadas: {})", .0.len())]
    SinDatosValidos(Vec<Descarte>),
}

pub fn traducir(
    traductores: &[Box<dyn Traductor>],
    archivo: &ArchivoOriginal,
) -> Result<Lote, ErrorTraduccion> {
    let mut reconocen = traductores.iter().filter(|t| t.reconoce(archivo));
    let traductor = reconocen.next().ok_or(ErrorTraduccion::NoReconocido)?;
    if reconocen.next().is_some() {
        return Err(ErrorTraduccion::Ambiguo);
    }
    let Traduccion {
        lecturas,
        descartes,
    } = traductor
        .traducir(archivo)
        .map_err(ErrorTraduccion::Ilegible)?;
    let declaradas = traductor.senales();
    let mut senales = lecturas.iter().map(|lectura| lectura.dato.senal());
    if let Some(senal) = senales.find(|senal| !declaradas.contains(senal)) {
        return Err(ErrorTraduccion::SenalNoDeclarada(senal));
    }
    if lecturas.is_empty() && !descartes.is_empty() {
        return Err(ErrorTraduccion::SinDatosValidos(descartes));
    }
    Ok(Lote {
        via: archivo.via.clone(),
        archivo: archivo.nombre.clone(),
        lecturas,
        descartes,
    })
}

#[cfg(test)]
mod tests {
    use super::super::{Medicion, Momento};
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    struct Doble {
        reconoce: bool,
        senales: Vec<Senal>,
        salida: Result<Traduccion, Ilegible>,
        llamadas: Arc<AtomicU32>,
    }

    impl Traductor for Doble {
        fn senales(&self) -> &[Senal] {
            &self.senales
        }
        fn reconoce(&self, _: &ArchivoOriginal) -> bool {
            self.reconoce
        }
        fn traducir(&self, _: &ArchivoOriginal) -> Result<Traduccion, Ilegible> {
            self.llamadas.fetch_add(1, Ordering::SeqCst);
            self.salida.clone()
        }
    }

    fn doble(salida: Result<Traduccion, Ilegible>) -> Doble {
        Doble {
            reconoce: true,
            senales: vec![Senal::Pulso],
            salida,
            llamadas: Arc::default(),
        }
    }

    fn archivo() -> ArchivoOriginal {
        ArchivoOriginal {
            via: "via-de-prueba".into(),
            nombre: "nombre-reservado".into(),
            fecha: Momento::default(),
            contenido: b"contenido-reservado".to_vec(),
        }
    }

    fn leer(traductor: Doble) -> Result<Lote, ErrorTraduccion> {
        traducir(&[Box::new(traductor)], &archivo())
    }

    fn descarte() -> Descarte {
        Descarte {
            posicion: 3,
            motivo: MotivoDescarte::Ilegible("fila"),
        }
    }

    #[test]
    fn exactamente_uno_debe_reconocer_y_antes_de_eso_no_se_traduce() {
        let ninguno = Doble {
            reconoce: false,
            ..doble(Ok(Traduccion::default()))
        };
        let llamadas = ninguno.llamadas.clone();
        assert_eq!(leer(ninguno), Err(ErrorTraduccion::NoReconocido));
        let dos = [(); 2].map(|()| Doble {
            llamadas: llamadas.clone(),
            ..doble(Err(Ilegible("texto")))
        });
        let dos: Vec<Box<dyn Traductor>> = dos.map(|d| Box::new(d) as _).into();
        assert_eq!(traducir(&dos, &archivo()), Err(ErrorTraduccion::Ambiguo));
        assert_eq!(llamadas.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn ilegible_senal_no_declarada_y_sin_datos_validos() {
        let ilegible = Ilegible("texto");
        assert_eq!(
            leer(doble(Err(ilegible))),
            Err(ErrorTraduccion::Ilegible(ilegible))
        );
        let pulso = Medicion::pulso(Momento::default(), 60.0).expect("pulso posible");
        let lectura = Lectura {
            dispositivo: Dispositivo::nuevo("reloj").expect("nombre"),
            dato: Dato::Medicion(pulso),
        };
        let traduccion = Traduccion {
            lecturas: vec![lectura],
            descartes: vec![descarte()],
        };
        let callado = Doble {
            senales: vec![],
            ..doble(Ok(traduccion.clone()))
        };
        assert_eq!(
            leer(callado),
            Err(ErrorTraduccion::SenalNoDeclarada(Senal::Pulso))
        );
        let lote = leer(doble(Ok(traduccion))).expect("hay una lectura");
        assert_eq!((lote.lecturas.len(), lote.descartes), (1, vec![descarte()]));
        assert_eq!((lote.via, lote.archivo), (archivo().via, archivo().nombre));
        let solo_malas = Traduccion {
            descartes: vec![descarte()],
            ..Traduccion::default()
        };
        assert_eq!(
            leer(doble(Ok(solo_malas))),
            Err(ErrorTraduccion::SinDatosValidos(vec![descarte()]))
        );
        assert!(leer(doble(Ok(Traduccion::default()))).is_ok());
    }

    #[test]
    fn la_senal_no_declarada_se_nombra_en_espanol() {
        let casos = [
            (Senal::Pulso, "pulso"),
            (Senal::Oxigeno, "oxígeno"),
            (Senal::Pasos, "pasos"),
            (Senal::Sueno, "sueño"),
            (Senal::Actividad, "actividad"),
        ];
        for (senal, nombre) in casos {
            assert_eq!(
                ErrorTraduccion::SenalNoDeclarada(senal).to_string(),
                format!("el traductor entregó una señal que no declaró: {nombre}")
            );
        }
    }

    #[test]
    fn los_errores_no_llevan_nombre_ni_contenido() {
        let errores = [
            ErrorTraduccion::NoReconocido,
            ErrorTraduccion::Ambiguo,
            ErrorTraduccion::Ilegible(Ilegible("texto")),
            ErrorTraduccion::SenalNoDeclarada(Senal::Pulso),
            ErrorTraduccion::SinDatosValidos(vec![descarte()]),
        ];
        for error in errores {
            assert!(!error.to_string().contains("reservado"), "{error}");
        }
        let sin_datos = ErrorTraduccion::SinDatosValidos(vec![descarte(); 2]);
        assert!(sin_datos.to_string().contains('2'));
    }
}
