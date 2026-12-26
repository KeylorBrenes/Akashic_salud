//! El error de la API, en formato Problem Details (RFC 9457).

use axum::Json;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct Problema {
    #[serde(rename = "type")]
    tipo: &'static str,
    title: &'static str,
    status: u16,
    detail: &'static str,
}

impl Problema {
    pub fn no_encontrado() -> Self {
        Self::nuevo(StatusCode::NOT_FOUND, "No encontrado", "La ruta no existe.")
    }

    pub fn metodo_no_permitido() -> Self {
        Self::nuevo(
            StatusCode::METHOD_NOT_ALLOWED,
            "Método no permitido",
            "La ruta no admite este método.",
        )
    }

    pub fn base_no_disponible() -> Self {
        let problema = Self::nuevo(
            StatusCode::SERVICE_UNAVAILABLE,
            "Base de datos no disponible",
            "El servicio no puede usar su base de datos.",
        );
        Self {
            tipo: "https://akashic.local/problems/database-unavailable",
            ..problema
        }
    }

    // Un error sin tipo propio: `about:blank`.
    fn nuevo(estado: StatusCode, title: &'static str, detail: &'static str) -> Self {
        Self {
            tipo: "about:blank",
            title,
            status: estado.as_u16(),
            detail,
        }
    }
}

impl IntoResponse for Problema {
    fn into_response(self) -> Response {
        let estado = StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let tipo = [(header::CONTENT_TYPE, "application/problem+json")];
        (estado, tipo, Json(self)).into_response()
    }
}
