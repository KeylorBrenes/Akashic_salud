//! Carril `base`: el arranque del servicio, su base de datos y las consultas de vivo y listo.

use std::sync::Arc;

use utoipa_axum::{router::OpenApiRouter, routes};

pub mod aplicacion;
pub mod configuracion;
pub mod problema;
mod salud;

/// Lo que comparten las rutas.
pub struct Estado {
    pub version: &'static str,
}

/// Las rutas del carril `base`.
pub fn rutas() -> OpenApiRouter<Arc<Estado>> {
    OpenApiRouter::new().routes(routes!(salud::vivo))
}
