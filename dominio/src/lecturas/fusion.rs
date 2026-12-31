use std::collections::{HashMap, hash_map::Entry};

use super::{Campo, Clave, Contenido, Registro};
use crate::fuentes::Momento;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Guardado {
    pub nuevas: usize,
    pub corregidas: usize,
    pub repetidas: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Fusion {
    pub escribir: Vec<Registro>,
    pub resultado: Guardado,
}

/// Decide qué escribir a partir de los grupos devueltos por `registros`.
pub fn fusionar(previos: &HashMap<Clave, Registro>, entrantes: Vec<Vec<Registro>>) -> Fusion {
    let mut finales = HashMap::new();
    let mut orden = Vec::new();
    for registro in entrantes.iter().flatten() {
        match finales.entry(&registro.clave) {
            Entry::Vacant(celda) => {
                orden.push(&registro.clave);
                let previo = previos.get(&registro.clave);
                celda.insert(
                    previo
                        .filter(|p| !reemplaza(registro, p))
                        .unwrap_or(registro),
                );
            }
            Entry::Occupied(mut celda) if reemplaza(registro, celda.get()) => {
                celda.insert(registro);
            }
            Entry::Occupied(_) => {}
        }
    }

    let cambio = |clave| {
        previos
            .get(clave)
            .is_none_or(|p| !mismo_contenido(finales[clave], p))
    };
    let mut datos = HashMap::new();
    let mut resultado = Guardado::default();
    for grupo in &entrantes {
        if let Some(principal) = grupo.first() {
            *datos.entry(&principal.clave).or_insert(false) |=
                grupo.iter().any(|r| cambio(&r.clave));
            resultado.repetidas += 1;
        }
    }
    for (clave, cambio) in datos {
        if !previos.contains_key(clave) {
            resultado.nuevas += 1;
        } else if cambio {
            resultado.corregidas += 1;
        }
    }
    resultado.repetidas -= resultado.nuevas + resultado.corregidas;

    let escribir = orden
        .into_iter()
        .filter(|&clave| cambio(clave) || previos[clave].fecha != finales[clave].fecha)
        .map(|clave| finales[clave].clone())
        .collect();
    Fusion {
        escribir,
        resultado,
    }
}

fn gana(entrante: &Registro, guardado: &Registro) -> bool {
    entrante.fecha >= guardado.fecha
}

fn reemplaza(entrante: &Registro, guardado: &Registro) -> bool {
    gana(entrante, guardado)
        && (entrante.fecha != guardado.fecha || !mismo_contenido(entrante, guardado))
}

fn mismo_contenido(a: &Registro, b: &Registro) -> bool {
    let principal = matches!(
        a.clave.campo,
        Campo::Pulso | Campo::Oxigeno | Campo::Pasos | Campo::Actividad
    );
    if principal && a.desfase != b.desfase {
        return false;
    }
    match (a.contenido, b.contenido) {
        (Contenido::Valor(a), Contenido::Valor(b)) => a == b,
        (Contenido::Pasos { fin: a, pasos: x }, Contenido::Pasos { fin: b, pasos: y }) => {
            x == y && mismo_fin(a, b)
        }
        (Contenido::Actividad { fin: a, tipo: x }, Contenido::Actividad { fin: b, tipo: y }) => {
            x == y && mismo_fin(a, b)
        }
        _ => false,
    }
}

fn mismo_fin(a: Momento, b: Momento) -> bool {
    a == b && a.offset() == b.offset()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fuentes::{Dispositivo, TipoActividad};
    use chrono::{DateTime, FixedOffset};
    use proptest::prelude::*;

    fn momento(segundos: i64) -> Momento {
        DateTime::from_timestamp_secs(segundos)
            .unwrap()
            .fixed_offset()
    }

    fn registro(campo: Campo, instante: i64, fecha: i64, contenido: Contenido) -> Registro {
        Registro {
            clave: Clave {
                dispositivo: Dispositivo::nuevo("reloj de prueba").unwrap(),
                campo,
                instante: momento(instante).to_utc(),
            },
            desfase: *momento(instante).offset(),
            contenido,
            fecha: momento(fecha),
        }
    }

    fn pulso(instante: i64, fecha: i64, valor: u8) -> Registro {
        registro(
            Campo::Pulso,
            instante,
            fecha,
            Contenido::Valor(f64::from(valor)),
        )
    }

    fn aplicar(previos: &mut HashMap<Clave, Registro>, fusion: Fusion) {
        previos.extend(fusion.escribir.into_iter().map(|r| (r.clave.clone(), r)));
    }

    #[test]
    fn fechas_anteriores_iguales_y_posteriores_con_valores_iguales_y_distintos() {
        let previo = pulso(0, 2, 70);
        let previos = HashMap::from([(previo.clave.clone(), previo)]);
        for (fecha, valor, escrituras, correcciones) in [
            (1, 70, 0, 0),
            (1, 80, 0, 0),
            (2, 70, 0, 0),
            (2, 80, 1, 1),
            (3, 70, 1, 0),
            (3, 80, 1, 1),
        ] {
            let fusion = fusionar(&previos, vec![vec![pulso(0, fecha, valor)]]);
            assert_eq!(fusion.escribir.len(), escrituras);
            assert_eq!(
                fusion.resultado,
                Guardado {
                    nuevas: 0,
                    corregidas: correcciones,
                    repetidas: 1 - correcciones,
                }
            );
        }
    }

    #[test]
    fn actualizar_la_fecha_de_un_repetido_protege_frente_a_un_archivo_intermedio() {
        let mut previos = HashMap::new();
        for (fecha, valor) in [(1, 70), (3, 70), (2, 80)] {
            let fusion = fusionar(&previos, vec![vec![pulso(0, fecha, valor)]]);
            aplicar(&mut previos, fusion);
        }
        let final_ = &previos[&pulso(0, 1, 70).clave];
        assert_eq!(final_.fecha, momento(3));
        assert!(matches!(final_.contenido, Contenido::Valor(70.0)));
    }

    #[test]
    fn cada_desfase_del_periodo_cuenta_como_correccion() {
        let contenido = |fin| Contenido::Pasos { fin, pasos: 7 };
        let original = registro(Campo::Pasos, 0, 2, contenido(momento(1)));
        let previo = HashMap::from([(original.clave.clone(), original.clone())]);
        let desfase = FixedOffset::east_opt(3600).unwrap();
        let inicio_local = Registro {
            desfase,
            ..original.clone()
        };
        let fin_local = Registro {
            contenido: contenido(momento(1).with_timezone(&desfase)),
            ..original
        };
        for entrante in [inicio_local, fin_local] {
            let fusion = fusionar(&previo, vec![vec![entrante]]);
            assert_eq!(fusion.resultado.corregidas, 1);
            assert_eq!(fusion.escribir.len(), 1);
        }
    }

    #[test]
    fn cambiar_solo_el_numero_de_pasos_corrige_y_escribe() {
        let fin = momento(1);
        let original = registro(Campo::Pasos, 0, 2, Contenido::Pasos { fin, pasos: 7 });
        let entrante = Registro {
            contenido: Contenido::Pasos { fin, pasos: 9 },
            ..original.clone()
        };
        let previos = HashMap::from([(original.clave.clone(), original)]);
        let fusion = fusionar(&previos, vec![vec![entrante]]);
        assert_eq!(
            fusion.resultado,
            Guardado {
                nuevas: 0,
                corregidas: 1,
                repetidas: 0
            }
        );
        let [escrito] = fusion.escribir.as_slice() else {
            panic!("se esperaba una escritura");
        };
        assert!(matches!(
            escrito.contenido,
            Contenido::Pasos { pasos: 9, .. }
        ));
    }

    #[test]
    fn cambiar_solo_el_tipo_de_actividad_corrige_y_escribe() {
        let fin = momento(1);
        let original = registro(
            Campo::Actividad,
            0,
            2,
            Contenido::Actividad {
                fin,
                tipo: TipoActividad::Caminata,
            },
        );
        let entrante = Registro {
            contenido: Contenido::Actividad {
                fin,
                tipo: TipoActividad::Carrera,
            },
            ..original.clone()
        };
        let previos = HashMap::from([(original.clave.clone(), original)]);
        let fusion = fusionar(&previos, vec![vec![entrante]]);
        assert_eq!(
            fusion.resultado,
            Guardado {
                nuevas: 0,
                corregidas: 1,
                repetidas: 0
            }
        );
        let [escrito] = fusion.escribir.as_slice() else {
            panic!("se esperaba una escritura");
        };
        assert!(matches!(
            escrito.contenido,
            Contenido::Actividad {
                tipo: TipoActividad::Carrera,
                ..
            }
        ));
    }

    #[test]
    fn una_cifra_se_corrige_con_su_fecha_aunque_el_principal_sea_mas_reciente() {
        let mut previos = HashMap::new();
        let clave = registro(Campo::ActividadCalorias, 0, 1, Contenido::Valor(10.0)).clave;
        for (fecha, cifra) in [(1, Some(10.0)), (3, None), (2, Some(20.0))] {
            let mut grupo = vec![registro(
                Campo::Actividad,
                0,
                fecha,
                Contenido::Actividad {
                    fin: momento(1),
                    tipo: TipoActividad::Caminata,
                },
            )];
            if let Some(valor) = cifra {
                grupo.push(registro(
                    Campo::ActividadCalorias,
                    0,
                    fecha,
                    Contenido::Valor(valor),
                ));
            }
            let fusion = fusionar(&previos, vec![grupo]);
            aplicar(&mut previos, fusion);
        }
        assert_eq!(previos[&clave].fecha, momento(2));
        assert!(matches!(previos[&clave].contenido, Contenido::Valor(20.0)));
    }

    #[test]
    fn las_repeticiones_del_lote_se_cuentan_segun_el_estado_final() {
        let original = pulso(0, 1, 70);
        let previos = HashMap::from([(original.clave.clone(), original.clone())]);
        let otro = pulso(0, 1, 80);
        let vuelve = fusionar(&previos, vec![vec![otro.clone()], vec![original.clone()]]);
        assert_eq!(vuelve.resultado.repetidas, 2);
        assert!(vuelve.escribir.is_empty());
        let cambia = fusionar(
            &previos,
            vec![vec![original], vec![otro.clone()], vec![otro]],
        );
        assert_eq!(cambia.resultado.corregidas, 1);
        assert_eq!(cambia.resultado.repetidas, 2);
        assert_eq!(cambia.escribir.len(), 1);
    }

    #[test]
    fn una_cifra_antigua_completa_una_actividad_y_una_ausencia_no_la_borra() {
        let actividad = |fecha| {
            registro(
                Campo::Actividad,
                0,
                fecha,
                Contenido::Actividad {
                    fin: momento(1),
                    tipo: TipoActividad::Caminata,
                },
            )
        };
        let cifra = registro(Campo::ActividadPasos, 0, 1, Contenido::Valor(0.0));
        let mut previos = HashMap::from([(actividad(2).clave, actividad(2))]);
        let completa = fusionar(
            &previos,
            vec![vec![actividad(1)], vec![actividad(1), cifra.clone()]],
        );
        assert_eq!(completa.resultado.corregidas, 1);
        assert_eq!(completa.resultado.repetidas, 1);
        assert_eq!(completa.escribir.len(), 1);
        assert_eq!(completa.escribir[0].clave, cifra.clave);
        aplicar(&mut previos, completa);
        let omite = fusionar(&previos, vec![vec![actividad(3)]]);
        assert_eq!(omite.resultado.repetidas, 1);
        assert_eq!(omite.escribir.len(), 1);
        aplicar(&mut previos, omite);
        assert_eq!(previos[&cifra.clave].fecha, momento(1));
    }

    proptest! {
        #[test]
        fn fechas_distintas_dan_el_maximo_por_clave_en_cualquier_orden(
            entradas in prop::collection::vec((0i64..5, 1u8..100, any::<bool>()), 0..30)
                .prop_map(|entradas| (1i64..).zip(entradas).collect::<Vec<_>>())
                .prop_shuffle(),
        ) {
            let mut modelo = HashMap::new();
            let lotes: Vec<_> = entradas.into_iter().map(|(fecha, (instante, valor, presente))| {
                let principal = registro(Campo::Actividad, instante, fecha, Contenido::Actividad {
                    fin: momento(instante + 1), tipo: TipoActividad::Caminata,
                });
                let mut grupo = vec![principal];
                if presente {
                    grupo.push(registro(Campo::ActividadCalorias, instante, fecha,
                                        Contenido::Valor(f64::from(valor))));
                }
                for r in &grupo {
                    let cifra = (r.clave.campo == Campo::ActividadCalorias).then_some(valor);
                    let vigente = modelo.entry(r.clave.clone()).or_insert((fecha, cifra));
                    if fecha > vigente.0 {
                        *vigente = (fecha, cifra);
                    }
                }
                vec![grupo]
            }).collect();
            let filas = |lote: &[Vec<Vec<Registro>>]| {
                let mut previos = HashMap::new();
                for grupos in lote {
                    let fusion = fusionar(&previos, grupos.clone());
                    aplicar(&mut previos, fusion);
                }
                previos.into_iter().map(|(clave, r)| {
                    let cifra = match r.contenido {
                        Contenido::Valor(valor) => Some(valor),
                        _ => None,
                    };
                    (clave, (r.fecha.timestamp(), cifra))
                }).collect::<HashMap<_, _>>()
            };
            let esperado = modelo.into_iter().map(|(k, (f, v))| (k, (f, v.map(f64::from))))
                .collect::<HashMap<_, _>>();
            prop_assert_eq!(filas(&lotes), esperado);
        }

        #[test]
        fn repetir_un_lote_con_duplicados_no_escribe_y_el_conteo_suma_su_longitud(
            entradas in prop::collection::vec((0i64..5, 1u8..100), 0..30),
        ) {
            let lote: Vec<_> = entradas.iter().map(|&(i, v)| vec![pulso(i, 1, v)]).collect();
            let mut previos = HashMap::new();
            let primera = fusionar(&previos, lote.clone());
            let Guardado { nuevas, corregidas, repetidas } = primera.resultado;
            prop_assert_eq!(nuevas + corregidas + repetidas, lote.len());
            aplicar(&mut previos, primera);
            let segunda = fusionar(&previos, lote);
            prop_assert!(segunda.escribir.is_empty());
            prop_assert_eq!(segunda.resultado,
                Guardado { nuevas: 0, corregidas: 0, repetidas: entradas.len() });
        }
    }

    #[test]
    fn un_lote_vacio_no_escribe_ni_cuenta() {
        let fusion = fusionar(&HashMap::new(), vec![]);
        assert!(fusion.escribir.is_empty());
        assert_eq!(fusion.resultado, Guardado::default());
    }
}
