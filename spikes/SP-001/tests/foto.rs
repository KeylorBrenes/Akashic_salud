use proptest::prelude::*;
use sonda::foto::{Archivo, Cambio, Foto, aplicar, comparar, elegir, mismas_carpetas, patron};
use std::collections::BTreeMap;

fn archivo(id: u8) -> Archivo {
    Archivo {
        id: id.to_string(),
        name: "sueño 2001-05-07 06:30.csv".into(),
        parents: vec!["carpeta".into()],
        size: Some("10".into()),
        sha256_checksum: Some("huella".into()),
        created_time: Some("2001-05-07".into()),
        modified_time: Some("2001-05-07".into()),
        trashed: false,
        mime_type: None,
        capabilities: None,
    }
}

fn foto(ids: &[u8]) -> Foto {
    Foto {
        marca: "marca".into(),
        carpetas: vec![Archivo {
            id: "carpeta".into(),
            ..archivo(0)
        }],
        archivos: ids
            .iter()
            .map(|&id| (id.to_string(), archivo(id)))
            .collect(),
        fuera: 0,
    }
}

proptest! {
    #[test]
    fn las_carpetas_se_comparan_por_identificador_y_nombre(fecha in any::<String>()) {
        let antes = foto(&[]).carpetas;
        let mut despues = antes.clone();
        despues[0].modified_time = Some(fecha);
        prop_assert!(mismas_carpetas(&antes, &despues));
        despues[0].name.push('x');
        prop_assert!(!mismas_carpetas(&antes, &despues));
        despues[0].name = antes[0].name.clone();
        despues[0].id.push('x');
        prop_assert!(!mismas_carpetas(&antes, &despues));
    }

    #[test]
    fn el_patron_es_idempotente(nombre in any::<String>()) {
        let resultado = patron(&nombre);
        prop_assert_eq!(patron(&resultado), resultado.as_str());
        prop_assert!(!resultado.chars().any(|c| c.is_ascii_digit() && c != '9'));
    }

    #[test]
    fn aplicar_reconstruye_la_foto(
        anteriores in proptest::collection::vec(any::<u8>(), 0..30),
        posteriores in proptest::collection::vec(any::<u8>(), 0..30),
        fecha in any::<String>(),
    ) {
        let mut antes = foto(&anteriores);
        let mut despues = foto(&posteriores);
        for archivo in despues.archivos.values_mut() {
            archivo.modified_time = Some(fecha.clone());
        }
        let cambios: Vec<_> = antes.archivos.keys().filter(|id| !despues.archivos.contains_key(*id))
            .map(|id| Cambio { file_id: id.clone(), removed: true, file: None })
            .chain(despues.archivos.values().map(|a| Cambio {
                file_id: a.id.clone(), removed: false, file: Some(a.clone())
            })).collect();
        for _ in 0..2 {
            aplicar(&mut antes, &cambios);
            prop_assert!(antes.archivos == despues.archivos);
            prop_assert_eq!(comparar(&antes, &despues), BTreeMap::new());
        }
    }
}

#[test]
fn patrones_de_exportacion() {
    for (nombre, esperado) in [
        ("Daily 2001-07-01.csv", "Daily 9999-99-99.csv"),
        ("Weekly 2001-W20.csv", "Weekly 9999-W99.csv"),
        ("Monthly January 2001.csv", "Monthly <mes> 9999.csv"),
        ("Sleep 2001-01-03 07:52.csv", "Sleep 9999-99-99 99:99.csv"),
        ("Activity March_2001.fit", "Activity <mes>_9999.fit"),
    ] {
        assert_eq!(patron(nombre), esperado);
    }
}

#[test]
fn los_reemplazos_emparejan_nombres_uno_a_uno() {
    let cambios = comparar(&foto(&[1, 2, 3]), &foto(&[3, 4]));
    assert_eq!(cambios["carpeta"], [0, 1, 0, 1]);
}

#[test]
fn papelera_y_movimiento_fuera_quitan_archivos() {
    let mut antes = foto(&[1, 2]);
    aplicar(
        &mut antes,
        &[
            Cambio {
                file_id: "1".into(),
                removed: false,
                file: Some(Archivo {
                    trashed: true,
                    ..archivo(1)
                }),
            },
            Cambio {
                file_id: "2".into(),
                removed: false,
                file: Some(Archivo {
                    parents: vec!["otra".into()],
                    ..archivo(2)
                }),
            },
        ],
    );
    assert!(antes.archivos.is_empty());
}

#[test]
fn muestras_sin_duplicados_con_desempate_y_faltantes() {
    let uno = foto(&[2]);
    assert_eq!(elegir(uno.archivos.values(), &[]).0.len(), 1);
    let dos = foto(&[2, 1]);
    let (muestras, faltantes) = elegir(dos.archivos.values(), &["inexistente"]);
    assert_eq!(faltantes, 1);
    assert_eq!(
        muestras.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(),
        ["1"]
    );
}

#[test]
fn comparar_cuenta_las_cuatro_clases_de_cambio() {
    let mut antes = foto(&[1, 2, 3]);
    let mut despues = foto(&[2, 4, 5]);
    antes.archivos.get_mut("1").expect("baja").name = "baja 2001.csv".into();
    despues.archivos.get_mut("5").expect("alta").name = "alta 2001.csv".into();
    despues
        .archivos
        .get_mut("2")
        .expect("modificado")
        .sha256_checksum = Some("otra huella".into());
    assert_eq!(comparar(&antes, &despues)["carpeta"], [1, 1, 1, 1]);
}

#[test]
fn el_mas_grande_se_elige_aunque_su_fecha_sea_intermedia() {
    let mut foto = foto(&[1, 2, 3]);
    foto.archivos.get_mut("1").expect("antiguo").modified_time = Some("2001-05-06".into());
    foto.archivos.get_mut("2").expect("grande").size = Some("20".into());
    foto.archivos.get_mut("3").expect("nuevo").modified_time = Some("2001-05-08".into());
    let (muestras, _) = elegir(foto.archivos.values(), &[]);
    assert!(muestras.iter().any(|a| a.id == "2"));
}
