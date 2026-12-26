//! EN-006: el reloj inventado de `reloj.rs`, conectado solo con lo público de `dominio::fuentes`.

mod propiedades;
mod rechazos;
mod reloj;

use dominio::fuentes::*;
use reloj::*;
use std::sync::atomic::Ordering;

// ── AC-01 ──

#[test]
fn ac_01_las_cinco_senales_en_unidades_de_salud_con_su_origen() {
    let lote = leer(Reloj, &zorb(CINCO)).expect("el archivo se lee");
    let sin_mas = "calorias: None, pasos: None, pulso_promedio: None, pulso_maximo: None";
    assert_eq!(
        firmas(&lote.lecturas),
        [
            "Zorb 1 | Pulso 2026-03-10T23:50:00+05:45 72".to_string(),
            "Zorb 1 | Oxigeno 2026-03-10T23:51:00+05:45 97".into(),
            "Zorb 1 | Pasos 2026-03-10T23:52:00+05:45/2026-03-10T23:57:00+05:45 40".into(),
            format!(
                "Zorb 1 | Caminata 2026-03-11T06:00:00+05:45/2026-03-11T06:30:00+05:45 \
                 Resumen {{ distancia_m: Some(1500.0), {sin_mas} }}"
            ),
            "Zorb 1 | Sueno 2026-03-11T00:00:00+05:45/2026-03-11T00:30:00+05:45 \
             [\"2026-03-11T00:00:00+05:45/2026-03-11T00:30:00+05:45 Profundo\"]"
                .into(),
        ]
    );
    let Dato::Medicion(primero) = &lote.lecturas[0].dato else {
        panic!("la primera lectura es el pulso");
    };
    assert_eq!(primero.momento(), t("2026-03-10T18:05:00Z"));
    assert_eq!(primero.momento().offset().local_minus_utc(), 20700);
    assert_eq!(
        (lote.via.as_str(), lote.archivo.as_str()),
        ("via-x", "sint-a.zrb")
    );
    assert_eq!(lote.descartes, []);
}

#[test]
fn ac_01_cada_dato_conserva_la_diferencia_horaria_de_su_lugar() {
    let filas = "P|20260310233000-0300|1\nP|20260311001000+0900|1\n\
                 A|otro|20260310233000-0300|20260311120000+0900|-|-|-|-|-\n";
    let lote = leer(Reloj, &zorb(filas)).expect("el archivo se lee");
    let vistas = firmas(&lote.lecturas);
    assert!(
        vistas[0].contains("Pulso 2026-03-10T23:30:00-03:00"),
        "{vistas:?}"
    );
    assert!(
        vistas[1].contains("Pulso 2026-03-11T00:10:00+09:00"),
        "{vistas:?}"
    );
    assert!(vistas[2].contains("2026-03-10T23:30:00-03:00/2026-03-11T12:00:00+09:00"));
}

#[test]
fn ac_01_instantes_y_valores_exactos_sin_redondear() {
    let (a, b) = (
        "2026-03-10T23:59:59.987654321+05:45",
        "2026-03-11T23:59:59.987654321+05:45",
    );
    let p = periodo(a, b);
    let tramos = vec![Tramo {
        periodo: p,
        fase: Fase::Rem,
    }];
    let entrada = vec![
        lectura(Dato::Medicion(
            Medicion::pulso(t(a), 72.4567).expect("posible"),
        )),
        lectura(Dato::Medicion(
            Medicion::oxigeno(t(a), 96.875).expect("posible"),
        )),
        lectura(Dato::Cantidad(Cantidad::pasos(p, u32::MAX))),
        lectura(Dato::Sueno(Sueno::nuevo(tramos).expect("válido"))),
    ];
    let lote = leer(fijo(entrada), &zorb("")).expect("se lee");
    assert_eq!(
        firmas(&lote.lecturas),
        [
            format!("Zorb 1 | Pulso {a} 72.4567"),
            format!("Zorb 1 | Oxigeno {a} 96.875"),
            format!("Zorb 1 | Pasos {a}/{b} 4294967295"),
            format!("Zorb 1 | Sueno {a}/{b} [\"{a}/{b} Rem\"]"),
        ]
    );
}

#[test]
fn ac_01_el_resumen_de_cada_tipo_de_actividad_queda_igual() {
    use TipoActividad::*;
    let resumen = Resumen {
        distancia_m: Some(10234.5),
        calorias: Some(812.25),
        pasos: Some(13001),
        pulso_promedio: Some(141.5),
        pulso_maximo: Some(187.0),
    };
    for tipo in [Caminata, Carrera, Ciclismo, Otra] {
        let a = Actividad::nueva(tipo, periodo(INICIO, FIN), resumen).expect("válida");
        let lote = leer(fijo(vec![lectura(Dato::Actividad(a))]), &zorb("")).expect("se lee");
        let Dato::Actividad(sale) = &lote.lecturas[0].dato else {
            panic!("es una actividad");
        };
        assert_eq!((sale.tipo(), sale.resumen()), (tipo, resumen));
    }
}

#[test]
fn ac_01_el_dispositivo_no_puede_estar_vacio_y_cada_lectura_guarda_el_suyo() {
    for vacio in ["", "   ", "\t\n"] {
        assert_eq!(
            Dispositivo::nuevo(vacio),
            Err(DatoInvalido::DispositivoVacio)
        );
    }
    let nombres = ["Zorb A", "Zorb B", "Zorb A"];
    let entrada = nombres.map(|n| {
        let dispositivo = Dispositivo::nuevo(&format!("  {n}  ")).expect("no vacío");
        Lectura {
            dispositivo,
            dato: pulso(60.0),
        }
    });
    let lote = leer(fijo(entrada.into()), &zorb("")).expect("se lee");
    let salen: Vec<_> = lote
        .lecturas
        .iter()
        .map(|l| l.dispositivo.nombre())
        .collect();
    assert_eq!(salen, nombres);
    let doble = Dispositivo::nuevo("  Zorb  Uno  ").expect("no vacío");
    assert_eq!(doble.nombre(), "Zorb  Uno");
}

#[test]
fn ac_01_la_via_y_el_nombre_del_archivo_llegan_tal_cual() {
    let a = archivo(
        " Vía-X ",
        "carpeta/sub/ Ñandú copia (2).ZRB ",
        "ZORB/1|Z\nP|x|1\n",
    );
    let lote = leer(fijo(vec![lectura(pulso(60.0))]), &a).expect("se lee");
    assert_eq!((lote.via, lote.archivo), (a.via, a.nombre));
}

#[test]
fn ac_01_los_tramos_se_ordenan_sin_mezclar_sus_fases() {
    use Fase::*;
    let horas = ["00:00", "00:10", "00:30", "01:00", "01:40", "02:30"]
        .map(|h| format!("2026-03-11T{h}:00+05:45"));
    let fases = [Despierto, Ligero, Profundo, Rem, SinClasificar];
    let tramo = |i: usize| Tramo {
        periodo: periodo(&horas[i], &horas[i + 1]),
        fase: fases[i],
    };
    let sueno = Sueno::nuevo([3, 1, 4, 0, 2].map(tramo).into()).expect("sin cruces");
    assert_eq!(
        firma_de_tramos(sueno.tramos()),
        firma_de_tramos(&[0, 1, 2, 3, 4].map(tramo))
    );
    assert_eq!(lapso(sueno.periodo()), format!("{}/{}", horas[0], horas[5]));
}

#[test]
fn ac_01_se_usa_el_unico_traductor_que_reconoce_este_donde_este() {
    for lugar in 0..3 {
        let otros = [fijo(vec![]), fijo(vec![])].map(|f| Fijo {
            reconoce: b"OTRA",
            ..f
        });
        let cuentas: Vec<_> = otros.iter().map(|f| f.llamadas.clone()).collect();
        let mut lista: Vec<Box<dyn Traductor>> = Vec::new();
        lista.extend(otros.into_iter().map(|f| Box::new(f) as Box<dyn Traductor>));
        lista.insert(lugar, Box::new(Reloj));
        let lote = traducir(&lista, &zorb(CINCO)).expect("lo lee el reloj");
        assert_eq!(lote.lecturas.len(), 5);
        assert!(cuentas.iter().all(|c| c.load(Ordering::SeqCst) == 0));
    }
}

// ── AC-02 ──

#[test]
fn ac_02_por_dos_vias_los_datos_son_identicos_y_solo_cambia_la_via() {
    let filas = "ZORB/1|Zorb 1\nP|20260310235000+0545|1.2\nbasura\n\
                 O|20260310235100+0545|0.97\nC|20260310235200+0545|20260310235700+0545|40\n";
    let [x, y] = ["via-x", "via-y"].map(|via| {
        let novedades = esperar(Via(via, filas.into()).novedades(None)).expect("hay novedades");
        leer(Reloj, &novedades.archivos[0]).expect("se lee")
    });
    assert_eq!(firmas(&x.lecturas), firmas(&y.lecturas));
    assert_eq!((x.lecturas.len(), &x.descartes), (3, &y.descartes));
    assert_eq!(x.descartes[0].posicion, 2);
    assert_eq!(x.archivo, y.archivo);
    assert_eq!((x.via.as_str(), y.via.as_str()), ("via-x", "via-y"));
}

// ── AC-03 ──

#[test]
fn ac_03_lo_que_falta_queda_ausente_y_el_cero_queda_como_cero() {
    let filas = "A|andar|20260310100000+0545|20260310103000+0545|-|-|-|-|-\n\
                 A|andar|20260310110000+0545|20260310113000+0545|0|0|0|-|-\n";
    let lote = leer(Reloj, &zorb(filas)).expect("se lee");
    let resumenes: Vec<_> = lote
        .lecturas
        .iter()
        .map(|l| match &l.dato {
            Dato::Actividad(a) => a.resumen(),
            otro => panic!("no debía salir {otro:?}"),
        })
        .collect();
    let ceros = Resumen {
        distancia_m: Some(0.0),
        calorias: Some(0.0),
        pasos: Some(0),
        ..Resumen::default()
    };
    assert_eq!(resumenes, [Resumen::default(), ceros]);
}

#[test]
fn ac_03_el_sueno_sin_fase_queda_sin_clasificar_y_se_sabe_que_mide_la_fuente() {
    let tramos = [("01:00", "02:00"), ("02:30", "03:00")].map(|(i, f)| {
        let p = periodo(
            &format!("2026-03-11T{i}:00Z"),
            &format!("2026-03-11T{f}:00Z"),
        );
        Tramo {
            periodo: p,
            fase: Fase::SinClasificar,
        }
    });
    let filas = "S|20260311010000+0000|20260311020000+0000|-\n\
                 S|20260311023000+0000|20260311030000+0000|-\n";
    let lote = leer(Reloj, &zorb(filas)).expect("se lee");
    let [
        Lectura {
            dato: Dato::Sueno(sueno),
            ..
        },
    ] = &lote.lecturas[..]
    else {
        panic!("solo el sueño: {:?}", lote.lecturas);
    };
    assert_eq!(sueno.tramos(), tramos);
    let parcial = Fijo {
        senales: vec![Senal::Sueno, Senal::Pulso],
        ..fijo(vec![])
    };
    assert_eq!(parcial.senales(), [Senal::Sueno, Senal::Pulso]);
}

#[test]
fn ac_03_cualquier_senal_no_declarada_rechaza_el_archivo() {
    for (senal, dato) in TODAS.into_iter().zip(una_de_cada()) {
        assert_eq!(dato.senal(), senal);
        let senales = TODAS.into_iter().filter(|s| *s != senal).collect();
        let fuente = Fijo {
            senales,
            ..fijo(vec![lectura(dato)])
        };
        assert_eq!(
            leer(fuente, &zorb("")),
            Err(ErrorTraduccion::SenalNoDeclarada(senal))
        );
    }
}

#[test]
fn ac_03_se_informa_la_primera_senal_no_declarada_en_aparecer() {
    let [p, oxigeno, pasos, _, actividad]: [Dato; 5] = una_de_cada().try_into().expect("son cinco");
    let mut fuente = fijo([p.clone(), actividad, oxigeno, pasos].map(lectura).into());
    fuente.senales = vec![Senal::Pulso];
    let descarte = Descarte {
        posicion: 2,
        motivo: MotivoDescarte::Ilegible("fila"),
    };
    fuente
        .salida
        .iter_mut()
        .for_each(|s| s.descartes.push(descarte));
    let esperado = ErrorTraduccion::SenalNoDeclarada(Senal::Actividad);
    assert_eq!(leer(fuente, &zorb("")), Err(esperado));
    let solo_pulso = Fijo {
        senales: vec![Senal::Pulso],
        ..fijo(vec![lectura(p)])
    };
    assert!(leer(solo_pulso, &zorb("")).is_ok());
}

#[test]
fn ac_03_el_resumen_de_una_actividad_no_cuenta_como_otra_senal() {
    let resumen = Resumen {
        pasos: Some(100),
        pulso_promedio: Some(120.0),
        pulso_maximo: Some(150.0),
        ..Resumen::default()
    };
    let a = Actividad::nueva(TipoActividad::Carrera, periodo(INICIO, FIN), resumen);
    let dato = Dato::Actividad(a.expect("válida"));
    let fuente = Fijo {
        senales: vec![Senal::Actividad],
        ..fijo(vec![lectura(dato.clone())])
    };
    let lote = leer(fuente, &zorb("")).expect("se lee");
    assert_eq!(lote.lecturas, [lectura(dato)]);
}
