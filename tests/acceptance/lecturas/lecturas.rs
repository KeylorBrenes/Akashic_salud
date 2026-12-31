//! EN-003: guardar los datos del reloj una sola vez y volver a leerlos.
#[allow(dead_code)]
#[path = "../fuentes/reloj.rs"]
mod reloj;
mod atomicidad;
mod propiedades;

use dominio::fuentes::*;
use reloj::{firma, periodo, t};
use servidor::base::base_de_datos::BaseDeDatos;
use servidor::lecturas::{Guardada, Guardado, guardadas, guardar};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use std::time::Duration;

const F1: &str = "2026-03-01T00:00:00Z";
const F2: &str = "2026-03-02T00:00:00Z";
const F3: &str = "2026-03-03T00:00:00Z";
const I: &str = "2026-02-01T08:00:00Z";
const E1: &str = "2026-02-01T08:01:00Z";
const E2: &str = "2026-02-01T08:02:00Z";
const E3: &str = "2026-02-01T08:03:00Z";
const ORDENES: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

fn lectura_de_reloj(reloj: &str, dato: Dato) -> Lectura {
    Lectura {
        dispositivo: Dispositivo::nuevo(reloj).expect("reloj válido"),
        dato,
    }
}

fn pulso_en(reloj: &str, momento: &str, valor: f64) -> Lectura {
    lectura_de_reloj(
        reloj,
        Dato::Medicion(Medicion::pulso(t(momento), valor).expect("pulso válido")),
    )
}

fn pasos(reloj: &str, inicio: &str, fin: &str, valor: u32) -> Lectura {
    lectura_de_reloj(
        reloj,
        Dato::Cantidad(Cantidad::pasos(periodo(inicio, fin), valor)),
    )
}

fn actividad(tipo: TipoActividad, inicio: &str, fin: &str, resumen: Resumen) -> Lectura {
    lectura_de_reloj(
        "A",
        Dato::Actividad(
            Actividad::nueva(tipo, periodo(inicio, fin), resumen).expect("actividad válida"),
        ),
    )
}

fn lote(via: &str, archivo: &str, lecturas: Vec<Lectura>) -> Lote {
    Lote {
        via: via.into(),
        archivo: archivo.into(),
        lecturas,
        descartes: vec![],
    }
}

fn base(opciones: &PgConnectOptions) -> BaseDeDatos {
    BaseDeDatos::nueva(opciones.clone(), Duration::from_secs(5))
}

async fn guardar_y_contar(
    base: &BaseDeDatos,
    lote: &Lote,
    fecha: &str,
    esperado: (usize, usize, usize),
) {
    let Guardado {
        nuevas,
        corregidas,
        repetidas,
    } = guardar(base, lote, t(fecha))
        .await
        .expect("archivo guardado");
    assert_eq!((nuevas, corregidas, repetidas), esperado);
    assert_eq!(nuevas + corregidas + repetidas, lote.lecturas.len());
}

async fn consultar_rango(
    base: &BaseDeDatos,
    senal: Senal,
    desde: &str,
    hasta: &str,
) -> Vec<Guardada> {
    guardadas(base, senal, t(desde), t(hasta))
        .await
        .expect("consulta válida")
}

async fn todas(base: &BaseDeDatos, senal: Senal) -> Vec<Guardada> {
    consultar_rango(base, senal, "1900-01-01T00:00:00Z", "2100-01-01T00:00:00Z").await
}

fn comprobar(fila: &Guardada, esperada: &Lectura, via: &str, archivo: &str, fecha: &str) {
    assert_eq!(firma(&fila.lectura), firma(esperada));
    assert_eq!(
        (fila.origen.via.as_str(), fila.origen.archivo.as_str()),
        (via, archivo)
    );
    assert_eq!(fila.origen.fecha, t(fecha));
    assert_eq!(fila.origen.fecha.offset().local_minus_utc(), 0);
}

#[sqlx::test(migrations = false)]
async fn ac_01_datos_del_reloj_diarios_semanales_y_mensuales_sin_duplicar(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let inicio = "2026-02-01T08:00:00-06:00";
    let datos = vec![
        pulso_en("A", inicio, 70.0),
        lectura_de_reloj(
            "A",
            Dato::Medicion(Medicion::oxigeno(t(inicio), 97.0).expect("oxígeno válido")),
        ),
        pasos("A", inicio, "2026-02-01T08:01:00-06:00", 0),
    ];
    for (via, archivo, fecha, cuenta) in [
        ("Drive", "diario", F1, (3, 0, 0)),
        ("a mano", "mensual", "2026-03-02T18:00:00-06:00", (0, 0, 3)),
        ("Drive", "semanal", F2, (0, 0, 3)),
        ("a mano", "mensual", F3, (0, 0, 3)),
    ] {
        guardar_y_contar(&base, &lote(via, archivo, datos.clone()), fecha, cuenta).await;
    }
    for (senal, esperada) in [Senal::Pulso, Senal::Oxigeno, Senal::Pasos]
        .into_iter()
        .zip(&datos)
    {
        let filas = todas(&base, senal).await;
        assert_eq!(filas.len(), 1);
        comprobar(&filas[0], esperada, "a mano", "mensual", F3);
    }
}

#[sqlx::test(migrations = false)]
async fn ac_02_la_via_el_fin_y_el_desfase_no_identifican_los_pasos(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let inicio = "2026-02-01T14:00:00Z";
    let fin = "2026-02-01T14:02:00Z";
    let vecino = "2026-02-01T14:00:00.000001Z";
    let original = pasos(
        "A",
        "2026-02-01T08:00:00.000000100-06:00",
        "2026-02-01T08:01:00-06:00",
        10,
    );
    let nuevo = pasos("A", "2026-02-01T14:00:00.000000900Z", fin, 10);
    guardar_y_contar(&base, &lote("Drive", "a", vec![original]), F1, (1, 0, 0)).await;
    guardar_y_contar(&base, &lote("a mano", "b", vec![nuevo]), F1, (0, 1, 0)).await;
    let filas = todas(&base, Senal::Pasos).await;
    assert_eq!(filas.len(), 1);
    comprobar(&filas[0], &pasos("A", inicio, fin, 10), "a mano", "b", F1);
    guardar_y_contar(
        &base,
        &lote(
            "Drive",
            "c",
            vec![pasos("a", inicio, fin, 10), pasos("B", inicio, fin, 10)],
        ),
        F1,
        (2, 0, 0),
    )
    .await;
    guardar_y_contar(
        &base,
        &lote("Drive", "d", vec![pasos("A", vecino, fin, 10)]),
        F1,
        (1, 0, 0),
    )
    .await;
    let filas = todas(&base, Senal::Pasos).await;
    assert_eq!(filas.len(), 4);
    let mut relojes = ["a", "B", "A"];
    relojes.sort_unstable();
    for (fila, reloj) in filas.iter().zip(relojes) {
        let (via, archivo) = if reloj == "A" {
            ("a mano", "b")
        } else {
            ("Drive", "c")
        };
        comprobar(fila, &pasos(reloj, inicio, fin, 10), via, archivo, F1);
    }
    comprobar(&filas[3], &pasos("A", vecino, fin, 10), "Drive", "d", F1);
}

#[sqlx::test(migrations = false)]
async fn ac_02_repetir_por_otra_via_conserva_el_origen_y_cambiar_el_desfase_corrige(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let original = pulso_en("A", "2026-02-01T08:00:00-06:00", 70.0);
    let nuevo = pulso_en("A", "2026-02-01T14:00:00Z", 70.0);
    guardar_y_contar(
        &base,
        &lote("Drive", "a", vec![original.clone()]),
        F2,
        (1, 0, 0),
    )
    .await;
    for (fecha, dato) in [
        (F2, original.clone()),
        (F1, pulso_en("A", "2026-02-01T15:00:00+01:00", 70.0)),
    ] {
        guardar_y_contar(&base, &lote("a mano", "b", vec![dato]), fecha, (0, 0, 1)).await;
        let filas = todas(&base, Senal::Pulso).await;
        assert_eq!(filas.len(), 1);
        comprobar(&filas[0], &original, "Drive", "a", F2);
    }
    guardar_y_contar(
        &base,
        &lote("a mano", "c", vec![nuevo.clone()]),
        F3,
        (0, 1, 0),
    )
    .await;
    let filas = todas(&base, Senal::Pulso).await;
    assert_eq!(filas.len(), 1);
    comprobar(&filas[0], &nuevo, "a mano", "c", F3);
}

#[sqlx::test(migrations = false)]
async fn ac_02_el_microsegundo_anterior_a_1970_y_el_inicio_de_1970_son_distintos(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let anterior = "1969-12-31T23:59:59.999999Z";
    let epoca = "1970-01-01T00:00:00Z";
    for (instante, cuenta) in [
        ("1969-12-31T23:59:59.999999500Z", (1, 0, 0)),
        (anterior, (0, 0, 1)),
        (epoca, (1, 0, 0)),
    ] {
        guardar_y_contar(
            &base,
            &lote("Drive", "a", vec![pulso_en("A", instante, 70.0)]),
            F1,
            cuenta,
        )
        .await;
    }
    let filas = todas(&base, Senal::Pulso).await;
    assert_eq!(filas.len(), 2);
    comprobar(&filas[0], &pulso_en("A", anterior, 70.0), "Drive", "a", F1);
    comprobar(&filas[1], &pulso_en("A", epoca, 70.0), "Drive", "a", F1);
}

#[sqlx::test(migrations = false)]
async fn ac_02_los_pasos_se_comparan_con_inicio_y_fin_ya_truncados(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let archivo = lote(
        "Drive",
        "a",
        vec![
            pasos(
                "A",
                "2026-02-01T08:00:00.0000001Z",
                "2026-02-01T08:01:00.0000002Z",
                10,
            ),
            pasos(
                "A",
                "2026-02-01T08:00:00.0000008Z",
                "2026-02-01T08:01:00.0000009Z",
                10,
            ),
        ],
    );
    guardar_y_contar(&base, &archivo, F1, (1, 0, 1)).await;
    guardar_y_contar(&base, &archivo, F1, (0, 0, 2)).await;
    let filas = todas(&base, Senal::Pasos).await;
    assert_eq!(filas.len(), 1);
    comprobar(&filas[0], &pasos("A", I, E1, 10), "Drive", "a", F1);
}

#[sqlx::test(migrations = false)]
async fn ac_03_gana_la_fecha_mayor_y_en_empate_el_ultimo_dato(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let casos: &[(_, _, &[_], _, _, _, _)] = &[
        (
            "posterior",
            Some((F1, 70.0)),
            &[72.0],
            F2,
            (0, 1, 0),
            72.0,
            "segundo",
        ),
        (
            "anterior",
            Some((F2, 72.0)),
            &[70.0],
            F1,
            (0, 0, 1),
            72.0,
            "primero",
        ),
        (
            "empate",
            Some((F2, 70.0)),
            &[72.0],
            F2,
            (0, 1, 0),
            72.0,
            "segundo",
        ),
        ("alta", None, &[70.0, 72.0], F2, (1, 0, 1), 72.0, "segundo"),
        (
            "revierte",
            Some((F1, 70.0)),
            &[72.0, 70.0],
            F2,
            (0, 0, 2),
            70.0,
            "segundo",
        ),
    ];
    let mut filas_esperadas = Vec::new();
    for &(reloj, previo, valores, fecha, cuenta, valor, archivo) in casos {
        if let Some((fecha, valor)) = previo {
            guardar_y_contar(
                &base,
                &lote("Drive", "primero", vec![pulso_en(reloj, I, valor)]),
                fecha,
                (1, 0, 0),
            )
            .await;
        }
        let datos = valores
            .iter()
            .map(|&valor| pulso_en(reloj, I, valor))
            .collect();
        guardar_y_contar(&base, &lote("Drive", "segundo", datos), fecha, cuenta).await;
        filas_esperadas.push((reloj, valor, archivo));
    }
    filas_esperadas.sort_unstable_by_key(|&(reloj, _, _)| reloj);
    let filas = todas(&base, Senal::Pulso).await;
    assert_eq!(filas.len(), filas_esperadas.len());
    for (fila, (reloj, valor, archivo)) in filas.iter().zip(filas_esperadas) {
        comprobar(fila, &pulso_en(reloj, I, valor), "Drive", archivo, F2);
    }
}

#[sqlx::test(migrations = false)]
async fn ac_03_un_repetido_reciente_protege_frente_a_una_correccion_intermedia(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let archivos = [
        ("diario", F1, 70.0),
        ("mensual", F3, 70.0),
        ("semanal", F2, 72.0),
    ];
    for (caso, orden) in ORDENES.into_iter().enumerate() {
        let reloj = format!("orden-{caso}");
        let mut valor_anterior = None;
        for (paso, indice) in orden.into_iter().enumerate() {
            let (archivo, fecha, valor) = archivos[indice];
            let &(origen, fecha_ganadora, valor_ganador) = orden[..=paso]
                .iter()
                .map(|&i| &archivos[i])
                .max_by_key(|(_, fecha, _)| t(fecha))
                .expect("al menos un archivo");
            let cuenta = match valor_anterior {
                None => (1, 0, 0),
                Some(anterior) if anterior != valor_ganador => (0, 1, 0),
                Some(_) => (0, 0, 1),
            };
            guardar_y_contar(
                &base,
                &lote("Drive", archivo, vec![pulso_en(&reloj, I, valor)]),
                fecha,
                cuenta,
            )
            .await;
            let filas: Vec<_> = todas(&base, Senal::Pulso)
                .await
                .into_iter()
                .filter(|fila| fila.lectura.dispositivo.nombre() == reloj)
                .collect();
            assert_eq!(filas.len(), 1, "orden {orden:?}, paso {paso}");
            comprobar(
                &filas[0],
                &pulso_en(&reloj, I, valor_ganador),
                "Drive",
                origen,
                fecha_ganadora,
            );
            valor_anterior = Some(valor_ganador);
        }
    }
}

#[sqlx::test(migrations = false)]
async fn ac_04_cada_cifra_de_la_actividad_sigue_su_fecha_en_los_seis_ordenes(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let partes = [
        (
            "a",
            F1,
            TipoActividad::Caminata,
            E1,
            Resumen {
                distancia_m: Some(1000.0),
                pasos: Some(0),
                ..Resumen::default()
            },
        ),
        (
            "b",
            F3,
            TipoActividad::Carrera,
            E3,
            Resumen {
                calorias: Some(50.0),
                ..Resumen::default()
            },
        ),
        (
            "c",
            F2,
            TipoActividad::Ciclismo,
            E2,
            Resumen {
                distancia_m: Some(1200.0),
                calorias: Some(40.0),
                pulso_promedio: Some(120.0),
                ..Resumen::default()
            },
        ),
    ];
    for (caso, orden) in ORDENES.into_iter().enumerate() {
        let reloj = format!("orden-{caso}");
        for indice in orden {
            let (archivo, fecha, tipo, fin, resumen) = partes[indice];
            let mut dato = actividad(tipo, I, fin, resumen);
            dato.dispositivo = Dispositivo::nuevo(&reloj).expect("reloj válido");
            assert!(
                guardar(&base, &lote("Drive", archivo, vec![dato]), t(fecha))
                    .await
                    .is_ok()
            );
        }
    }
    let filas = todas(&base, Senal::Actividad).await;
    assert_eq!(filas.len(), ORDENES.len());
    for (caso, fila) in filas.iter().enumerate() {
        let mut esperada = actividad(
            TipoActividad::Carrera,
            I,
            E3,
            Resumen {
                distancia_m: Some(1200.0),
                calorias: Some(50.0),
                pasos: Some(0),
                pulso_promedio: Some(120.0),
                pulso_maximo: None,
            },
        );
        esperada.dispositivo = Dispositivo::nuevo(&format!("orden-{caso}")).expect("reloj válido");
        comprobar(fila, &esperada, "Drive", "b", F3);
    }
}

#[sqlx::test(migrations = false)]
async fn ac_04_una_actividad_antigua_completa_cifras_y_la_reciente_cambia_el_tipo(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let distancia = Resumen {
        distancia_m: Some(1000.0),
        ..Resumen::default()
    };
    let antigua = Resumen {
        distancia_m: Some(900.0),
        calorias: Some(40.0),
        ..Resumen::default()
    };
    let combinada = Resumen {
        calorias: Some(40.0),
        ..distancia
    };
    let medio = lote(
        "Drive",
        "medio",
        vec![actividad(TipoActividad::Caminata, I, E1, distancia)],
    );
    let viejo = lote(
        "a mano",
        "viejo",
        vec![actividad(TipoActividad::Carrera, I, E2, antigua)],
    );
    guardar_y_contar(&base, &medio, F2, (1, 0, 0)).await;
    guardar_y_contar(&base, &viejo, F1, (0, 1, 0)).await;
    guardar_y_contar(&base, &viejo, F1, (0, 0, 1)).await;
    let filas = todas(&base, Senal::Actividad).await;
    assert_eq!(filas.len(), 1);
    comprobar(
        &filas[0],
        &actividad(TipoActividad::Caminata, I, E1, combinada),
        "Drive",
        "medio",
        F2,
    );
    let reciente = lote(
        "a mano",
        "reciente",
        vec![actividad(TipoActividad::Carrera, I, E1, Resumen::default())],
    );
    guardar_y_contar(&base, &reciente, F3, (0, 1, 0)).await;
    let filas = todas(&base, Senal::Actividad).await;
    assert_eq!(filas.len(), 1);
    comprobar(
        &filas[0],
        &actividad(TipoActividad::Carrera, I, E1, combinada),
        "a mano",
        "reciente",
        F3,
    );
}

#[sqlx::test(migrations = false)]
async fn ac_05_el_mes_exclusivo_entra_completo_y_las_omisiones_no_borran(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let previo = [
        pulso_en("A", I, 70.0),
        pulso_en("A", E1, 71.0),
        pulso_en("A", E2, 72.0),
    ];
    let inicio_mes = "2026-01-01T00:00:00Z";
    let fin_mes = "2026-02-01T00:00:00Z";
    let mes = [
        pulso_en("A", inicio_mes, 73.0),
        pulso_en("A", "2026-01-15T14:00:00Z", 74.0),
        pulso_en("A", "2026-01-31T23:59:59.999999Z", 75.0),
    ];
    guardar_y_contar(
        &base,
        &lote("Drive", "diario", previo.to_vec()),
        F1,
        (3, 0, 0),
    )
    .await;
    let datos = mes.iter().chain(&previo[1..2]).cloned().collect();
    guardar_y_contar(&base, &lote("a mano", "mensual", datos), F2, (3, 0, 1)).await;
    guardar_y_contar(&base, &lote("Drive", "vacío", vec![]), F3, (0, 0, 0)).await;
    let filas = todas(&base, Senal::Pulso).await;
    assert_eq!(filas.len(), 6);
    for (fila, dato) in filas[..3].iter().zip(&mes) {
        comprobar(fila, dato, "a mano", "mensual", F2);
    }
    comprobar(&filas[3], &previo[0], "Drive", "diario", F1);
    comprobar(&filas[4], &previo[1], "a mano", "mensual", F2);
    comprobar(&filas[5], &previo[2], "Drive", "diario", F1);
    assert_eq!(
        consultar_rango(&base, Senal::Pulso, inicio_mes, fin_mes).await,
        filas[..3]
    );
    assert_eq!(
        consultar_rango(&base, Senal::Pulso, I, E2).await,
        filas[3..5]
    );
    assert!(consultar_rango(&base, Senal::Pulso, I, I).await.is_empty());
    assert!(consultar_rango(&base, Senal::Pulso, E2, I).await.is_empty());
}

#[sqlx::test(migrations = false)]
async fn ac_05_los_limites_y_el_orden_se_deciden_por_instante(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let a = pulso_en("A", "2026-01-31T20:00:00-06:00", 70.0);
    let b = pulso_en("A", "2026-02-01T01:00:00+01:00", 71.0);
    let c = pulso_en("A", "2026-01-31T23:00:00Z", 72.0);
    guardar_y_contar(
        &base,
        &lote("Drive", "a", vec![a.clone(), b.clone(), c.clone()]),
        F1,
        (3, 0, 0),
    )
    .await;
    let filas = consultar_rango(
        &base,
        Senal::Pulso,
        "2026-02-01T00:00:00Z",
        "2026-02-01T02:00:00Z",
    )
    .await;
    assert_eq!(filas.len(), 1);
    comprobar(&filas[0], &b, "Drive", "a", F1);
    let filas = consultar_rango(
        &base,
        Senal::Pulso,
        "2026-01-31T17:00:00-06:00",
        "2026-01-31T21:00:00-06:00",
    )
    .await;
    assert_eq!(filas.len(), 3);
    for (fila, dato) in filas.iter().zip([c, b, a]) {
        comprobar(fila, &dato, "Drive", "a", F1);
    }
}
