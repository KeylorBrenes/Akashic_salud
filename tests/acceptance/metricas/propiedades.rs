use super::*;

const LIMITE: i64 = 1_000_000_000_000_000;
const MILLON: f64 = 1_000_000.;

fn comprobar_redondeo(c: Cifras, valores: &[i64]) -> Result<(), TestCaseError> {
    let entregado = c.promedio.entregado();
    let centavos = (entregado * 100.).round() as i128;
    prop_assert_eq!(entregado, centavos as f64 / 100.);
    let unidad = valores.len() as i128 * 10_000;
    let suma: i128 = valores.iter().map(|&v| i128::from(v)).sum();
    let representado = centavos * unidad;
    let distancia = 2 * (representado - suma).abs();
    prop_assert!(
        distancia <= unidad,
        "suma={suma}, unidad={unidad}, centavos={centavos}"
    );
    if distancia == unidad {
        prop_assert!(representado.abs() > suma.abs());
        prop_assert_eq!(representado.signum(), suma.signum());
    }
    prop_assert_eq!(c.cantidad, valores.len());
    let minimo = valores
        .iter()
        .min()
        .expect("se requiere al menos una lectura");
    let maximo = valores
        .iter()
        .max()
        .expect("se requiere al menos una lectura");
    prop_assert_eq!(c.minimo.valor(), *minimo as f64 / MILLON);
    prop_assert_eq!(c.maximo.valor(), *maximo as f64 / MILLON);
    Ok(())
}

fn generar_dias(exigir_cifras: bool) -> impl Strategy<Value = (Vec<Vec<i64>>, Vec<bool>, usize)> {
    let lecturas = prop::collection::vec(-LIMITE..=LIMITE, 0..5);
    let primer_dia = usize::from(exigir_cifras);
    (
        prop::collection::vec(-LIMITE..=LIMITE, primer_dia..5),
        prop::collection::vec(lecturas, 4),
        prop::collection::vec(any::<bool>(), 4),
        1_usize..=4,
    )
        .prop_map(|(primero, mut dias, mut marcas, umbral)| {
            dias.insert(0, primero);
            marcas.insert(0, false);
            (dias, marcas, umbral)
        })
}

fn contrastar_dias(
    entrada: Vec<Vec<i64>>,
    marcas: Vec<bool>,
    minimo: usize,
) -> Result<(), TestCaseError> {
    let fechas: Vec<_> = (1..=5).map(|d| fecha(4, d)).collect();
    let parciales: Vec<_> = fechas
        .iter()
        .zip(&marcas)
        .filter_map(|(&d, &marca)| marca.then_some(d))
        .collect();
    let datos: Vec<_> = fechas
        .iter()
        .zip(&entrada)
        .flat_map(|(&d, valores)| valores.iter().map(move |&v| medida(d, v as f64 / MILLON)))
        .collect();
    let r = resumen(fechas[0], fechas[4], fechas[4], &datos, &parciales, minimo);
    let mut completas = Vec::new();
    let mut conteo = ConteoDias {
        completos: 0,
        parciales: 0,
        sin_datos: 0,
    };
    prop_assert_eq!(r.dias.len(), fechas.len());
    for (i, dia) in r.dias.iter().enumerate() {
        prop_assert_eq!(dia.dia, fechas[i]);
        let valores = &entrada[i];
        let estado = if valores.is_empty() {
            conteo.sin_datos += 1;
            EstadoDia::SinDatos
        } else if marcas[i] {
            conteo.parciales += 1;
            EstadoDia::Parcial
        } else {
            conteo.completos += 1;
            completas.extend(valores.iter().copied());
            EstadoDia::Completo
        };
        prop_assert_eq!(dia.estado, estado);
        match dia.cifras {
            Some(c) => {
                prop_assert!(!valores.is_empty());
                comprobar_redondeo(c, valores)?;
            }
            None => prop_assert!(valores.is_empty()),
        }
    }
    prop_assert_eq!(r.conteo, conteo);
    prop_assert_eq!(
        r.conteo.completos + r.conteo.parciales + r.conteo.sin_datos,
        r.dias.len()
    );
    if completas.len() >= minimo {
        let c = r
            .cifras
            .map_err(|e| TestCaseError::fail(format!("Faltante inesperado: {e:?}")))?;
        comprobar_redondeo(c, &completas)?;
        let modificadas: Vec<_> = datos
            .iter()
            .map(|m| {
                if parciales.contains(&m.dia) {
                    medida(m.dia, -m.valor.valor())
                } else {
                    *m
                }
            })
            .collect();
        let otro = resumen(
            fechas[0],
            fechas[4],
            fechas[4],
            &modificadas,
            &parciales,
            minimo,
        );
        prop_assert_eq!(otro.cifras, r.cifras);
    } else {
        let motivo = if datos.is_empty() {
            Motivo::SinDatos
        } else if completas.is_empty() {
            Motivo::SoloParciales
        } else {
            Motivo::Pocas
        };
        prop_assert_eq!(
            r.cifras,
            Err(Faltante {
                motivo,
                hay: completas.len(),
                faltan: minimo - completas.len()
            })
        );
    }
    Ok(())
}

proptest! {
    #[test]
    fn ac_01_extremos_y_promedio_de_lecturas_generadas(valores in prop::collection::vec(-LIMITE..=LIMITE, 1..40)) {
        let flotantes: Vec<_> = valores.iter().map(|&m| m as f64 / MILLON).collect();
        comprobar_redondeo(un_dia(&flotantes).cifras.unwrap(), &valores)?;
    }

    #[test]
    fn ac_02_mitades_y_vecinos_generados(centavos in -99_999_999_999_i64..99_999_999_999, ajuste in -1_i64..=1) {
        let m = centavos * 10_000 + 5_000;
        let valores = [m, m, m + ajuste];
        let flotantes = valores.map(|v| v as f64 / MILLON);
        comprobar_redondeo(un_dia(&flotantes).cifras.unwrap(), &valores)?;
    }

    #[test]
    fn ac_03_permutar_lecturas_preserva_el_resumen(entrada in prop::collection::vec((1_u32..=5, -LIMITE..=LIMITE, any::<u32>()), 1..40)) {
        let mut datos: Vec<_> = entrada.iter().map(|&(d, m, clave)| (clave, medida(fecha(4, d), m as f64 / MILLON))).collect();
        let original: Vec<_> = datos.iter().map(|&(_, medida)| medida).collect();
        datos.sort_by_key(|&(clave, _)| clave);
        let permutadas: Vec<_> = datos.into_iter().map(|(_, medida)| medida).collect();
        let (a, b) = (fecha(4, 1), fecha(4, 5));
        prop_assert_eq!(resumen(a, b, b, &original, &[], 1), resumen(a, b, b, &permutadas, &[], 1));
    }

    #[test]
    fn ac_04_cambiar_parciales_preserva_las_cifras((dias, marcas, _) in generar_dias(true)) {
        contrastar_dias(dias, marcas, 1)?;
    }

    #[test]
    fn ac_05_toda_lectura_completa_cuenta((dias, _, _) in generar_dias(true)) {
        contrastar_dias(dias, vec![false; 5], 1)?;
    }

    #[test]
    fn ac_06_los_estados_particionan_el_periodo((dias, marcas, minimo) in generar_dias(false)) {
        contrastar_dias(dias, marcas, minimo)?;
    }

    #[test]
    fn ac_07_el_umbral_depende_de_lecturas_completas((dias, marcas, minimo) in generar_dias(false)) {
        contrastar_dias(dias, marcas, minimo)?;
    }

    #[test]
    fn ac_08_las_millonesimas_generadas_se_recuperan_exactas(m in -LIMITE..=LIMITE) {
        let v = m as f64 / MILLON;
        prop_assert_eq!(Valor::nuevo(v).unwrap().valor(), v);
    }

    #[test]
    fn ac_08_un_flotante_solo_se_acepta_si_es_exacto(bits in any::<u64>(), decimal in -LIMITE..=LIMITE, usar_vecino in any::<bool>()) {
        let v = if usar_vecino { f64::from_bits((decimal as f64 / MILLON).to_bits() ^ 1) }
            else { f64::from_bits(bits) };
        let esperado = if !v.is_finite() { Err(ValorInvalido::NoEsNumero) }
            else if v.abs() > 1e9 { Err(ValorInvalido::FueraDeRango) }
            else {
                let m = (v * MILLON).round() as i64;
                if [m - 1, m, m + 1].iter().any(|&c| c as f64 / MILLON == v) {
                    Ok(v)
                } else {
                    Err(ValorInvalido::DemasiadosDecimales)
                }
            };
        prop_assert_eq!(Valor::nuevo(v).map(|valor| valor.valor()), esperado);
    }

    #[test]
    fn ac_09_agregar_lecturas_fuera_de_la_lista_preserva_el_resumen(
        entrada in prop::collection::vec((1_u32..=8, -LIMITE..=LIMITE), 1..40),
        hoy in 2_u32..=8
    ) {
        let a = fecha(4, 3);
        let b = fecha(4, 7);
        let hoy = fecha(4, hoy);
        let datos: Vec<_> = entrada.iter().map(|&(d,m)| medida(fecha(4,d), m as f64 / MILLON)).collect();
        let dentro: Vec<_> = datos.iter().copied().filter(|m| (a..=b.min(hoy)).contains(&m.dia)).collect();
        let fuera: Vec<_> = datos.iter().filter(|m| !(a..=b.min(hoy)).contains(&m.dia)).map(|m| m.dia).collect();
        prop_assert_eq!(resumen(a, b, hoy, &dentro, &[], 1), resumen(a, b, hoy, &datos, &fuera, 1));
    }
}
