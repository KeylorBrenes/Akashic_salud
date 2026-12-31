use super::*;
use proptest::prelude::*;
use proptest::test_runner::{Config, TestCaseResult, TestRunner};
use std::collections::BTreeSet;
use std::future::Future;
use tokio::runtime::Handle;

const INSTANTES: [&str; 3] = [I, E1, E2];

pub(super) async fn probar<S, F, Fut>(estrategia: S, comprobar: F)
where
    S: Strategy + Send + 'static,
    F: Fn(usize, S::Value) -> Fut + Send + 'static,
    Fut: Future<Output = TestCaseResult>,
{
    let runtime = Handle::current();
    tokio::task::spawn_blocking(move || {
        let mut ejecutor = TestRunner::new(Config {
            cases: 16,
            failure_persistence: None,
            ..Config::default()
        });
        let caso = std::cell::Cell::new(0);
        ejecutor
            .run(&estrategia, |entrada| {
                // También aísla cada intento de reducción de un contraejemplo.
                let numero = caso.get();
                caso.set(numero + 1);
                runtime.block_on(comprobar(numero, entrada))
            })
            .expect("propiedad de los datos del reloj");
    })
    .await
    .expect("ejecución de la propiedad");
}

pub(super) fn filas_pulso() -> impl Strategy<Value = Vec<(usize, u8)>> {
    prop::collection::vec((0usize..INSTANTES.len(), 60u8..85), 1..7)
}

pub(super) fn pulsos(reloj: &str, filas: &[(usize, u8)]) -> Vec<Lectura> {
    filas
        .iter()
        .map(|&(i, valor)| pulso_en(reloj, INSTANTES[i], f64::from(valor)))
        .collect()
}

pub(super) async fn del_reloj(base: &BaseDeDatos, senal: Senal, reloj: &str) -> Vec<Guardada> {
    todas(base, senal)
        .await
        .into_iter()
        .filter(|fila| fila.lectura.dispositivo.nombre() == reloj)
        .collect()
}

fn fecha_archivo(indice: usize) -> String {
    format!("2026-03-{:02}T00:00:00Z", indice + 1)
}

fn orden_de_llegada<T>(archivos: &[(u32, T)]) -> Vec<usize> {
    let mut orden: Vec<_> = (0..archivos.len()).collect();
    orden.sort_unstable_by_key(|&i| (archivos[i].0, i));
    orden
}

fn comparar_fila(fila: &Guardada, esperada: &Lectura, fecha: usize) -> TestCaseResult {
    prop_assert_eq!(firma(&fila.lectura), firma(esperada));
    prop_assert_eq!(&fila.origen.via, "Drive");
    prop_assert_eq!(&fila.origen.archivo, &format!("archivo-{fecha}"));
    prop_assert_eq!(fila.origen.fecha, t(&fecha_archivo(fecha)));
    prop_assert_eq!(fila.origen.fecha.offset().local_minus_utc(), 0);
    Ok(())
}

#[sqlx::test(migrations = false)]
async fn ac_01_repetir_cualquier_archivo_de_pulso_conserva_datos_y_conteo(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    probar(filas_pulso(), move |caso, filas| {
        let base = base(&opciones);
        async move {
            let reloj = format!("reenvío-{caso}");
            let archivo = lote("Drive", "diario", pulsos(&reloj, &filas));
            let claves: BTreeSet<_> = filas.iter().map(|&(i, _)| i).collect();
            let nuevas = claves.len();
            let primera = guardar(&base, &archivo, t(F1))
                .await
                .expect("primer guardado");
            prop_assert_eq!(
                (primera.nuevas, primera.corregidas, primera.repetidas),
                (nuevas, 0, filas.len() - nuevas)
            );
            let antes = del_reloj(&base, Senal::Pulso, &reloj).await;
            prop_assert_eq!(antes.len(), nuevas);
            let segunda = guardar(&base, &archivo, t(F1))
                .await
                .expect("segundo guardado");
            prop_assert_eq!(
                (segunda.nuevas, segunda.corregidas, segunda.repetidas),
                (0, 0, filas.len())
            );
            prop_assert_eq!(del_reloj(&base, Senal::Pulso, &reloj).await, antes);
            Ok(())
        }
    })
    .await;
}

#[sqlx::test(migrations = false)]
async fn ac_03_el_pulso_de_cada_instante_sigue_la_fecha_en_archivos_permutados(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    probar(
        prop::collection::vec((any::<u32>(), filas_pulso()), 2..6),
        move |caso, archivos| {
            let base = base(&opciones);
            async move {
                let reloj = format!("pulso-{caso}");
                let orden = orden_de_llegada(&archivos);
                for (paso, &i) in orden.iter().enumerate() {
                    let nombre = format!("archivo-{i}");
                    let datos = pulsos(&reloj, &archivos[i].1);
                    guardar(&base, &lote("Drive", &nombre, datos), t(&fecha_archivo(i)))
                        .await
                        .expect("archivo de pulso guardado");
                    let esperadas: Vec<_> = INSTANTES
                        .iter()
                        .enumerate()
                        .filter_map(|(instante, &inicio)| {
                            orden[..=paso]
                                .iter()
                                .filter_map(|&fecha| {
                                    archivos[fecha]
                                        .1
                                        .iter()
                                        .rev()
                                        .find(|&&(clave, _)| clave == instante)
                                        .map(|&(_, valor)| (fecha, valor))
                                })
                                .max_by_key(|&(fecha, _)| fecha)
                                .map(|(fecha, valor)| (inicio, fecha, valor))
                        })
                        .collect();
                    let filas = del_reloj(&base, Senal::Pulso, &reloj).await;
                    prop_assert_eq!(filas.len(), esperadas.len());
                    for (fila, (inicio, fecha, valor)) in filas.iter().zip(esperadas) {
                        comparar_fila(fila, &pulso_en(&reloj, inicio, f64::from(valor)), fecha)?;
                    }
                }
                Ok(())
            }
        },
    )
    .await;
}

#[sqlx::test(migrations = false)]
async fn ac_04_cada_cifra_de_actividad_sigue_su_archivo_en_secuencias_generadas(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let cifra = || prop::option::of(0u16..120);
    let resumen = (cifra(), cifra(), cifra(), cifra(), cifra()).prop_map(
        |(distancia, calorias, pasos, promedio, maximo)| Resumen {
            distancia_m: distancia.map(f64::from),
            calorias: calorias.map(f64::from),
            pasos: pasos.map(u32::from),
            pulso_promedio: promedio.map(|v| f64::from(v) + 1.0),
            pulso_maximo: maximo.map(|v| f64::from(v) + 130.0),
        },
    );
    probar(
        prop::collection::vec(
            (
                any::<u32>(),
                prop::collection::btree_map(0usize..INSTANTES.len(), resumen, 1..=INSTANTES.len()),
            ),
            2..6,
        ),
        move |caso, archivos| {
            let base = base(&opciones);
            async move {
                let reloj = format!("actividad-{caso}");
                let crear = |i: usize, instante: usize, resumen| {
                    let fin = [
                        E3,
                        "2026-02-01T08:04:00Z",
                        "2026-02-01T08:05:00Z",
                        "2026-02-01T08:06:00Z",
                        "2026-02-01T08:07:00Z",
                    ][i];
                    let tipo = [
                        TipoActividad::Caminata,
                        TipoActividad::Carrera,
                        TipoActividad::Ciclismo,
                    ][i % 3];
                    let mut dato = actividad(tipo, INSTANTES[instante], fin, resumen);
                    dato.dispositivo = Dispositivo::nuevo(&reloj).expect("reloj válido");
                    dato
                };
                let orden = orden_de_llegada(&archivos);
                for (paso, &i) in orden.iter().enumerate() {
                    let datos = archivos[i]
                        .1
                        .iter()
                        .map(|(&instante, &resumen)| crear(i, instante, resumen))
                        .collect();
                    let archivo = lote("Drive", &format!("archivo-{i}"), datos);
                    guardar(&base, &archivo, t(&fecha_archivo(i)))
                        .await
                        .expect("actividad guardada");
                    let mut fechas = orden[..=paso].to_vec();
                    fechas.sort_unstable_by(|a, b| b.cmp(a));
                    let esperadas: Vec<_> = (0..INSTANTES.len())
                        .filter_map(|instante| {
                            let resumenes = || {
                                fechas.iter().filter_map(|&fecha| {
                                    archivos[fecha].1.get(&instante).map(|r| (fecha, r))
                                })
                            };
                            let (mayor, _) = resumenes().next()?;
                            let combinado = Resumen {
                                distancia_m: resumenes().find_map(|(_, r)| r.distancia_m),
                                calorias: resumenes().find_map(|(_, r)| r.calorias),
                                pasos: resumenes().find_map(|(_, r)| r.pasos),
                                pulso_promedio: resumenes().find_map(|(_, r)| r.pulso_promedio),
                                pulso_maximo: resumenes().find_map(|(_, r)| r.pulso_maximo),
                            };
                            Some((mayor, crear(mayor, instante, combinado)))
                        })
                        .collect();
                    let filas = del_reloj(&base, Senal::Actividad, &reloj).await;
                    prop_assert_eq!(filas.len(), esperadas.len());
                    for (fila, (mayor, esperada)) in filas.iter().zip(esperadas) {
                        comparar_fila(fila, &esperada, mayor)?;
                    }
                }
                Ok(())
            }
        },
    )
    .await;
}

#[sqlx::test(migrations = false)]
async fn ac_05_ninguna_clave_de_pulso_se_pierde_entre_archivos_generados(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    probar(
        prop::collection::vec(filas_pulso(), 2..6),
        move |caso, archivos| {
            let base = base(&opciones);
            async move {
                let reloj = format!("omisiones-{caso}");
                let mut claves = BTreeSet::new();
                for (i, filas) in archivos.iter().enumerate() {
                    let archivo = lote("Drive", &format!("archivo-{i}"), pulsos(&reloj, filas));
                    guardar(&base, &archivo, t(&fecha_archivo(i)))
                        .await
                        .expect("archivo guardado");
                    claves.extend(filas.iter().map(|&(instante, _)| t(INSTANTES[instante])));
                    let guardadas = del_reloj(&base, Senal::Pulso, &reloj).await;
                    let momentos: BTreeSet<_> = guardadas
                        .iter()
                        .map(|fila| {
                            let Dato::Medicion(medicion) = &fila.lectura.dato else {
                                panic!("se esperaba una medición de pulso");
                            };
                            medicion.momento()
                        })
                        .collect();
                    prop_assert_eq!(guardadas.len(), claves.len());
                    prop_assert_eq!(&momentos, &claves);
                }
                Ok(())
            }
        },
    )
    .await;
}
