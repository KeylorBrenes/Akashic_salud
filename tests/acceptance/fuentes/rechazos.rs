//! AC-04 y AC-05: filas malas, valores imposibles y archivos rechazados.

use crate::reloj::*;
use dominio::fuentes::*;
use std::sync::atomic::Ordering;

// ── AC-04 ──

#[test]
fn ac_04_entran_las_filas_buenas_y_cada_mala_queda_anotada_sin_su_valor() {
    let filas = "P|20260310100000+0545|1\nCENTINELA-77\nP|20260310100100+0545|5.5\n\
                 O|20260310100200+0545|0.98\nC|20260310101000+0545|20260310100500+0545|9\n\
                 C|20260310101000+0545|20260310101500+0545|0\n";
    let lote = leer(Reloj, &zorb(filas)).expect("se lee");
    let senales: Vec<_> = lote.lecturas.iter().map(|l| l.dato.senal()).collect();
    assert_eq!(senales, [Senal::Pulso, Senal::Oxigeno, Senal::Pasos]);
    let malas = [
        (2, MotivoDescarte::Ilegible("fila")),
        (3, MotivoDescarte::Invalido(DatoInvalido::ValorImposible)),
        (5, MotivoDescarte::Invalido(DatoInvalido::PeriodoInvertido)),
    ];
    assert_eq!(
        lote.descartes,
        malas.map(|(posicion, motivo)| Descarte { posicion, motivo })
    );
    for d in &lote.descartes {
        let visto = format!("{d:?} {}", d.motivo);
        assert!(
            !["CENTINELA-77", "330", "5.5"]
                .iter()
                .any(|v| visto.contains(v)),
            "{visto}"
        );
    }
}

#[test]
fn ac_04_una_noche_con_tramos_cruzados_se_descarta_sin_bloquear_lo_demas() {
    let filas = "P|20260310100000+0545|1\nS|20260311010000+0000|20260311020000+0000|hondo\n\
                 S|20260311013000+0000|20260311030000+0000|suave\n";
    let lote = leer(Reloj, &zorb(filas)).expect("se lee");
    assert_eq!(lote.lecturas.len(), 1);
    assert_eq!(lote.lecturas[0].dato.senal(), Senal::Pulso);
    let motivo = MotivoDescarte::Invalido(DatoInvalido::TramosCruzados);
    assert_eq!(
        lote.descartes,
        [Descarte {
            posicion: 2,
            motivo
        }]
    );
}

#[test]
fn ac_04_se_respeta_el_orden_del_traductor_sin_quitar_repetidas() {
    let entrada = [70.0, 60.0, 60.0].map(|v| lectura(pulso(v)));
    let motivo = MotivoDescarte::Ilegible("fila");
    let descartes = [5, 2].map(|posicion| Descarte { posicion, motivo });
    let salida = Traduccion {
        lecturas: entrada.to_vec(),
        descartes: descartes.to_vec(),
    };
    let fuente = Fijo {
        salida: Ok(salida),
        ..fijo(vec![])
    };
    let lote = leer(fuente, &zorb("")).expect("se lee");
    assert_eq!(
        (&lote.lecturas[..], &lote.descartes[..]),
        (&entrada[..], &descartes[..])
    );
}

#[test]
fn ac_04_limites_de_pulso_y_oxigeno() {
    let comunes = [-1.0, -0.0, 0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let pulsos = [300.0_f64.next_up(), 301.0];
    let oxigenos = [100.0_f64.next_up(), 101.0];
    for v in comunes.into_iter().chain(pulsos) {
        assert_eq!(
            Medicion::pulso(t(INICIO), v),
            Err(DatoInvalido::ValorImposible),
            "{v}"
        );
    }
    for v in comunes.into_iter().chain(oxigenos) {
        assert_eq!(
            Medicion::oxigeno(t(INICIO), v),
            Err(DatoInvalido::ValorImposible),
            "{v}"
        );
    }
    for v in [f64::MIN_POSITIVE, 1.0, 299.0, 300.0] {
        let m = Medicion::pulso(t(INICIO), v).expect("posible");
        assert_eq!((m.senal(), m.valor()), (Senal::Pulso, v));
    }
    for v in [f64::MIN_POSITIVE, 99.0, 100.0] {
        let m = Medicion::oxigeno(t(INICIO), v).expect("posible");
        assert_eq!((m.senal(), m.valor()), (Senal::Oxigeno, v));
    }
}

#[test]
fn ac_04_un_periodo_debe_terminar_despues_de_empezar() {
    for (inicio, fin, vale) in [
        ("10:00:00+00:00", "10:00:00+00:00", false),
        ("10:00:00+00:00", "09:59:59.999999999+00:00", false),
        ("10:00:00+00:00", "10:00:00.000000001+00:00", true),
        ("10:00:00+00:00", "11:00:00+01:00", false),
        ("10:00:00+02:00", "09:00:00+00:00", true),
    ] {
        let (inicio, fin) = (format!("2026-03-10T{inicio}"), format!("2026-03-10T{fin}"));
        let visto = Periodo::nuevo(t(&inicio), t(&fin)).map(lapso);
        let esperado = vale.then(|| format!("{inicio}/{fin}"));
        assert_eq!(visto, esperado.ok_or(DatoInvalido::PeriodoInvertido));
    }
}

#[test]
fn ac_04_un_sueno_no_admite_dos_fases_a_la_vez() {
    assert_eq!(Sueno::nuevo(vec![]), Err(DatoInvalido::SinTramos));
    let cruzados: [&[(i64, i64)]; 4] = [
        &[(0, 30), (29, 60)],
        &[(0, 60), (10, 20)],
        &[(0, 30), (0, 30)],
        &[(0, 60), (70, 80), (30, 40)],
    ];
    for caso in cruzados {
        let tramos = caso.iter().map(|&(a, b)| minutos(a, b)).collect();
        assert_eq!(
            Sueno::nuevo(tramos),
            Err(DatoInvalido::TramosCruzados),
            "{caso:?}"
        );
    }
    for (primero, segundo) in [((0, 30), (30, 60)), ((0, 30), (45, 60))] {
        let orden = [minutos(primero.0, primero.1), minutos(segundo.0, segundo.1)];
        let sueno = Sueno::nuevo(vec![orden[1], orden[0]]).expect("sin cruces");
        assert_eq!(sueno.tramos(), orden);
        assert_eq!(sueno.periodo().inicio(), orden[0].periodo.inicio());
        assert_eq!(sueno.periodo().fin(), orden[1].periodo.fin());
    }
}

#[test]
fn ac_04_los_tramos_se_comparan_por_instante_y_no_por_hora_local() {
    let tramo = |i, f| Tramo {
        periodo: periodo(i, f),
        fase: Fase::Rem,
    };
    let b = tramo("2026-03-10T02:10:00+01:00", "2026-03-10T02:30:00+01:00");
    let a = tramo("2026-03-10T02:00:00+02:00", "2026-03-10T02:50:00+02:00");
    let sueno = Sueno::nuevo(vec![b, a]).expect("no se cruzan");
    assert_eq!(sueno.tramos(), [a, b]);
    let todo = "2026-03-10T02:00:00+02:00/2026-03-10T02:30:00+01:00";
    assert_eq!(lapso(sueno.periodo()), todo);
}

#[test]
fn ac_04_limites_del_resumen_de_una_actividad() {
    type Poner = fn(&mut Resumen, f64);
    let magnitudes: [Poner; 2] = [|r, v| r.distancia_m = Some(v), |r, v| r.calorias = Some(v)];
    let pulsos: [Poner; 2] = [
        |r, v| r.pulso_promedio = Some(v),
        |r, v| r.pulso_maximo = Some(v),
    ];
    let raros = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.001];
    let casos = [
        (magnitudes, vec![0.0, -0.0], vec![]),
        (
            pulsos,
            vec![0.001, 300.0],
            vec![0.0, -0.0, 300.0_f64.next_up()],
        ),
    ];
    for (campos, buenos, malos) in casos {
        for poner in campos {
            let todos = buenos.iter().map(|v| (*v, true));
            for (v, vale) in todos.chain(malos.iter().chain(&raros).map(|v| (*v, false))) {
                let mut r = Resumen::default();
                poner(&mut r, v);
                let visto = Actividad::nueva(TipoActividad::Otra, periodo(INICIO, FIN), r);
                match visto {
                    Ok(a) => assert!(vale && a.resumen() == r, "aceptó {r:?}"),
                    Err(e) => assert!(!vale && e == DatoInvalido::ValorImposible, "{r:?}: {e:?}"),
                }
            }
        }
    }
}

// ── AC-05 ──

#[test]
fn ac_05_un_archivo_que_nadie_reconoce_se_rechaza_y_los_demas_se_leen() {
    let reloj = fijo(vec![lectura(pulso(60.0))]);
    let llamadas = reloj.llamadas.clone();
    let lista: [Box<dyn Traductor>; 1] = [Box::new(reloj)];
    let raro = archivo("via-x", "raro.bin", "????\n");
    assert!(traducir(&lista, &zorb("")).is_ok());
    assert_eq!(traducir(&lista, &raro), Err(ErrorTraduccion::NoReconocido));
    assert!(traducir(&lista, &zorb("")).is_ok());
    assert_eq!(llamadas.load(Ordering::SeqCst), 2);
    assert_eq!(traducir(&[], &zorb("")), Err(ErrorTraduccion::NoReconocido));
}

#[test]
fn ac_05_si_reconocen_varios_es_ambiguo_y_no_se_llama_a_ninguno() {
    for (cuantos, al_reves) in [(2, false), (2, true), (3, false), (4, false)] {
        let mut fuentes: Vec<Fijo> = (0..cuantos).map(|_| fijo(vec![])).collect();
        fuentes[1].salida = Err(Ilegible("truncado"));
        if cuantos == 4 {
            fuentes.insert(
                0,
                Fijo {
                    reconoce: b"OTRA",
                    ..fijo(vec![])
                },
            );
        }
        if al_reves {
            fuentes.reverse();
        }
        let cuentas: Vec<_> = fuentes.iter().map(|f| f.llamadas.clone()).collect();
        let lista: Vec<Box<dyn Traductor>> = fuentes
            .into_iter()
            .map(|f| Box::new(f) as Box<dyn Traductor>)
            .collect();
        assert_eq!(traducir(&lista, &zorb("")), Err(ErrorTraduccion::Ambiguo));
        assert!(cuentas.iter().all(|c| c.load(Ordering::SeqCst) == 0));
    }
}

#[test]
fn ac_05_un_archivo_danado_es_ilegible_y_el_siguiente_se_lee() {
    let roto = zorb("P|20260310100000+0545|1");
    let esperado = ErrorTraduccion::Ilegible(Ilegible("truncado"));
    assert_eq!(leer(Reloj, &roto), Err(esperado));
    assert_eq!(leer(Reloj, &zorb(CINCO)).map(|l| l.lecturas.len()), Ok(5));
}

#[test]
fn ac_05_solo_filas_malas_se_rechaza_y_una_buena_basta() {
    let malas = "P|20260310100000+0545|0\nbasura\n";
    let anotadas = vec![
        Descarte {
            posicion: 1,
            motivo: MotivoDescarte::Invalido(DatoInvalido::ValorImposible),
        },
        Descarte {
            posicion: 2,
            motivo: MotivoDescarte::Ilegible("fila"),
        },
    ];
    let rechazo = ErrorTraduccion::SinDatosValidos(anotadas.clone());
    assert_eq!(leer(Reloj, &zorb(malas)), Err(rechazo));
    let filas = format!("{malas}C|20260310101000+0545|20260310101500+0545|0\n");
    let lote = leer(Reloj, &zorb(&filas)).expect("una buena basta");
    assert_eq!(lote.descartes, anotadas);
    let [
        Lectura {
            dato: Dato::Cantidad(pasos),
            ..
        },
    ] = &lote.lecturas[..]
    else {
        panic!("solo los pasos: {:?}", lote.lecturas);
    };
    assert_eq!(pasos.valor(), 0);
}

#[test]
fn ac_05_un_archivo_sin_filas_es_valido_y_no_trae_datos() {
    let lote = leer(Reloj, &zorb("")).expect("es válido");
    assert_eq!((lote.lecturas.len(), lote.descartes.len()), (0, 0));
    assert_eq!(
        (lote.via.as_str(), lote.archivo.as_str()),
        ("via-x", "sint-a.zrb")
    );
}

#[test]
fn ac_05_cada_motivo_es_distinto_y_no_repite_valores_nombre_ni_contenido() {
    let cuerpo = format!(
        "ZORB/1|Z\nCUERPO-SECRETO\nP|20260310100000+0545|98765\n{:4268}\n",
        ""
    );
    let a = archivo("via-x", "NOMBRE-SECRETO", &cuerpo);
    assert_eq!(a.contenido.len(), 4321);
    let ambiguos: [Box<dyn Traductor>; 2] = [Box::new(Reloj), Box::new(Reloj)];
    let dañado = Fijo {
        salida: Err(Ilegible("truncado")),
        ..fijo(vec![])
    };
    let callado = Fijo {
        senales: vec![],
        ..fijo(vec![lectura(pulso(60.0))])
    };
    let errores = [
        traducir(&[], &a),
        traducir(&ambiguos, &a),
        leer(dañado, &a),
        leer(Reloj, &a),
        leer(callado, &a),
    ];
    let mensajes = errores.map(|e| e.expect_err("se rechaza").to_string());
    for (i, mensaje) in mensajes.iter().enumerate() {
        assert!(
            !mensaje.is_empty() && !mensajes[..i].contains(mensaje),
            "{mensajes:?}"
        );
        for secreto in ["NOMBRE-SECRETO", "CUERPO-SECRETO", "98765", "5925900"] {
            assert!(!mensaje.contains(secreto), "{mensaje}");
        }
    }
}

#[test]
fn ac_05_el_debug_del_archivo_solo_muestra_la_via_y_el_tamano() {
    let a = archivo("via-x", "NOMBRE-SECRETO", "CUERPO-SECRETO-1.");
    let mut b = archivo(
        "via-x",
        "otro nombre bastante más largo",
        "XXXXXXXXXXXXXXXXX",
    );
    b.fecha = t("1999-01-01T00:00:00-07:00");
    let visto = format!("{a:?}");
    assert!(visto.contains("via-x") && visto.contains("17"), "{visto}");
    assert_eq!(visto, format!("{b:?}"));
}
