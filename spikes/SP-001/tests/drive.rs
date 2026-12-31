use axum::{
    Router, body::Body, extract::RawQuery, http::StatusCode, response::Response, routing::get,
};
use serde_json::json;
use sha2::Digest as _;
use sonda::drive::{Drive, ErrorDrive};
use sonda::foto::Archivo;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
use tokio::net::TcpListener;

async fn servidor(rutas: Router) -> (String, tokio::task::JoinHandle<()>) {
    let puerto = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("puerto libre");
    let base = format!("http://{}", puerto.local_addr().expect("dirección"));
    let tarea = tokio::spawn(async move { axum::serve(puerto, rutas).await.expect("servidor") });
    (base, tarea)
}

async fn listar(RawQuery(consulta): RawQuery) -> axum::Json<serde_json::Value> {
    let consulta = consulta.expect("consulta");
    assert!(consulta.contains("pageSize=1000") && consulta.contains("fields="));
    axum::Json(if consulta.contains("pageToken=segunda") {
        json!({"files":[{"id":"dos","name":"prueba 2001.csv"}]})
    } else {
        json!({"nextPageToken":"segunda","files":[{"id":"uno","name":"prueba 2001.csv","size":"16"}]})
    })
}

#[tokio::test]
async fn lista_dos_paginas_y_admite_tamano_ausente() {
    let (base, tarea) = servidor(Router::new().route("/files", get(listar))).await;
    let archivos = Drive::nuevo(base, "token-inventado".into())
        .expect("cliente")
        .listar(None)
        .await
        .expect("listado");
    assert_eq!(archivos.len(), 2);
    assert_eq!(archivos[0].size.as_deref(), Some("16"));
    assert_eq!(archivos[1].size, None);
    tarea.abort();
}

#[tokio::test]
async fn rechaza_listas_incompletas_y_paginas_repetidas() {
    for respuesta in [
        json!({"incompleteSearch":true}),
        json!({"nextPageToken":"repetida"}),
    ] {
        let (base, tarea) = servidor(
            Router::new().route("/files", get(move || async move { axum::Json(respuesta) })),
        )
        .await;
        let drive = Drive::nuevo(base, "token-inventado".into()).expect("cliente");
        assert!(matches!(
            drive.listar(None).await,
            Err(ErrorDrive::Incompleta)
        ));
        tarea.abort();
    }
}

#[tokio::test]
async fn cambios_siguen_una_pagina_vacia_y_leen_una_baja_sin_archivo() {
    let (base, tarea) = servidor(Router::new().route(
        "/changes",
        get(|RawQuery(q): RawQuery| async move {
            let q = q.expect("consulta");
            assert!(q.contains("includeRemoved=true") && q.contains("restrictToMyDrive=false"));
            axum::Json(if q.contains("pageToken=segunda") {
                json!({"newStartPageToken":"nueva","changes":[{"fileId":"uno","removed":true}]})
            } else {
                json!({"nextPageToken":"segunda","changes":[]})
            })
        }),
    ))
    .await;
    let cambios = Drive::nuevo(base, "token-inventado".into())
        .expect("cliente")
        .cambios("inicio")
        .await
        .expect("cambios");
    assert_eq!((cambios.paginas, cambios.marca.as_str()), (2, "nueva"));
    assert!(cambios.cambios[0].removed && cambios.cambios[0].file.is_none());
    tarea.abort();
}

#[tokio::test]
async fn errores_http_con_motivo_y_sin_datos_de_la_peticion() {
    for (codigo, motivo) in [
        (401, "authError"),
        (403, "forbidden"),
        (403, "insufficientFilePermissions"),
        (404, "notFound"),
        (400, "invalid"),
        (429, "rateLimitExceeded"),
        (500, "INTERNAL"),
        (418, "sin motivo"),
        (502, "sin motivo"),
        (200, "sin motivo"),
    ] {
        let (base, tarea) = servidor(Router::new().route(
            "/files",
            get(move || async move {
                let cuerpo = match codigo {
                    500 => json!({"error":{"status":motivo}}).to_string(),
                    200 | 502 => "respuesta inventada".into(),
                    418 => json!({"error":{"errors":[{"reason":"nombre-privado"}],"status":"INVALID_ARGUMENT"}}).to_string(),
                    _ => json!({"error":{"errors":[{"reason":motivo}],"message":"nombre-privado"}})
                        .to_string(),
                };
                Response::builder()
                    .status(StatusCode::from_u16(codigo).expect("código"))
                    .body(Body::from(cuerpo))
                    .expect("respuesta")
            }),
        ))
        .await;
        let drive = Drive::nuevo(base.clone(), "token-inventado".into()).expect("cliente");
        let error = drive.listar(Some("id-privado")).await.err().expect("error");
        if codigo == 200 {
            assert!(matches!(error, ErrorDrive::Respuesta));
        } else {
            assert!(
                matches!(&error, ErrorDrive::Rechazo { codigo: c, razon } if *c == codigo && razon == motivo)
            );
        }
        sin_datos(error, &base);
        tarea.abort();
        tarea.await.expect_err("servidor detenido");
        sin_datos(
            drive
                .listar(Some("id-privado"))
                .await
                .err()
                .expect("sin servidor"),
            &base,
        );
    }
}

fn sin_datos(error: ErrorDrive, base: &str) {
    let texto = format!("{error} {error:?}");
    for dato in [
        base,
        "token-inventado",
        "id-privado",
        "nombre-privado",
        "respuesta inventada",
    ] {
        assert!(!texto.contains(dato));
    }
}

#[tokio::test]
async fn descarga_verifica_los_bytes_y_conserva_destinos_existentes() {
    const CUERPO: &str = "cuerpo de prueba";
    let peticiones = Arc::new(AtomicUsize::new(0));
    let contador = peticiones.clone();
    let (base, tarea) = servidor(Router::new().route(
        "/files/{id}",
        get(move |RawQuery(q): RawQuery| {
            let contador = contador.clone();
            async move {
                assert_eq!(q.as_deref(), Some("alt=media"));
                contador.fetch_add(1, Ordering::Relaxed);
                CUERPO
            }
        }),
    ))
    .await;
    let raiz = std::env::temp_dir().join(format!("sonda-descarga-{}", std::process::id()));
    let drive = Drive::nuevo(base, "token-inventado".into()).expect("cliente");
    let huella = sha2::Sha256::digest(CUERPO)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let mut archivo: Archivo = serde_json::from_value(json!({
        "id":"uno","name":"prueba 2001 07:30.csv","size":CUERPO.len().to_string(),"sha256Checksum":huella,
    })).expect("archivo");
    let carpeta = "inventada:2001";
    let directorio = raiz.join("inventada-2001");
    let destino = directorio.join("prueba 2001 07-30.csv");
    let descarga = drive
        .descargar(&archivo, carpeta, &raiz)
        .await
        .expect("descarga");
    assert_eq!(descarga, Some(CUERPO.len() as u64));
    assert_eq!(fs::read_to_string(&destino).expect("contenido"), CUERPO);
    assert_eq!(
        fs::metadata(&destino)
            .expect("archivo")
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    assert_eq!(
        fs::metadata(&directorio)
            .expect("carpeta")
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    assert_eq!(
        drive
            .descargar(&archivo, carpeta, &raiz)
            .await
            .expect("existente"),
        descarga
    );
    fs::write(&destino, "otro contenido").expect("contenido distinto");
    assert_eq!(
        drive
            .descargar(&archivo, carpeta, &raiz)
            .await
            .expect("distinto"),
        None
    );
    assert_eq!(
        fs::read_to_string(&destino).expect("contenido"),
        "otro contenido"
    );
    let nombre_invalido = Archivo {
        name: "..".into(),
        ..archivo.clone()
    };
    assert!(matches!(
        drive.descargar(&nombre_invalido, "inventada", &raiz).await,
        Err(ErrorDrive::Archivo)
    ));
    assert!(matches!(
        drive.descargar(&archivo, "..", &raiz).await,
        Err(ErrorDrive::Archivo)
    ));
    assert_eq!(peticiones.load(Ordering::Relaxed), 1);
    fs::remove_file(&destino).expect("eliminar la muestra publicada");
    let parcial = directorio.join("prueba 2001 07-30.csv.parcial");
    fs::write(&parcial, "descarga interrumpida").expect("parcial anterior");
    assert_eq!(
        drive
            .descargar(&archivo, carpeta, &raiz)
            .await
            .expect("reanudar"),
        descarga
    );
    assert!(!parcial.exists());
    assert_eq!(fs::read_to_string(&destino).expect("contenido"), CUERPO);
    for (size, hash) in [
        ((CUERPO.len() + 1).to_string(), huella),
        (CUERPO.len().to_string(), "incorrecta".into()),
    ] {
        archivo.name = "distinto 2001.csv".into();
        archivo.size = Some(size);
        archivo.sha256_checksum = Some(hash);
        assert_eq!(
            drive
                .descargar(&archivo, "inventada", &raiz)
                .await
                .expect("verificación"),
            None
        );
        assert!(!raiz.join("inventada/distinto 2001.csv").exists());
        assert!(!raiz.join("inventada/distinto 2001.csv.parcial").exists());
    }
    fs::remove_dir_all(raiz).expect("limpieza");
    tarea.abort();
}

#[tokio::test]
async fn descarga_cortada_borra_el_parcial() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let puerto = TcpListener::bind("127.0.0.1:0").await.expect("puerto");
    let base = format!("http://{}", puerto.local_addr().expect("dirección"));
    let tarea = tokio::spawn(async move {
        let (mut flujo, _) = puerto.accept().await.expect("conexión");
        let mut peticion = Vec::new();
        while !peticion.ends_with(b"\r\n\r\n") {
            peticion.push(flujo.read_u8().await.expect("petición"));
        }
        flujo
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 16\r\n\r\ncuerpo")
            .await
            .expect("respuesta");
    });
    let raiz = std::env::temp_dir().join(format!("sonda-corte-{}", std::process::id()));
    let archivo = serde_json::from_value(json!({
        "id":"uno","name":"prueba 2001.csv","size":"16","sha256Checksum":"huella",
    }))
    .expect("archivo");
    let drive = Drive::nuevo(base, "token-inventado".into()).expect("cliente");
    assert!(matches!(
        drive.descargar(&archivo, "inventada", &raiz).await,
        Err(ErrorDrive::Red)
    ));
    assert_eq!(
        fs::read_dir(raiz.join("inventada"))
            .expect("carpeta")
            .count(),
        0
    );
    fs::remove_dir_all(raiz).expect("limpieza");
    tarea.await.expect("servidor detenido");
}
