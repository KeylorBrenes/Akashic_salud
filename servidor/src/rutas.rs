//! La suma de las rutas de cada carril, una línea por sección.

use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use crate::base::{self, Estado};

pub fn rutas() -> OpenApiRouter<Arc<Estado>> {
    OpenApiRouter::new().merge(base::rutas())
}
