//! El `Router` final: las rutas de todos los carriles, su descripción y los errores comunes.

use std::sync::Arc;

use axum::routing::get;
use axum::{Json, Router};
use utoipa::openapi::Info;

use super::Estado;
use super::problema::Problema;
use crate::rutas::rutas;

pub fn aplicacion(estado: Arc<Estado>) -> Router {
    let (router, mut descripcion) = rutas().split_for_parts();
    descripcion.info = Info::new("Akashic Salud", estado.version);
    router
        .route("/api/openapi.json", get(|| async { Json(descripcion) }))
        // Van después de sumar todas las rutas: así valen para cada una.
        .method_not_allowed_fallback(|| async { Problema::metodo_no_permitido() })
        .fallback(|| async { Problema::no_encontrado() })
        .with_state(estado)
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode, header};
    use axum::response::Response;
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use std::time::Duration;

    use sqlx::postgres::PgConnectOptions;
    use tokio::time::Instant;

    use super::*;
    use crate::base::base_de_datos::BaseDeDatos;
    use crate::base::base_de_datos::tests::oyente;

    const PLAZO: Duration = Duration::from_secs(4);
    const PROPIA: &str = "/api/openapi.json";

    fn app() -> Router {
        // Nadie escucha en el puerto 1: esta aplicación no tiene base.
        app_con(PgConnectOptions::new().host("127.0.0.1").port(1))
    }

    fn app_con(opciones: PgConnectOptions) -> Router {
        let base = BaseDeDatos::nueva(opciones, PLAZO);
        aplicacion(Arc::new(Estado {
            base,
            version: env!("CARGO_PKG_VERSION"),
        }))
    }

    async fn pedir(metodo: &str, ruta: &str) -> Response {
        pedir_a(app(), metodo, ruta).await
    }

    async fn pedir_a(app: Router, metodo: &str, ruta: &str) -> Response {
        let peticion = Request::builder()
            .method(metodo)
            .uri(ruta)
            .body(Body::empty())
            .unwrap();
        app.oneshot(peticion).await.unwrap()
    }

    async fn cuerpo(respuesta: Response) -> Value {
        let bytes = to_bytes(respuesta.into_body(), usize::MAX).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    async fn es_problema(respuesta: Response, estado: u16, titulo: &str, detalle: &str) {
        assert_eq!(respuesta.status().as_u16(), estado);
        assert_eq!(
            respuesta.headers()[header::CONTENT_TYPE],
            "application/problem+json"
        );
        assert_eq!(
            cuerpo(respuesta).await,
            json!({"type": "about:blank", "title": titulo, "status": estado, "detail": detalle})
        );
    }

    #[tokio::test]
    async fn lo_que_no_existe_responde_no_encontrado() {
        for ruta in ["/", "/api", "/api/health/", "/v1/x"] {
            for metodo in ["GET", "POST"] {
                es_problema(
                    pedir(metodo, ruta).await,
                    404,
                    "No encontrado",
                    "La ruta no existe.",
                )
                .await;
            }
        }
    }

    #[tokio::test]
    async fn un_metodo_no_admitido_dice_cual_si() {
        for ruta in ["/api/health", "/api/ready", PROPIA] {
            let respuesta = pedir("POST", ruta).await;
            let allow = respuesta.headers()[header::ALLOW]
                .to_str()
                .unwrap()
                .to_owned();
            assert!(
                allow.split(',').any(|metodo| metodo.trim() == "GET"),
                "{ruta}: {allow}"
            );
            es_problema(
                respuesta,
                405,
                "Método no permitido",
                "La ruta no admite este método.",
            )
            .await;
        }
    }

    #[tokio::test]
    async fn vivo_indica_la_version_del_paquete() {
        let respuesta = pedir("GET", "/api/health").await;
        assert_eq!(respuesta.status(), StatusCode::OK);
        assert_eq!(
            cuerpo(respuesta).await,
            json!({"status": "ok", "version": env!("CARGO_PKG_VERSION")})
        );
    }

    #[tokio::test]
    async fn sin_base_no_esta_listo() {
        let respuesta = pedir("GET", "/api/ready").await;
        assert_eq!(respuesta.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(
            respuesta.headers()[header::CONTENT_TYPE],
            "application/problem+json"
        );
        assert_eq!(
            cuerpo(respuesta).await,
            json!({
                "type": "https://akashic.local/problems/database-unavailable",
                "title": "Base de datos no disponible",
                "status": 503,
                "detail": "El servicio no puede usar su base de datos.",
            })
        );
    }

    #[tokio::test(start_paused = true)]
    async fn con_la_base_muda_cada_pregunta_vence_en_su_plazo_y_sigue_vivo() {
        let (opciones, _mudas) = oyente().await;
        let app = app_con(opciones);
        let desde = Instant::now();
        let preguntas: Vec<_> = (0..5)
            .map(|_| tokio::spawn(pedir_a(app.clone(), "GET", "/api/ready")))
            .collect();

        let vivo = pedir_a(app, "GET", "/api/health").await;
        assert_eq!(vivo.status(), StatusCode::OK);
        assert!(desde.elapsed() < PLAZO);

        for pregunta in preguntas {
            assert_eq!(
                pregunta.await.unwrap().status(),
                StatusCode::SERVICE_UNAVAILABLE
            );
        }
        assert!(desde.elapsed() <= PLAZO + Duration::from_millis(1));
    }

    #[tokio::test]
    async fn la_descripcion_contiene_exactamente_las_rutas_que_se_sirven() {
        let descripcion = cuerpo(pedir("GET", PROPIA).await).await;
        assert!(descripcion["openapi"].as_str().unwrap().starts_with("3."));
        assert_eq!(descripcion["info"]["version"], env!("CARGO_PKG_VERSION"));
        let rutas: Vec<&String> = descripcion["paths"].as_object().unwrap().keys().collect();
        assert_eq!(rutas, ["/api/health", "/api/ready"]);
        for ruta in rutas {
            assert_ne!(
                pedir("GET", ruta).await.status(),
                StatusCode::NOT_FOUND,
                "{ruta}"
            );
        }
    }
}
