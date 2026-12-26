//! Las consultas de salud del propio servicio: si está vivo.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Serialize;
use utoipa::ToSchema;

use super::Estado;

#[derive(Serialize, ToSchema)]
pub(super) struct Vivo {
    status: &'static str,
    version: &'static str,
}

/// ¿Está vivo? No toca la base de datos.
#[utoipa::path(get, path = "/api/health", responses((status = 200, body = Vivo)))]
pub(super) async fn vivo(State(estado): State<Arc<Estado>>) -> Json<Vivo> {
    Json(Vivo {
        status: "ok",
        version: estado.version,
    })
}
