use serde::{Deserialize, Serialize};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};

pub const CARPETA: &str = "application/vnd.google-apps.folder";

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Archivo {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub parents: Vec<String>,
    pub size: Option<String>,
    pub sha256_checksum: Option<String>,
    pub created_time: Option<String>,
    pub modified_time: Option<String>,
    #[serde(default)]
    pub trashed: bool,
    pub mime_type: Option<String>,
    pub capabilities: Option<Permisos>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Permisos {
    pub can_edit: Option<bool>,
}

#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cambio {
    pub file_id: String,
    #[serde(default)]
    pub removed: bool,
    pub file: Option<Archivo>,
}

#[derive(Serialize, Deserialize)]
pub struct Foto {
    pub marca: String,
    pub carpetas: Vec<Archivo>,
    pub archivos: BTreeMap<String, Archivo>,
    pub fuera: usize,
}

pub fn mismas_carpetas(antes: &[Archivo], despues: &[Archivo]) -> bool {
    antes.len() == despues.len()
        && antes
            .iter()
            .all(|a| despues.iter().any(|b| a.id == b.id && a.name == b.name))
}

pub fn patron(nombre: &str) -> String {
    const MESES: [&str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];
    let mut resultado = String::new();
    for parte in nombre.split_inclusive(|c: char| !c.is_alphabetic()) {
        let palabra = parte.trim_end_matches(|c: char| !c.is_alphabetic());
        if MESES.contains(&palabra.to_ascii_lowercase().as_str()) {
            resultado.push_str("<mes>");
        } else {
            resultado.push_str(palabra);
        }
        resultado.extend(
            parte[palabra.len()..]
                .chars()
                .map(|c| if c.is_ascii_digit() { '9' } else { c }),
        );
    }
    resultado
}

pub fn aplicar(foto: &mut Foto, cambios: &[Cambio]) {
    let carpetas: BTreeSet<_> = foto.carpetas.iter().map(|a| &a.id).collect();
    for cambio in cambios {
        if carpetas.contains(&cambio.file_id)
            || cambio
                .file
                .as_ref()
                .is_some_and(|a| a.mime_type.as_deref() == Some(CARPETA))
        {
            continue;
        }
        match &cambio.file {
            Some(a)
                if !cambio.removed
                    && !a.trashed
                    && a.parents.iter().any(|p| carpetas.contains(p)) =>
            {
                foto.archivos.insert(cambio.file_id.clone(), a.clone());
            }
            _ => {
                foto.archivos.remove(&cambio.file_id);
            }
        }
    }
}

pub fn comparar(antes: &Foto, despues: &Foto) -> BTreeMap<String, [usize; 4]> {
    let mut totales = BTreeMap::<_, [usize; 4]>::new();
    let mut quitados = BTreeMap::<_, usize>::new();
    for (id, a) in &antes.archivos {
        let carpeta = a.parents.first().cloned().unwrap_or_default();
        if let Some(b) = despues.archivos.get(id) {
            if a.name != b.name
                || a.sha256_checksum != b.sha256_checksum
                || a.modified_time != b.modified_time
                || a.created_time != b.created_time
                || a.parents != b.parents
            {
                totales
                    .entry(b.parents.first().cloned().unwrap_or_default())
                    .or_default()[2] += 1;
            }
        } else {
            *quitados.entry((carpeta, a.name.as_str())).or_default() += 1;
        }
    }
    for (id, a) in &despues.archivos {
        if !antes.archivos.contains_key(id) {
            let carpeta = a.parents.first().cloned().unwrap_or_default();
            let restantes = quitados
                .entry((carpeta.clone(), a.name.as_str()))
                .or_default();
            totales.entry(carpeta).or_default()[if *restantes > 0 { 3 } else { 0 }] += 1;
            *restantes = restantes.saturating_sub(1);
        }
    }
    for ((carpeta, _), cantidad) in quitados {
        if cantidad > 0 {
            totales.entry(carpeta).or_default()[1] += cantidad;
        }
    }
    totales
}

pub fn elegir<'a>(
    archivos: impl IntoIterator<Item = &'a Archivo>,
    lista: &[&str],
) -> (Vec<&'a Archivo>, usize) {
    let mut grupos = BTreeMap::<_, Vec<_>>::new();
    let mut seleccion = BTreeMap::new();
    let mut faltantes: BTreeSet<_> = lista.iter().copied().collect();
    for a in archivos {
        grupos
            .entry((a.parents.first(), patron(&a.name)))
            .or_default()
            .push(a);
        if lista.contains(&a.name.as_str()) {
            faltantes.remove(a.name.as_str());
            seleccion.insert(&a.id, a);
        }
    }
    for grupo in grupos.values() {
        let tamanos = || {
            grupo
                .iter()
                .filter_map(|a| Some((*a, a.size.as_ref()?.parse::<u64>().ok()?)))
        };
        let fechas = || {
            grupo
                .iter()
                .filter_map(|a| Some((*a, a.modified_time.as_ref()?)))
        };
        for a in [
            fechas()
                .min_by_key(|(a, fecha)| (*fecha, &a.id))
                .map(|(a, _)| a),
            fechas()
                .min_by_key(|(a, fecha)| (Reverse(*fecha), &a.id))
                .map(|(a, _)| a),
            tamanos()
                .min_by_key(|(a, tamano)| (*tamano, &a.id))
                .map(|(a, _)| a),
            tamanos()
                .min_by_key(|(a, tamano)| (Reverse(*tamano), &a.id))
                .map(|(a, _)| a),
        ]
        .into_iter()
        .flatten()
        {
            seleccion.insert(&a.id, a);
        }
    }
    (seleccion.into_values().collect(), faltantes.len())
}
