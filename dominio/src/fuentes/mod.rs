//! Cómo se conecta una fuente de datos: quién trae el archivo y quién lo entiende.

mod modelo;
pub use modelo::*;
mod recolector;
pub use recolector::*;
mod traductor;
pub use traductor::*;
