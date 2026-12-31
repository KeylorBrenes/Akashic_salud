use chrono::NaiveDate;
use dominio::{fechas::Periodo, metricas::*};
use proptest::prelude::*;
use std::{collections::BTreeSet, num::NonZeroUsize};

mod propiedades;

fn fecha(mes: u32, dia: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, mes, dia).expect("la fecha de prueba debe ser válida")
}

fn medida(dia: NaiveDate, valor: f64) -> Medida {
    Medida {
        dia,
        valor: Valor::nuevo(valor).expect("la lectura de prueba debe ser válida"),
    }
}

fn resumen(
    desde: NaiveDate,
    hasta: NaiveDate,
    hoy: NaiveDate,
    datos: &[Medida],
    parciales: &[NaiveDate],
    minimo: usize,
) -> Resumen {
    resumir(
        &Periodo::entre(desde, hasta).expect("el período de prueba debe ser válido"),
        hoy,
        datos,
        &parciales.iter().copied().collect::<BTreeSet<_>>(),
        NonZeroUsize::new(minimo).expect("el mínimo de prueba debe ser positivo"),
    )
}

fn cifras(c: Cifras, promedio: f64, minimo: f64, maximo: f64, cantidad: usize) {
    assert_eq!(
        (
            c.promedio.entregado(),
            c.minimo.valor(),
            c.maximo.valor(),
            c.cantidad
        ),
        (promedio, minimo, maximo, cantidad)
    );
}

fn un_dia(valores: &[f64]) -> Resumen {
    let dia = fecha(1, 5);
    let datos: Vec<_> = valores.iter().map(|&v| medida(dia, v)).collect();
    resumen(dia, dia, dia, &datos, &[], 1)
}

#[test]
fn ac_01_presion_del_periodo_cada_lectura_pesa_igual() {
    let lunes = fecha(1, 5);
    let martes = fecha(1, 6);
    let datos = [
        medida(lunes, 140.),
        medida(lunes, 142.),
        medida(lunes, 144.),
        medida(martes, 120.),
    ];
    cifras(
        resumen(lunes, martes, martes, &datos, &[], 1)
            .cifras
            .unwrap(),
        136.5,
        120.,
        144.,
        4,
    );
}

#[test]
fn ac_02_promedio_entregado_y_extremos_exactos() {
    let casos: &[(&[f64], f64, f64, f64)] = &[
        (&[120., 121., 123.], 121.33, 120., 123.),
        (&[72.34, 72.35], 72.35, 72.34, 72.35),
        (&[-72.34, -72.35], -72.35, -72.35, -72.34),
        (&[0.005], 0.01, 0.005, 0.005),
        (&[-0.005], -0.01, -0.005, -0.005),
        (&[0.004999], 0., 0.004999, 0.004999),
        (&[-0.004999], 0., -0.004999, -0.004999),
        (&[0.005, 0.005, 0.004999], 0., 0.004999, 0.005),
        (&[-0.005, -0.005, -0.004999], 0., -0.005, -0.004999),
        (&[-2., 0., 0.], -0.67, -2., 0.),
        (&[0.1; 10], 0.1, 0.1, 0.1),
    ];
    for &(valores, promedio, minimo, maximo) in casos {
        let r = un_dia(valores);
        cifras(r.cifras.unwrap(), promedio, minimo, maximo, valores.len());
        cifras(
            r.dias[0].cifras.unwrap(),
            promedio,
            minimo,
            maximo,
            valores.len(),
        );
    }
}

#[test]
fn ac_03_presion_de_dos_meses_con_lecturas_repetidas() {
    let enero = fecha(1, 31);
    let febrero = fecha(2, 1);
    let mut datos = [
        medida(febrero, 130.),
        medida(enero, 100.),
        medida(febrero, 130.),
        medida(febrero, 130.),
    ];
    let r = resumen(enero, febrero, febrero, &datos, &[], 1);
    cifras(r.cifras.unwrap(), 122.5, 100., 130., 4);
    cifras(r.dias[0].cifras.unwrap(), 100., 100., 100., 1);
    cifras(r.dias[1].cifras.unwrap(), 130., 130., 130., 3);
    datos.reverse();
    assert_eq!(r, resumen(enero, febrero, febrero, &datos, &[], 1));
}

// @adversarial
#[test]
fn ac_03_cancelacion_exacta_en_todas_las_permutaciones() {
    let valores = [1e9, 0.015, -1e9];
    let esperado = un_dia(&valores);
    for [a, b, c] in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let r = un_dia(&[valores[a], valores[b], valores[c]]);
        cifras(r.cifras.unwrap(), 0.01, -1e9, 1e9, 3);
        cifras(r.dias[0].cifras.unwrap(), 0.01, -1e9, 1e9, 3);
        assert_eq!(r, esperado);
    }
}

// @adversarial
#[test]
fn ac_03_igualdad_del_promedio_conserva_fracciones_y_millonesimas() {
    let promedio = |valores: &[f64]| un_dia(valores).cifras.unwrap().promedio;
    assert_eq!(promedio(&[1., 0.]), promedio(&[1., 1., 0., 0.]));
    assert_eq!(promedio(&[1., 0.]).entregado(), 0.5);
    for v in [0.001, 0.004] {
        assert_eq!(promedio(&[v]).entregado(), 0.);
    }
    assert_ne!(promedio(&[0.001]), promedio(&[0.004]));
    let mut signos = [1e9; 21];
    signos[10] = 0.000001;
    signos[11..].fill(-1e9);
    let original = promedio(&signos);
    signos.rotate_left(10);
    assert_eq!(original, promedio(&signos));
    let mut ceros = [0.; 21];
    assert_ne!(original, promedio(&ceros));
    ceros[0] = 0.000001;
    assert_eq!(original, promedio(&ceros));
    let mut grandes = [1e9; 100];
    grandes[99] = 999_999_999.999999;
    let grande = promedio(&[1e9]);
    assert_eq!(promedio(&grandes).entregado(), grande.entregado());
    assert_ne!(promedio(&grandes), grande);
    for cantidad in [9_999, 10_000] {
        assert_eq!(promedio(&vec![1e9; cantidad]), grande);
    }
}

// @adversarial
#[test]
fn ac_03_muchas_lecturas_en_los_limites() {
    let a = fecha(1, 1);
    let b = fecha(1, 2);
    for valor in [-1e9, 1e9] {
        let mut datos = vec![medida(a, valor); 10_000];
        datos.extend(vec![medida(b, valor); 10_000]);
        let r = resumen(a, b, b, &datos, &[], 1);
        cifras(r.cifras.unwrap(), valor, valor, valor, 20_000);
        assert_eq!(r.dias.len(), 2);
        for dia in r.dias {
            cifras(dia.cifras.unwrap(), valor, valor, valor, 10_000);
        }
    }
}

#[test]
fn ac_04_el_dia_parcial_se_ve_y_no_entra_en_las_cifras() {
    let a = fecha(4, 1);
    let b = fecha(4, 2);
    let c = fecha(4, 3);
    let datos = [medida(a, 8000.), medida(b, 10000.), medida(c, 300.)];
    let r = resumen(a, c, c, &datos, &[c], 1);
    cifras(r.cifras.unwrap(), 9000., 8000., 10000., 2);
    assert_eq!((r.dias[2].dia, r.dias[2].estado), (c, EstadoDia::Parcial));
    cifras(r.dias[2].cifras.unwrap(), 300., 300., 300., 1);
}

// @adversarial
#[test]
fn ac_04_el_dia_parcial_resume_todas_sus_lecturas() {
    let a = fecha(4, 1);
    let b = fecha(4, 2);
    let datos = [
        medida(b, 300.),
        medida(a, 8000.),
        medida(b, 100.),
        medida(a, 10000.),
        medida(b, 101.),
        medida(b, 100.),
    ];
    let r = resumen(a, b, b, &datos, &[b], 1);
    assert_eq!(
        r.conteo,
        ConteoDias {
            completos: 1,
            parciales: 1,
            sin_datos: 0
        }
    );
    cifras(r.cifras.unwrap(), 9000., 8000., 10000., 2);
    cifras(r.dias[0].cifras.unwrap(), 9000., 8000., 10000., 2);
    assert_eq!(r.dias[1].estado, EstadoDia::Parcial);
    cifras(r.dias[1].cifras.unwrap(), 150.25, 100., 300., 4);
}

#[test]
fn ac_05_el_dia_malo_pero_completo_cuenta() {
    let a = fecha(4, 1);
    let b = fecha(4, 2);
    let c = fecha(4, 3);
    let datos = [medida(a, 8000.), medida(b, 10000.), medida(c, 300.)];
    cifras(
        resumen(a, c, c, &datos, &[], 1).cifras.unwrap(),
        6100.,
        300.,
        10000.,
        3,
    );
}

#[test]
fn ac_06_dias_en_orden_con_cero_y_sin_datos() {
    let [a, b, c, d, e] = [1, 2, 3, 4, 5].map(|dia| fecha(4, dia));
    let datos = [medida(d, 300.), medida(b, 10000.), medida(a, 0.)];
    let r = resumen(a, e, e, &datos, &[d, e], 2);
    assert_eq!(
        r.conteo,
        ConteoDias {
            completos: 2,
            parciales: 1,
            sin_datos: 2
        }
    );
    cifras(r.cifras.unwrap(), 5000., 0., 10000., 2);
    comprobar_dias(
        &r,
        &[
            (a, Some(0.), EstadoDia::Completo),
            (b, Some(10000.), EstadoDia::Completo),
            (c, None, EstadoDia::SinDatos),
            (d, Some(300.), EstadoDia::Parcial),
            (e, None, EstadoDia::SinDatos),
        ],
    );
}

// @adversarial
#[test]
fn ac_06_las_cifras_del_dia_no_exigen_el_minimo_del_periodo() {
    let [a, b, c, d, e] = [1, 2, 3, 4, 5].map(|dia| fecha(4, dia));
    let datos = [
        medida(a, 8000.),
        medida(b, 10000.),
        medida(c, 0.),
        medida(d, 300.),
    ];
    let r = resumen(a, e, e, &datos, &[d, e], 3);
    assert_eq!(
        r.conteo,
        ConteoDias {
            completos: 3,
            parciales: 1,
            sin_datos: 1
        }
    );
    cifras(r.cifras.unwrap(), 6000., 0., 10000., 3);
    comprobar_dias(
        &r,
        &[
            (a, Some(8000.), EstadoDia::Completo),
            (b, Some(10000.), EstadoDia::Completo),
            (c, Some(0.), EstadoDia::Completo),
            (d, Some(300.), EstadoDia::Parcial),
            (e, None, EstadoDia::SinDatos),
        ],
    );
}

fn comprobar_dias(r: &Resumen, esperado: &[(NaiveDate, Option<f64>, EstadoDia)]) {
    assert_eq!(r.dias.len(), esperado.len());
    for (dia, &(fecha, valor, estado)) in r.dias.iter().zip(esperado) {
        assert_eq!((dia.dia, dia.estado), (fecha, estado));
        match valor {
            Some(v) => cifras(
                dia.cifras.expect("el día con lecturas debe tener cifras"),
                v,
                v,
                v,
                1,
            ),
            None => assert_eq!(dia.cifras, None),
        }
    }
}

#[test]
fn ac_07_motivos_y_limite_inclusivo_del_minimo() {
    let a = fecha(3, 1);
    let b = fecha(3, 2);
    let parciales = [medida(b, 90.), medida(b, 91.), medida(b, 92.)];
    let mut pocas = parciales.to_vec();
    pocas.extend([medida(a, 10.), medida(a, 20.)]);
    let casos: &[(&[Medida], Motivo, usize)] = &[
        (&[], Motivo::SinDatos, 0),
        (&parciales, Motivo::SoloParciales, 0),
        (&pocas, Motivo::Pocas, 2),
    ];
    for &(datos, motivo, hay) in casos {
        let r = resumen(a, b, b, datos, &[b], 3);
        assert_eq!(
            r.cifras,
            Err(Faltante {
                motivo,
                hay,
                faltan: 3 - hay
            })
        );
        assert_eq!(r.dias.iter().map(|d| d.dia).collect::<Vec<_>>(), [a, b]);
        if !datos.is_empty() {
            assert_eq!(r.dias[1].estado, EstadoDia::Parcial);
            cifras(r.dias[1].cifras.unwrap(), 91., 90., 92., 3);
        }
    }
    let datos = [
        medida(a, 10.),
        medida(a, 20.),
        medida(a, 30.),
        medida(b, 999.),
    ];
    let r = resumen(a, b, b, &datos, &[b], 3);
    cifras(r.cifras.unwrap(), 20., 10., 30., 3);
    assert_eq!(r.dias.iter().map(|d| d.dia).collect::<Vec<_>>(), [a, b]);
    cifras(un_dia(&[10.]).cifras.unwrap(), 10., 10., 10., 1);
}

#[test]
fn ac_08_rechaza_valores_inexactos_con_el_motivo() {
    use ValorInvalido::*;
    for v in [
        1e9,
        -1e9,
        0.000001,
        -0.000001,
        999_999_999.999999,
        0.,
        -0.,
        123_456_789.123456,
        -123_456_789.123456,
    ] {
        assert_eq!(Valor::nuevo(v).unwrap().valor(), v);
    }
    assert_eq!(
        Valor::nuevo(-0.).unwrap().valor().to_bits(),
        0.0_f64.to_bits()
    );
    let rechazos = [
        (f64::NAN, NoEsNumero),
        (f64::INFINITY, NoEsNumero),
        (f64::NEG_INFINITY, NoEsNumero),
        (1_000_000_000.000001, FueraDeRango),
        (-1_000_000_000.000001, FueraDeRango),
        (1_000_000_000.5000001, FueraDeRango),
        (0.0000001, DemasiadosDecimales),
        (-1.2345678, DemasiadosDecimales),
        (999_999_999.9999995, DemasiadosDecimales),
        (0.1_f64 + 0.2, DemasiadosDecimales),
    ];
    for (v, esperado) in rechazos {
        let error = Valor::nuevo(v).unwrap_err();
        assert_eq!(error, esperado, "{v:?}");
        let mensaje = error.to_string();
        assert!(!mensaje.trim().is_empty());
        if v.is_finite() {
            assert!(!mensaje.contains(&v.to_string()));
            assert!(!format!("{error:?}").contains(&v.to_string()));
        }
    }
}

#[test]
fn ac_09_el_periodo_solo_muestra_dias_hasta_hoy() {
    let a = fecha(5, 1);
    let hoy = fecha(5, 10);
    let fin = fecha(5, 31);
    let datos = [
        medida(a, 10.),
        medida(hoy, 20.),
        medida(fecha(5, 11), 900.),
        medida(fecha(6, 1), 1000.),
    ];
    let r = resumen(a, fin, hoy, &datos, &[], 1);
    cifras(r.cifras.unwrap(), 15., 10., 20., 2);
    assert_eq!(
        r.conteo,
        ConteoDias {
            completos: 2,
            parciales: 0,
            sin_datos: 8
        }
    );
    assert_eq!(
        r.dias.iter().map(|d| d.dia).collect::<Vec<_>>(),
        (1..=10).map(|d| fecha(5, d)).collect::<Vec<_>>()
    );
}

// @adversarial
#[test]
fn ac_09_lecturas_y_marcas_fuera_del_tramo_no_influyen() {
    let [antes, a, b, c, despues] = [9, 10, 11, 12, 13].map(|d| fecha(5, d));
    let datos = [
        medida(antes, 1.),
        medida(a, 10.),
        medida(b, 20.),
        medida(c, 30.),
        medida(despues, 1000.),
    ];
    let marcas = [antes, c, despues];
    let r = resumen(a, c, antes, &datos, &marcas, 1);
    assert_eq!(
        r.cifras,
        Err(Faltante {
            motivo: Motivo::SinDatos,
            hay: 0,
            faltan: 1
        })
    );
    assert_eq!(
        r.conteo,
        ConteoDias {
            completos: 0,
            parciales: 0,
            sin_datos: 0
        }
    );
    assert!(r.dias.is_empty());
    let esperados = [
        (a, Some(10.), EstadoDia::Completo),
        (b, Some(20.), EstadoDia::Completo),
        (c, Some(30.), EstadoDia::Parcial),
    ];
    for (hoy, dias, promedio, cantidad) in
        [(a, 1, 10., 1), (b, 2, 15., 2), (fecha(5, 20), 3, 15., 2)]
    {
        let r = resumen(a, c, hoy, &datos, &marcas, 1);
        cifras(
            r.cifras.unwrap(),
            promedio,
            10.,
            if cantidad == 1 { 10. } else { 20. },
            cantidad,
        );
        comprobar_dias(&r, &esperados[..dias]);
        assert_eq!(
            r.conteo,
            ConteoDias {
                completos: cantidad,
                parciales: dias - cantidad,
                sin_datos: 0
            }
        );
    }
    let r = resumen(
        a,
        c,
        b,
        &[datos[0], datos[3], datos[4]],
        &[antes, a, c, despues],
        2,
    );
    assert_eq!(
        r.cifras,
        Err(Faltante {
            motivo: Motivo::SinDatos,
            hay: 0,
            faltan: 2
        })
    );
    comprobar_dias(
        &r,
        &[
            (a, None, EstadoDia::SinDatos),
            (b, None, EstadoDia::SinDatos),
        ],
    );
    assert_eq!(
        r.conteo,
        ConteoDias {
            completos: 0,
            parciales: 0,
            sin_datos: 2
        }
    );
}

// @adversarial
#[test]
fn ac_09_periodos_cortos_en_los_extremos_del_calendario() {
    let ultimo = NaiveDate::MAX.pred_opt().unwrap();
    for (a, b) in [
        (NaiveDate::MIN, NaiveDate::MIN.succ_opt().unwrap()),
        (ultimo.pred_opt().unwrap(), ultimo),
    ] {
        let r = resumen(a, b, NaiveDate::MAX, &[medida(b, 5.)], &[], usize::MAX);
        assert_eq!(
            r.cifras,
            Err(Faltante {
                motivo: Motivo::Pocas,
                hay: 1,
                faltan: usize::MAX - 1
            })
        );
        comprobar_dias(
            &r,
            &[
                (a, None, EstadoDia::SinDatos),
                (b, Some(5.), EstadoDia::Completo),
            ],
        );
        assert_eq!(
            r.conteo,
            ConteoDias {
                completos: 1,
                parciales: 0,
                sin_datos: 1
            }
        );
    }
}
