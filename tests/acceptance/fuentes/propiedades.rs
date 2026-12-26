//! Las propiedades del plan de EN-006, con `proptest`.

use crate::reloj::*;
use dominio::fuentes::*;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

// ── Propiedades ──

const REGRESIONES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../tests/acceptance/fuentes/reloj_inventado.regresiones"
);

fn cerca_de_los_limites() -> impl Strategy<Value = f64> {
    let limites = [
        -0.0,
        0.0,
        100.0,
        100.0_f64.next_up(),
        300.0,
        300.0_f64.next_up(),
    ];
    prop_oneof![
        prop::num::f64::ANY,
        prop::sample::select(limites.to_vec()),
        -5.0..305.0
    ]
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(REGRESIONES))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn ac_04_propiedad_solo_entran_valores_posibles(x in cerca_de_los_limites()) {
        prop_assert_eq!(Medicion::pulso(t(INICIO), x).is_ok(), x > 0.0 && x <= 300.0);
        prop_assert_eq!(Medicion::oxigeno(t(INICIO), x).is_ok(), x > 0.0 && x <= 100.0);
    }

    #[test]
    fn ac_01_propiedad_el_sueno_no_depende_del_orden_de_sus_tramos(
        (ordenados, barajados) in prop::collection::vec((0i64..30, 1i64..90), 1..12)
            .prop_map(|huecos| {
                let mut fin = 0;
                huecos.into_iter().map(|(hueco, largo)| {
                    let inicio = fin + hueco;
                    fin = inicio + largo;
                    minutos(inicio, fin)
                }).collect::<Vec<_>>()
            })
            .prop_flat_map(|v| (Just(v.clone()), Just(v).prop_shuffle()))
    ) {
        let sueno = Sueno::nuevo(barajados);
        prop_assert_eq!(sueno.as_ref().map(Sueno::tramos), Ok(&ordenados[..]));
    }

    #[test]
    fn ac_04_propiedad_cada_fila_es_lectura_o_descarte(
        tipos in prop::collection::vec(0..3usize, 1..20)
    ) {
        let filas = ["P|20260310100000+0545|1", "P|20260310100000+0545|0", "basura"];
        let filas: String = tipos.iter().map(|i| format!("{}\n", filas[*i])).collect();
        // Las filas de tipo 1 y 2 son las que el generador hizo malas.
        let esperadas: Vec<u32> =
            (1..).zip(&tipos).filter(|(_, tipo)| **tipo > 0).map(|(i, _)| i).collect();
        let (buenas, anotadas) = match leer(Reloj, &zorb(&filas)) {
            Ok(lote) => (lote.lecturas.len(), lote.descartes),
            Err(ErrorTraduccion::SinDatosValidos(descartes)) => (0, descartes),
            Err(otro) => return Err(TestCaseError::fail(format!("{otro:?}"))),
        };
        prop_assert_eq!(buenas + anotadas.len(), tipos.len());
        prop_assert_eq!(anotadas.iter().map(|d| d.posicion).collect::<Vec<_>>(), esperadas);
    }

    #[test]
    fn ac_05_propiedad_el_orden_de_los_traductores_no_cambia_el_resultado(
        (reconocen, orden) in prop::collection::vec(any::<bool>(), 0..5)
            .prop_flat_map(|v| (Just(v.clone()), Just(v).prop_shuffle()))
    ) {
        let resultado = |lista: &[bool]| {
            let lista: Vec<Box<dyn Traductor>> = lista.iter().map(|si| {
                let marca: &[u8] = if *si { b"ZORB" } else { b"OTRA" };
                Box::new(Fijo { reconoce: marca, ..fijo(vec![]) }) as Box<dyn Traductor>
            }).collect();
            traducir(&lista, &zorb("")).map(|lote| lote.lecturas.len())
        };
        let esperado = match reconocen.iter().filter(|si| **si).count() {
            0 => Err(ErrorTraduccion::NoReconocido),
            1 => Ok(0),
            _ => Err(ErrorTraduccion::Ambiguo),
        };
        prop_assert_eq!(resultado(&reconocen), esperado.clone());
        prop_assert_eq!(resultado(&orden), esperado);
    }
}
