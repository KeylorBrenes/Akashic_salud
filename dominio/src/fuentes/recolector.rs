//! Cómo llega un archivo. Quien lo trae no lo entiende.

use super::Momento;

/// Su `Debug` escribe solo la vía y el tamaño: el nombre y el contenido son datos de salud.
#[derive(Clone, PartialEq, Eq)]
pub struct ArchivoOriginal {
    pub via: String,
    pub nombre: String,
    /// Última modificación según la vía o, si no la da, cuándo se recibió.
    pub fecha: Momento,
    pub contenido: Vec<u8>,
}

impl std::fmt::Debug for ArchivoOriginal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArchivoOriginal")
            .field("via", &self.via)
            .field("bytes", &self.contenido.len())
            .finish_non_exhaustive()
    }
}

/// Punto desde el que seguir. Solo lo entiende el recolector que lo creó.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marca(pub String);

pub struct Novedades {
    pub archivos: Vec<ArchivoOriginal>,
    pub marca: Marca,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("no se pudo recoger el archivo: {0}")]
pub struct ErrorRecoleccion(pub &'static str);

pub trait Recolector: Send + Sync {
    /// Lo nuevo desde la marca (`None`: todo). Puede traer solo una parte: se repite con la marca
    /// nueva hasta que no haya archivos. Con la misma marca vuelve a traer lo mismo.
    fn novedades(
        &self,
        desde: Option<&Marca>,
    ) -> impl Future<Output = Result<Novedades, ErrorRecoleccion>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_debug_del_archivo_no_lleva_nombre_ni_contenido() {
        let archivo = ArchivoOriginal {
            via: "via-de-prueba".into(),
            nombre: "nombre-reservado".into(),
            fecha: chrono::DateTime::UNIX_EPOCH.fixed_offset(),
            contenido: b"cuerpo".to_vec(),
        };
        let visto = format!("{archivo:?}");
        assert_eq!(
            visto,
            r#"ArchivoOriginal { via: "via-de-prueba", bytes: 6, .. }"#
        );
    }

    #[test]
    fn el_error_de_recoleccion_dice_su_motivo() {
        let error = ErrorRecoleccion("sin permiso");
        assert_eq!(
            error.to_string(),
            "no se pudo recoger el archivo: sin permiso"
        );
    }
}
