//! Las consultas de salud del propio servicio: si está vivo y si está listo.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use serde::Serialize;
use utoipa::ToSchema;

use super::Estado;
use super::problema::Problema;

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

#[derive(Serialize, ToSchema)]
pub(super) struct Listo {
    status: &'static str,
}

/// ¿Está listo? Llega a su base de datos y la tiene al día.
#[utoipa::path(
    get,
    path = "/api/ready",
    responses(
        (status = 200, body = Listo),
        (status = 503, body = Problema, content_type = "application/problem+json"),
    )
)]
pub(super) async fn listo(State(estado): State<Arc<Estado>>) -> Result<Json<Listo>, Problema> {
    estado.base.comprobar().await.map_err(|error| {
        // La causa va al registro, nunca al cuerpo.
        tracing::warn!(%error, "la base no está disponible");
        Problema::base_no_disponible()
    })?;
    Ok(Json(Listo { status: "ready" }))
}
