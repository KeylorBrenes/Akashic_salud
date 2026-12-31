use crate::foto::{Archivo, CARPETA, Cambio};
use reqwest::{Client, Response, Url};
use serde::{Deserialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, DirBuilder, File, OpenOptions},
    io::{self, BufRead, BufReader, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
    time::Duration,
};

const CAMPOS: &str = "id,name,parents,size,sha256Checksum,createdTime,modifiedTime,trashed,mimeType,capabilities(canEdit)";
const PAGINAS: usize = 1000;

#[derive(Debug, thiserror::Error)]
pub enum ErrorDrive {
    #[error("HTTP {codigo}: {razon}")]
    Rechazo { codigo: u16, razon: String },
    #[error("fallo de red")]
    Red,
    #[error("respuesta inesperada")]
    Respuesta,
    #[error("consulta incompleta")]
    Incompleta,
    #[error("fallo al guardar la muestra")]
    Archivo,
    #[error("falta la clave o no se entiende")]
    Clave,
    #[error("no se obtuvo acceso con la credencial")]
    Credencial,
}

pub struct Drive {
    http: Client,
    base: Url,
    token: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pagina {
    next_page_token: Option<String>,
    new_start_page_token: Option<String>,
    #[serde(default)]
    incomplete_search: bool,
    #[serde(default)]
    files: Vec<Archivo>,
    #[serde(default)]
    changes: Vec<Cambio>,
}

#[derive(PartialEq, Eq)]
pub struct Cambios {
    pub paginas: usize,
    pub marca: String,
    pub cambios: Vec<Cambio>,
}

impl Drive {
    pub fn nuevo(base: String, token: String) -> Result<Self, ErrorDrive> {
        let base = Url::parse(&base).map_err(|_| ErrorDrive::Respuesta)?;
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(30))
            .timeout(Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| ErrorDrive::Red)?;
        Ok(Self { http, base, token })
    }

    async fn pedir(
        &self,
        ruta: &[&str],
        consulta: &[(&str, &str)],
        segundos: u64,
    ) -> Result<Response, ErrorDrive> {
        let mut url = self.base.clone();
        url.path_segments_mut()
            .map_err(|_| ErrorDrive::Respuesta)?
            .pop_if_empty()
            .extend(ruta);
        url.query_pairs_mut().extend_pairs(consulta);
        let respuesta = self
            .http
            .get(url)
            .bearer_auth(&self.token)
            .timeout(Duration::from_secs(segundos))
            .send()
            .await
            .map_err(|_| ErrorDrive::Red)?;
        if respuesta.status().is_success() {
            return Ok(respuesta);
        }
        let codigo = respuesta.status().as_u16();
        let cuerpo = respuesta.json::<serde_json::Value>().await.ok();
        let razon = cuerpo.as_ref().and_then(|v| {
            v.pointer("/error/errors/0/reason")
                .or_else(|| v.pointer("/error/status"))
                .and_then(|dato| dato.as_str())
                .filter(|razon| motivo_valido(razon))
        });
        Err(ErrorDrive::Rechazo {
            codigo,
            razon: razon.unwrap_or("sin motivo").into(),
        })
    }

    async fn json<T: DeserializeOwned>(
        &self,
        ruta: &[&str],
        consulta: &[(&str, &str)],
    ) -> Result<T, ErrorDrive> {
        self.pedir(ruta, consulta, 30)
            .await?
            .json()
            .await
            .map_err(|_| ErrorDrive::Respuesta)
    }

    pub async fn marca(&self) -> Result<String, ErrorDrive> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Marca {
            start_page_token: String,
        }
        Ok(self
            .json::<Marca>(
                &["changes", "startPageToken"],
                &[("fields", "startPageToken")],
            )
            .await?
            .start_page_token)
    }

    pub async fn listar(&self, carpeta: Option<&str>) -> Result<Vec<Archivo>, ErrorDrive> {
        let q = match carpeta {
            Some(id) => format!(
                "'{}' in parents and trashed = false",
                id.replace('\\', "\\\\").replace('\'', "\\'")
            ),
            None => format!("mimeType = '{CARPETA}' and trashed = false"),
        };
        self.listar_consulta(&q).await
    }

    pub async fn visibles(&self) -> Result<Vec<Archivo>, ErrorDrive> {
        self.listar_consulta("trashed = false").await
    }

    async fn listar_consulta(&self, q: &str) -> Result<Vec<Archivo>, ErrorDrive> {
        let campos = format!("nextPageToken,incompleteSearch,files({CAMPOS})");
        let mut archivos = Vec::new();
        let mut actual = String::new();
        for _ in 0..PAGINAS {
            let mut consulta = vec![("q", q), ("fields", campos.as_str()), ("pageSize", "1000")];
            if !actual.is_empty() {
                consulta.push(("pageToken", &actual));
            }
            let pagina: Pagina = self.json(&["files"], &consulta).await?;
            if pagina.incomplete_search {
                return Err(ErrorDrive::Incompleta);
            }
            archivos.extend(pagina.files);
            match pagina.next_page_token {
                Some(token) if token != actual && !token.is_empty() => actual = token,
                Some(_) => return Err(ErrorDrive::Incompleta),
                None => return Ok(archivos),
            }
        }
        Err(ErrorDrive::Incompleta)
    }

    pub async fn cambios(&self, marca: &str) -> Result<Cambios, ErrorDrive> {
        let campos =
            format!("nextPageToken,newStartPageToken,changes(fileId,removed,file({CAMPOS}))");
        let mut actual = marca.to_owned();
        let mut cambios = Vec::new();
        for paginas in 1..=PAGINAS {
            let pagina: Pagina = self
                .json(
                    &["changes"],
                    &[
                        ("pageToken", &actual),
                        ("pageSize", "1000"),
                        ("includeRemoved", "true"),
                        ("restrictToMyDrive", "false"),
                        ("fields", &campos),
                    ],
                )
                .await?;
            if pagina
                .changes
                .iter()
                .any(|c| !c.removed && c.file.as_ref().is_none_or(|a| a.id != c.file_id))
            {
                return Err(ErrorDrive::Respuesta);
            }
            cambios.extend(pagina.changes);
            match pagina.next_page_token {
                Some(token) if token != actual && !token.is_empty() => actual = token,
                Some(_) => return Err(ErrorDrive::Incompleta),
                None => {
                    return Ok(Cambios {
                        paginas,
                        marca: pagina.new_start_page_token.ok_or(ErrorDrive::Respuesta)?,
                        cambios,
                    });
                }
            }
        }
        Err(ErrorDrive::Incompleta)
    }

    async fn contenido(&self, id: &str) -> Result<Response, ErrorDrive> {
        self.pedir(&["files", id], &[("alt", "media")], 120).await
    }

    pub async fn rechazo_archivo(&self) -> Result<(), ErrorDrive> {
        self.contenido("identificador-inexistente")
            .await
            .map(|_| ())
    }

    pub async fn rechazo_pagina(&self) -> Result<(), ErrorDrive> {
        self.json::<Pagina>(
            &["files"],
            &[
                ("pageToken", "pagina-invalida"),
                ("fields", "nextPageToken"),
            ],
        )
        .await
        .map(|_| ())
    }

    pub async fn descargar(
        &self,
        archivo: &Archivo,
        carpeta: &str,
        raiz: &Path,
    ) -> Result<Option<u64>, ErrorDrive> {
        if !nombre_valido(carpeta) || !nombre_valido(&archivo.name) {
            return Err(ErrorDrive::Archivo);
        }
        let (Some(tamano), Some(huella)) = (
            archivo.size.as_deref().and_then(|s| s.parse::<u64>().ok()),
            &archivo.sha256_checksum,
        ) else {
            return Ok(None);
        };
        let dir = raiz.join(carpeta.replace(':', "-"));
        crear_carpeta(raiz)?;
        crear_carpeta(&dir)?;
        let nombre = archivo.name.replace(':', "-");
        let destino = dir.join(&nombre);
        match fs::symlink_metadata(&destino) {
            Ok(meta) if meta.is_file() => {
                let mut existente =
                    BufReader::new(File::open(&destino).map_err(|_| ErrorDrive::Archivo)?);
                let mut hash = Sha256::new();
                loop {
                    let parte = existente.fill_buf().map_err(|_| ErrorDrive::Archivo)?;
                    if parte.is_empty() {
                        break;
                    }
                    hash.update(parte);
                    let cantidad = parte.len();
                    existente.consume(cantidad);
                }
                return Ok((meta.len() == tamano && coincide(hash, huella)).then_some(tamano));
            }
            Ok(_) => return Err(ErrorDrive::Archivo),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return Err(ErrorDrive::Archivo),
        }
        let parcial = dir.join(format!("{nombre}.parcial"));
        match fs::remove_file(&parcial) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return Err(ErrorDrive::Archivo),
        }
        let salida = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&parcial)
            .map_err(|_| ErrorDrive::Archivo)?;
        let resultado = self
            .escribir(&archivo.id, salida, tamano, huella)
            .await
            .and_then(|bytes| {
                if bytes.is_some() {
                    fs::hard_link(&parcial, destino).map_err(|_| ErrorDrive::Archivo)?;
                }
                Ok(bytes)
            });
        fs::remove_file(parcial).map_err(|_| ErrorDrive::Archivo)?;
        resultado
    }

    async fn escribir(
        &self,
        id: &str,
        mut salida: File,
        tamano: u64,
        huella: &str,
    ) -> Result<Option<u64>, ErrorDrive> {
        let mut respuesta = self.contenido(id).await?;
        let mut hash = Sha256::new();
        let mut bytes = 0;
        while let Some(parte) = respuesta.chunk().await.map_err(|_| ErrorDrive::Red)? {
            bytes += parte.len() as u64;
            if bytes > tamano {
                return Ok(None);
            }
            salida.write_all(&parte).map_err(|_| ErrorDrive::Archivo)?;
            hash.update(&parte);
        }
        Ok((bytes == tamano && coincide(hash, huella)).then_some(bytes))
    }
}

fn motivo_valido(razon: &str) -> bool {
    (1..=64).contains(&razon.len()) && razon.bytes().all(|b| b.is_ascii_alphabetic() || b == b'_')
}

fn coincide(hash: Sha256, huella: &str) -> bool {
    use std::fmt::Write as _;
    let mut hexadecimal = String::with_capacity(64);
    for byte in hash.finalize() {
        if write!(hexadecimal, "{byte:02x}").is_err() {
            return false;
        }
    }
    hexadecimal.eq_ignore_ascii_case(huella)
}

fn nombre_valido(nombre: &str) -> bool {
    !matches!(nombre, "" | "." | "..")
        && !nombre.contains(['/', '\\'])
        && !nombre.chars().any(char::is_control)
}

fn crear_carpeta(ruta: &Path) -> Result<(), ErrorDrive> {
    match DirBuilder::new().mode(0o700).create(ruta) {
        Ok(()) => Ok(()),
        Err(e)
            if e.kind() == io::ErrorKind::AlreadyExists
                && fs::symlink_metadata(ruta).is_ok_and(|meta| meta.is_dir()) =>
        {
            Ok(())
        }
        Err(_) => Err(ErrorDrive::Archivo),
    }
}

#[cfg(test)]
mod pruebas {
    use super::motivo_valido;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn el_motivo_admite_solo_letras_ascii_y_guion_bajo(
            valido in "[A-Za-z_]{1,64}",
            invalido in "[0-9 .á]",
        ) {
            prop_assert!(motivo_valido(&valido));
            let con_caracter_invalido = format!("{invalido}{valido}");
            prop_assert!(!motivo_valido(&con_caracter_invalido));
            prop_assert!(!motivo_valido(""));
            prop_assert!(!motivo_valido(&"A".repeat(65)));
        }
    }
}
