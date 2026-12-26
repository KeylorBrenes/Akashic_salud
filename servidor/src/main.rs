//! Entrada y salida del servicio: registros, variables de entorno, puerto y código de salida.

use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use servidor::base::Estado;
use servidor::base::aplicacion::aplicacion;
use servidor::base::base_de_datos::BaseDeDatos;
use servidor::base::configuracion::Configuracion;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

// Menor que los 5 s en que "¿está listo?" debe contestar.
const PLAZO_DE_LA_BASE: Duration = Duration::from_secs(4);

// Una variable que no es UTF-8 queda vacía: así es inválida, y no "ausente".
fn variable(nombre: &str) -> Option<String> {
    std::env::var_os(nombre).map(|valor| valor.into_string().unwrap_or_default())
}

fn iniciar_registros() {
    let filtro = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filtro)
        .init();
}

async fn servir(configuracion: Configuracion) -> std::io::Result<()> {
    let puerto = TcpListener::bind(configuracion.bind).await?;
    tracing::info!(direccion = %puerto.local_addr()?, "escuchando");
    let base = BaseDeDatos::nueva(configuracion.base, PLAZO_DE_LA_BASE);
    let estado = Arc::new(Estado {
        base,
        version: env!("CARGO_PKG_VERSION"),
    });
    // En segundo plano: una base colgada no retrasa el servicio.
    let inicial = Arc::clone(&estado);
    tokio::spawn(async move {
        if let Err(error) = inicial.base.comprobar().await {
            tracing::warn!(%error, "la base no está disponible al arrancar");
        }
    });
    axum::serve(puerto, aplicacion(estado)).await
}

#[tokio::main]
async fn main() -> ExitCode {
    // Se lee antes de iniciar los registros: el cliente de PostgreSQL avisa de los parámetros
    // de la URL que no conoce escribiendo su valor, que puede ser la clave.
    let configuracion = match Configuracion::desde(variable) {
        Ok(configuracion) => configuracion,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    iniciar_registros();
    match servir(configuracion).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("No se puede servir: {error}");
            ExitCode::FAILURE
        }
    }
}
