//! Entrada y salida del servicio: registros, variables de entorno, puerto, señales y código de salida.

use std::future::IntoFuture;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use servidor::base::Estado;
use servidor::base::aplicacion::aplicacion;
use servidor::base::base_de_datos::BaseDeDatos;
use servidor::base::configuracion::Configuracion;
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::Notify;
use tracing_subscriber::EnvFilter;

// Menor que los 5 s en que "¿está listo?" debe contestar.
const PLAZO_DE_LA_BASE: Duration = Duration::from_secs(4);
// Lo que se espera desde la señal a las conexiones que no terminan.
const PLAZO_DE_CIERRE: Duration = Duration::from_secs(10);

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

// Atiende hasta `apagado`: deja de aceptar y termina lo que está en curso. Una conexión abierta
// que no llega a pedir nada no se cierra sola, así que la espera tiene un límite.
async fn atender(
    puerto: TcpListener,
    app: Router,
    apagado: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    let senal = Arc::new(Notify::new());
    let aviso = Arc::clone(&senal);
    let servidor = axum::serve(puerto, app).with_graceful_shutdown(async move {
        apagado.await;
        aviso.notify_one();
    });
    let limite = async {
        senal.notified().await;
        tokio::time::sleep(PLAZO_DE_CIERRE).await;
    };
    tokio::select! {
        fin = servidor.into_future() => fin,
        () = limite => {
            tracing::warn!("se cierra con conexiones todavía abiertas");
            Ok(())
        }
    }
}

async fn servir(configuracion: Configuracion) -> std::io::Result<()> {
    // Antes de abrir el puerto: una señal temprana también cierra sin error.
    let mut terminar = signal(SignalKind::terminate())?;
    let mut interrumpir = signal(SignalKind::interrupt())?;
    let apagado = async move {
        tokio::select! {
            _ = terminar.recv() => {}
            _ = interrumpir.recv() => {}
        }
    };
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
    atender(puerto, aplicacion(estado), apagado).await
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

#[cfg(test)]
mod tests {
    use axum::routing::get;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;
    use tokio::sync::oneshot;
    use tokio::time::Instant;

    use super::*;

    // Con el reloj en pausa, el límite de cierre pasa sin esperarlo.
    #[tokio::test(start_paused = true)]
    async fn una_peticion_a_medias_solo_retrasa_el_cierre_hasta_el_limite() {
        let puerto = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let direccion = puerto.local_addr().unwrap();
        let (apagar, apagado) = oneshot::channel();
        let app = Router::new().route("/", get(|| async {}));
        let servidor = tokio::spawn(atender(puerto, app, async { apagado.await.unwrap() }));

        let _muda = TcpStream::connect(direccion).await.unwrap();
        let mut a_medias = TcpStream::connect(direccion).await.unwrap();
        a_medias.write_all(b"GET / HTTP/1.1\r\n").await.unwrap();
        // Las conexiones se aceptan en orden: si esta contesta, las anteriores ya entraron.
        let mut otra = TcpStream::connect(direccion).await.unwrap();
        otra.write_all(b"GET / HTTP/1.1\r\nHost: salud\r\n\r\n")
            .await
            .unwrap();
        otra.read_exact(&mut [0; 15]).await.unwrap();

        let desde = Instant::now();
        apagar.send(()).unwrap();
        servidor.await.unwrap().unwrap();
        assert!(desde.elapsed() >= PLAZO_DE_CIERRE);
    }
}
