use gcp_auth::{CustomServiceAccount, TokenProvider};
use sonda::{
    drive::{Drive, ErrorDrive},
    foto::{CARPETA, Foto, aplicar, comparar, elegir, mismas_carpetas, patron},
};
use std::{
    collections::BTreeMap,
    env,
    fs::{File, OpenOptions, read_to_string},
    os::unix::fs::OpenOptionsExt,
    path::Path,
    process::ExitCode,
};

const BASE: &str = "https://www.googleapis.com/drive/v3";
const PERMISO: &str = "https://www.googleapis.com/auth/drive.readonly";

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let mut argumentos = env::args();
    let _programa = argumentos.next();
    let argumentos: Vec<_> = argumentos.collect();
    let args: Vec<_> = argumentos.iter().map(String::as_str).collect();
    if !matches!(
        args.as_slice(),
        ["foto" | "novedades", _] | ["muestras", _, _] | ["muestras", _, _, _] | ["rechazos"]
    ) {
        eprintln!(
            "Uso: sonda foto <archivo> | novedades <archivo> | muestras <archivo> <carpeta> [<lista>] | rechazos"
        );
        return ExitCode::from(2);
    }
    let Some(clave) = env::var_os("SALUD_DRIVE_CLAVE").filter(|ruta| !ruta.is_empty()) else {
        eprintln!("Falta SALUD_DRIVE_CLAVE");
        return ExitCode::from(2);
    };
    let resultado = ejecutar(&args, Path::new(&clave)).await;
    match resultado {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn ejecutar(args: &[&str], clave: &Path) -> Result<bool, ErrorDrive> {
    let cuenta = CustomServiceAccount::from_file(clave).map_err(|_| ErrorDrive::Clave)?;
    let token = cuenta
        .token(&[PERMISO])
        .await
        .map_err(|_| ErrorDrive::Credencial)?;
    let drive = Drive::nuevo(BASE.into(), token.as_str().into())?;
    match args {
        ["foto", ruta] => guardar_foto(&drive, ruta).await,
        ["novedades", ruta] => novedades(&drive, leer_foto(ruta)?).await,
        ["muestras", ruta, destino, lista] => {
            muestras(&drive, &leer_foto(ruta)?, Path::new(destino), Some(lista)).await
        }
        ["muestras", ruta, destino] => {
            muestras(&drive, &leer_foto(ruta)?, Path::new(destino), None).await
        }
        ["rechazos"] => rechazos(&drive).await,
        _ => Err(ErrorDrive::Respuesta),
    }
}

fn leer_foto(ruta: &str) -> Result<Foto, ErrorDrive> {
    let archivo = File::open(ruta).map_err(|_| ErrorDrive::Archivo)?;
    serde_json::from_reader(archivo).map_err(|_| ErrorDrive::Respuesta)
}

async fn listar_foto(drive: &Drive, marca: String) -> Result<Foto, ErrorDrive> {
    let carpetas = drive.listar(None).await?;
    let mut archivos = BTreeMap::new();
    for carpeta in &carpetas {
        for archivo in drive.listar(Some(&carpeta.id)).await? {
            if archivo.mime_type.as_deref() != Some(CARPETA) {
                archivos.insert(archivo.id.clone(), archivo);
            }
        }
    }
    let fuera = drive
        .visibles()
        .await?
        .iter()
        .filter(|a| {
            !archivos.contains_key(&a.id)
                && !carpetas
                    .iter()
                    .any(|c| c.id == a.id || a.parents.contains(&c.id))
        })
        .count();
    Ok(Foto {
        marca,
        carpetas,
        archivos,
        fuera,
    })
}

async fn guardar_foto(drive: &Drive, ruta: &str) -> Result<bool, ErrorDrive> {
    let foto = listar_foto(drive, drive.marca().await?).await?;
    let salida = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(ruta)
        .map_err(|_| ErrorDrive::Archivo)?;
    if serde_json::to_writer(salida, &foto).is_err() {
        std::fs::remove_file(ruta).map_err(|_| ErrorDrive::Archivo)?;
        return Err(ErrorDrive::Archivo);
    }
    for carpeta in &foto.carpetas {
        let mut patrones = BTreeMap::<_, usize>::new();
        for archivo in foto
            .archivos
            .values()
            .filter(|a| a.parents.contains(&carpeta.id))
        {
            *patrones.entry(patron(&archivo.name)).or_default() += 1;
        }
        println!(
            "{}: editar={}, archivos={}",
            carpeta.name,
            match carpeta.capabilities.as_ref().and_then(|p| p.can_edit) {
                Some(true) => "true",
                Some(false) => "false",
                None => "no se sabe",
            },
            patrones.values().sum::<usize>()
        );
        for (patron, total) in patrones {
            println!("  {patron}: {total}");
        }
    }
    println!("Elementos fuera de las carpetas: {}", foto.fuera);
    Ok(true)
}

async fn novedades(drive: &Drive, foto: Foto) -> Result<bool, ErrorDrive> {
    let primeros = drive.cambios(&foto.marca).await?;
    let segundos = drive.cambios(&foto.marca).await?;
    let iguales = primeros == segundos;
    let mut aplicada = Foto {
        marca: primeros.marca,
        carpetas: foto.carpetas.clone(),
        archivos: foto.archivos.clone(),
        fuera: foto.fuera,
    };
    aplicar(&mut aplicada, &primeros.cambios);
    let totales = comparar(&foto, &aplicada);
    for carpeta in &foto.carpetas {
        let [nuevos, quitados, modificados, reemplazados] =
            totales.get(&carpeta.id).copied().unwrap_or_default();
        println!(
            "{}: nuevos={nuevos}, quitados={quitados}, modificados={modificados}, reemplazados={reemplazados}",
            carpeta.name
        );
    }
    let listado = listar_foto(drive, aplicada.marca).await?;
    let diferencias = aplicada
        .archivos
        .iter()
        .filter(|(id, a)| listado.archivos.get(*id) != Some(a))
        .count()
        + listado
            .archivos
            .keys()
            .filter(|id| !aplicada.archivos.contains_key(*id))
            .count();
    let coincide = diferencias == 0 && mismas_carpetas(&aplicada.carpetas, &listado.carpetas);
    println!(
        "Primera petición: {} páginas, {} cambios",
        primeros.paginas,
        primeros.cambios.len()
    );
    println!(
        "Segunda petición: {} páginas, {} cambios",
        segundos.paginas,
        segundos.cambios.len()
    );
    println!(
        "Peticiones iguales: {iguales}. Foto igual al listado: {coincide}. Archivos diferentes: {diferencias}"
    );
    Ok(iguales && coincide)
}

async fn muestras(
    drive: &Drive,
    foto: &Foto,
    destino: &Path,
    lista: Option<&str>,
) -> Result<bool, ErrorDrive> {
    let texto = lista
        .map(read_to_string)
        .transpose()
        .map_err(|_| ErrorDrive::Archivo)?
        .unwrap_or_default();
    let nombres: Vec<_> = texto.lines().collect();
    let (muestras, faltantes) = elegir(foto.archivos.values(), &nombres);
    let mut todo_bien = true;
    for carpeta in &foto.carpetas {
        let (mut correctas, mut bytes, mut distintas) = (0, 0, 0);
        for archivo in muestras.iter().filter(|a| a.parents.contains(&carpeta.id)) {
            match drive.descargar(archivo, &carpeta.name, destino).await {
                Ok(Some(tamano)) => {
                    correctas += 1;
                    bytes += tamano;
                }
                Ok(None) => distintas += 1,
                Err(e) => {
                    eprintln!("{e}");
                    distintas += 1;
                }
            }
        }
        println!(
            "{}: descargadas={correctas}, bytes={bytes}, coinciden={correctas}, diferentes={distintas}",
            carpeta.name
        );
        todo_bien &= distintas == 0;
    }
    println!("Nombres de la lista que no aparecieron: {faltantes}");
    Ok(todo_bien)
}

async fn rechazos(drive: &Drive) -> Result<bool, ErrorDrive> {
    let invalido = Drive::nuevo(BASE.into(), "token-inventado".into())?;
    let casos = [
        ("token inventado", invalido.marca().await.map(|_| ())),
        ("identificador inexistente", drive.rechazo_archivo().await),
        (
            "marca inválida",
            drive.cambios("marca-invalida").await.map(|_| ()),
        ),
        ("página inválida", drive.rechazo_pagina().await),
    ];
    let mut bien = true;
    for (caso, resultado) in casos {
        match resultado {
            Err(error @ ErrorDrive::Rechazo { .. }) => println!("{caso}: {error}"),
            Err(error) => {
                eprintln!("{caso}: {error}");
                bien = false;
            }
            Ok(()) => {
                eprintln!("{caso}: se esperaba un rechazo");
                bien = false;
            }
        }
    }
    Ok(bien)
}
