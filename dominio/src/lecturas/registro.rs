use chrono::{DateTime, FixedOffset, SubsecRound, Utc};

use crate::fuentes::{
    Dato, DatoInvalido, Dispositivo, Lectura, Momento, Periodo, Senal, TipoActividad,
};

/// Cada cosa que se guarda con su propia fecha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Campo {
    Pulso,
    Oxigeno,
    Pasos,
    Actividad,
    ActividadDistancia,
    ActividadCalorias,
    ActividadPasos,
    ActividadPulsoPromedio,
    ActividadPulsoMaximo,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Clave {
    pub dispositivo: Dispositivo,
    pub campo: Campo,
    pub instante: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy)]
pub enum Contenido {
    Valor(f64),
    Pasos { fin: Momento, pasos: u32 },
    Actividad { fin: Momento, tipo: TipoActividad },
}

#[derive(Debug, Clone)]
pub struct Registro {
    pub clave: Clave,
    pub desfase: FixedOffset,
    pub contenido: Contenido,
    pub fecha: Momento,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Rechazo {
    #[error("todavía no se guarda: {0}")]
    SenalNoAdmitida(Senal),
    #[error(transparent)]
    DatoInvalido(#[from] DatoInvalido),
}

/// Convierte cada lectura. El primer registro de cada grupo identifica el dato.
pub fn registros(lecturas: &[Lectura], fecha: Momento) -> Result<Vec<Vec<Registro>>, Rechazo> {
    let fecha = fecha.trunc_subsecs(6);
    lecturas
        .iter()
        .map(|lectura| convertir(lectura, fecha))
        .collect()
}

fn convertir(lectura: &Lectura, fecha: Momento) -> Result<Vec<Registro>, Rechazo> {
    let crear = |campo, inicio: Momento, contenido| Registro {
        clave: Clave {
            dispositivo: lectura.dispositivo.clone(),
            campo,
            instante: inicio.to_utc(),
        },
        desfase: *inicio.offset(),
        contenido,
        fecha,
    };
    match &lectura.dato {
        Dato::Medicion(medicion) => {
            let campo = match medicion.senal() {
                Senal::Pulso => Campo::Pulso,
                Senal::Oxigeno => Campo::Oxigeno,
                senal => return Err(Rechazo::SenalNoAdmitida(senal)),
            };
            let inicio = medicion.momento().trunc_subsecs(6);
            Ok(vec![crear(
                campo,
                inicio,
                Contenido::Valor(medicion.valor()),
            )])
        }
        Dato::Cantidad(cantidad) => {
            let (inicio, fin) = extremos(cantidad.periodo())?;
            let contenido = Contenido::Pasos {
                fin,
                pasos: cantidad.valor(),
            };
            Ok(vec![crear(Campo::Pasos, inicio, contenido)])
        }
        Dato::Actividad(actividad) => {
            let (inicio, fin) = extremos(actividad.periodo())?;
            let contenido = Contenido::Actividad {
                fin,
                tipo: actividad.tipo(),
            };
            let mut grupo = vec![crear(Campo::Actividad, inicio, contenido)];
            let resumen = actividad.resumen();
            let cifras = [
                (Campo::ActividadDistancia, resumen.distancia_m),
                (Campo::ActividadCalorias, resumen.calorias),
                (Campo::ActividadPasos, resumen.pasos.map(f64::from)),
                (Campo::ActividadPulsoPromedio, resumen.pulso_promedio),
                (Campo::ActividadPulsoMaximo, resumen.pulso_maximo),
            ];
            grupo.extend(cifras.into_iter().filter_map(|(campo, valor)| {
                valor.map(|valor| crear(campo, inicio, Contenido::Valor(valor)))
            }));
            Ok(grupo)
        }
        Dato::Sueno(_) => Err(Rechazo::SenalNoAdmitida(Senal::Sueno)),
    }
}

fn extremos(periodo: Periodo) -> Result<(Momento, Momento), DatoInvalido> {
    let inicio = periodo.inicio().trunc_subsecs(6);
    let fin = periodo.fin().trunc_subsecs(6);
    Periodo::nuevo(inicio, fin)?;
    Ok((inicio, fin))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fuentes::{Actividad, Cantidad, Fase, Medicion, Resumen, Sueno, Tramo};
    use proptest::prelude::*;

    fn t(texto: &str) -> Momento {
        texto.parse().unwrap()
    }

    fn lectura(dato: Dato) -> Lectura {
        Lectura {
            dispositivo: Dispositivo::nuevo("reloj de prueba").unwrap(),
            dato,
        }
    }

    #[test]
    fn un_lote_vacio_no_produce_registros() {
        let fecha = "1970-01-01T00:00:00Z".parse().unwrap();
        assert!(registros(&[], fecha).unwrap().is_empty());
    }

    #[test]
    fn cada_senal_tiene_su_campo_y_cada_cifra_presente_su_registro() {
        let inicio = t("1970-01-01T00:00:00.000001999Z");
        let fin = t("1970-01-01T00:00:00.000002999Z");
        let periodo = Periodo::nuevo(inicio, fin).unwrap();
        let actividad = |resumen| {
            lectura(Dato::Actividad(
                Actividad::nueva(TipoActividad::Caminata, periodo, resumen).unwrap(),
            ))
        };
        let lecturas = [
            lectura(Dato::Medicion(Medicion::pulso(inicio, 75.0).unwrap())),
            lectura(Dato::Medicion(Medicion::oxigeno(inicio, 98.0).unwrap())),
            lectura(Dato::Cantidad(Cantidad::pasos(periodo, 7))),
            actividad(Resumen {
                distancia_m: Some(12.0),
                calorias: Some(4.0),
                pasos: Some(7),
                pulso_promedio: Some(75.0),
                pulso_maximo: Some(90.0),
            }),
            actividad(Resumen {
                pasos: Some(0),
                ..Resumen::default()
            }),
            actividad(Resumen::default()),
        ];
        let grupos = registros(&lecturas, fin).unwrap();
        let campos: Vec<Vec<_>> = grupos
            .iter()
            .map(|grupo| grupo.iter().map(|r| r.clave.campo).collect())
            .collect();
        assert_eq!(
            campos,
            [
                vec![Campo::Pulso],
                vec![Campo::Oxigeno],
                vec![Campo::Pasos],
                vec![
                    Campo::Actividad,
                    Campo::ActividadDistancia,
                    Campo::ActividadCalorias,
                    Campo::ActividadPasos,
                    Campo::ActividadPulsoPromedio,
                    Campo::ActividadPulsoMaximo
                ],
                vec![Campo::Actividad, Campo::ActividadPasos],
                vec![Campo::Actividad],
            ]
        );
        assert!(matches!(grupos[4][1].contenido, Contenido::Valor(0.0)));
        let fin_truncado = t("1970-01-01T00:00:00.000002Z");
        assert!(
            matches!(grupos[2][0].contenido, Contenido::Pasos { fin, pasos: 7 }
            if fin == fin_truncado)
        );
        assert!(matches!(grupos[3][0].contenido,
            Contenido::Actividad { fin, tipo: TipoActividad::Caminata } if fin == fin_truncado));
    }

    #[test]
    fn un_periodo_vacio_al_truncar_rechaza_pasos_y_actividad() {
        let inicio = t("1970-01-01T00:00:00.000001001Z");
        let fin = t("1970-01-01T00:00:00.000001999Z");
        let periodo = Periodo::nuevo(inicio, fin).unwrap();
        for dato in [
            Dato::Cantidad(Cantidad::pasos(periodo, 7)),
            Dato::Actividad(
                Actividad::nueva(TipoActividad::Caminata, periodo, Resumen::default()).unwrap(),
            ),
        ] {
            assert_eq!(
                registros(&[lectura(dato)], fin).unwrap_err(),
                Rechazo::DatoInvalido(DatoInvalido::PeriodoInvertido)
            );
        }
    }

    #[test]
    fn el_sueno_entre_lecturas_validas_rechaza_el_lote() {
        let inicio = t("1970-01-01T00:00:00Z");
        let fin = t("1970-01-01T00:01:00Z");
        let pulso = lectura(Dato::Medicion(Medicion::pulso(inicio, 75.0).unwrap()));
        let sueno = Sueno::nuevo(vec![Tramo {
            periodo: Periodo::nuevo(inicio, fin).unwrap(),
            fase: Fase::Ligero,
        }])
        .unwrap();
        let error =
            registros(&[pulso.clone(), lectura(Dato::Sueno(sueno)), pulso], fin).unwrap_err();
        assert_eq!(error, Rechazo::SenalNoAdmitida(Senal::Sueno));
        assert_eq!(error.to_string(), "todavía no se guarda: sueño");
    }

    proptest! {
        #[test]
        fn trunca_hacia_el_pasado_y_la_clave_ignora_el_desfase(
            segundos in -10i64..10, nanos in 0u32..1_000_000_000, desfase in -43_200i32..43_200,
        ) {
            let instante = DateTime::from_timestamp(segundos, nanos).unwrap();
            let utc = instante.fixed_offset();
            let local = instante.with_timezone(&FixedOffset::east_opt(desfase).unwrap());
            let lecturas = [utc, local].map(|inicio|
                lectura(Dato::Medicion(Medicion::pulso(inicio, 75.0).unwrap())));
            let grupos = registros(&lecturas, local).unwrap();
            let esperado = DateTime::from_timestamp_micros(
                segundos * 1_000_000 + i64::from(nanos / 1_000)).unwrap();
            prop_assert_eq!(&grupos[0][0].clave, &grupos[1][0].clave);
            prop_assert_eq!(grupos[1][0].clave.instante, esperado);
            prop_assert_eq!(grupos[1][0].fecha.to_utc(), esperado);
            prop_assert_eq!(grupos[1][0].desfase, *local.offset());
        }
    }
}
