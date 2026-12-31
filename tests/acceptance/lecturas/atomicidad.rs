use super::*;
use proptest::prop_assert_eq;
use servidor::lecturas::ErrorLecturas;
use sqlx::{Connection, PgConnection};

async fn conexion(opciones: &PgConnectOptions) -> PgConnection {
    PgConnection::connect_with(opciones)
        .await
        .expect("conexión de prueba")
}

async fn sql(conexion: &mut PgConnection, instrucciones: impl sqlx::SqlSafeStr) {
    sqlx::raw_sql(instrucciones)
        .execute(conexion)
        .await
        .expect("instrumentación de prueba");
}

fn archivos() -> (Lote, Lote) {
    let previo = lote(
        "Drive",
        "archivo-previo",
        vec![pulso_en("reloj-privado", I, 70.0)],
    );
    let cambio = lote(
        "a mano",
        "archivo-privado",
        vec![
            pulso_en("reloj-privado", I, 72.0),
            pulso_en("reloj-privado", E1, 73.0),
            pulso_en("reloj-privado", E2, 74.0),
        ],
    );
    (previo, cambio)
}

async fn comprobar_reintento(
    base: &BaseDeDatos,
    previo: &Lote,
    cambio: &Lote,
    inicial: &[Guardada],
) {
    assert_eq!(todas(base, Senal::Pulso).await, inicial);
    guardar_y_contar(base, cambio, F2, (2, 1, 0)).await;
    let finales = todas(base, Senal::Pulso).await;
    assert_eq!(finales.len(), 3);
    comprobar(
        &inicial[0],
        &previo.lecturas[0],
        "Drive",
        "archivo-previo",
        F1,
    );
    for (fila, dato) in finales.iter().zip(&cambio.lecturas) {
        comprobar(fila, dato, "a mano", "archivo-privado", F2);
    }
    // Otro reloj permite ejecutar el mismo guardado sin interrupción en la misma base.
    let reloj_control = Dispositivo::nuevo("reloj-control").expect("reloj válido");
    let mut previo_control = previo.clone();
    let mut cambio_control = cambio.clone();
    for dato in previo_control
        .lecturas
        .iter_mut()
        .chain(&mut cambio_control.lecturas)
    {
        dato.dispositivo = reloj_control.clone();
    }
    guardar_y_contar(base, &previo_control, F1, (1, 0, 0)).await;
    guardar_y_contar(base, &cambio_control, F2, (2, 1, 0)).await;
    let control: Vec<_> = todas(base, Senal::Pulso)
        .await
        .into_iter()
        .filter(|fila| fila.lectura.dispositivo == reloj_control)
        .collect();
    assert_eq!(control.len(), finales.len());
    for (fila, esperado) in control.iter().zip(finales) {
        let mut lectura = esperado.lectura;
        lectura.dispositivo = reloj_control.clone();
        assert_eq!(firma(&fila.lectura), firma(&lectura));
        assert_eq!(fila.origen, esperado.origen);
    }
}

#[sqlx::test(migrations = false)]
async fn ac_06_el_fallo_de_la_ultima_fila_revierte_el_archivo_y_permite_reintentar(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let (previo, cambio) = archivos();
    guardar_y_contar(&base, &previo, F1, (1, 0, 0)).await;
    let inicial = todas(&base, Senal::Pulso).await;
    assert_eq!(inicial.len(), 1);
    let mut control = conexion(&opciones).await;
    instalar_fallo(&mut control, 3).await;
    let error = guardar(&base, &cambio, t(F2))
        .await
        .expect_err("falla en la tercera escritura");
    assert!(matches!(error, ErrorLecturas::Base(_)), "{error:?}");
    let mensaje = error.to_string();
    assert!(!mensaje.is_empty());
    for dato in ["archivo-privado", "reloj-privado", "74"] {
        assert!(!mensaje.contains(dato), "{mensaje}");
    }
    let filas: i64 = sqlx::query_scalar("SELECT last_value FROM qa_filas")
        .fetch_one(&mut control)
        .await
        .expect("contador de escrituras");
    assert_eq!(filas, 3);
    retirar_fallo(&mut control).await;
    comprobar_reintento(&base, &previo, &cambio, &inicial).await;
}

async fn instalar_fallo(control: &mut PgConnection, ordinal: usize) {
    sql(
        control,
        sqlx::AssertSqlSafe(format!(
            "
        CREATE SEQUENCE qa_filas;
        CREATE FUNCTION qa_fallar() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            IF nextval('qa_filas') = {ordinal} THEN
                RAISE EXCEPTION 'archivo-privado reloj-privado valor 74';
            END IF;
            RETURN NEW;
        END $$;
        CREATE TRIGGER qa_fallo AFTER INSERT OR UPDATE ON lecturas
            FOR EACH ROW EXECUTE FUNCTION qa_fallar();
    "
        )),
    )
    .await;
}

async fn retirar_fallo(control: &mut PgConnection) {
    sql(
        control,
        "DROP TRIGGER qa_fallo ON lecturas; DROP FUNCTION qa_fallar(); DROP SEQUENCE qa_filas;",
    )
    .await;
}

#[sqlx::test(migrations = false)]
async fn ac_06_un_fallo_en_una_fila_generada_conserva_el_pulso_anterior(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    use propiedades::{del_reloj, probar, pulsos};

    let estrategia = (60u8..80, 81u8..100, 81u8..100, 81u8..100, 2usize..=3);
    probar(estrategia, move |caso, (previo, a, b, c, ordinal)| {
        let base = base(&opciones);
        let opciones = opciones.clone();
        async move {
            let reloj = format!("fallo-{caso}");
            let previo = lote("Drive", "diario", pulsos(&reloj, &[(0, previo)]));
            guardar_y_contar(&base, &previo, F1, (1, 0, 0)).await;
            let antes = del_reloj(&base, Senal::Pulso, &reloj).await;
            prop_assert_eq!(antes.len(), 1);
            let mut control = conexion(&opciones).await;
            instalar_fallo(&mut control, ordinal).await;
            let cambio = lote(
                "Drive",
                "semanal",
                pulsos(&reloj, &[(0, a), (1, b), (2, c)]),
            );
            let resultado = guardar(&base, &cambio, t(F2)).await;
            retirar_fallo(&mut control).await;
            proptest::prop_assert!(
                matches!(resultado, Err(ErrorLecturas::Base(_))),
                "{resultado:?}"
            );
            prop_assert_eq!(del_reloj(&base, Senal::Pulso, &reloj).await, antes);
            Ok(())
        }
    })
    .await;
}

async fn bloquear_escritura(control: &mut PgConnection, ordinal: i64) {
    sql(
        control,
        sqlx::AssertSqlSafe(format!(
            "
        SELECT pg_advisory_lock(4900306);
        CREATE SEQUENCE qa_filas;
        CREATE FUNCTION qa_pausar() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            IF nextval('qa_filas') = {ordinal} THEN
                PERFORM pg_advisory_xact_lock(4900306);
            END IF;
            RETURN NEW;
        END $$;
        CREATE TRIGGER qa_pausa AFTER INSERT OR UPDATE ON lecturas
            FOR EACH ROW EXECUTE FUNCTION qa_pausar();
    "
        )),
    )
    .await;
}

async fn esperar_escritura(control: &mut PgConnection) {
    // Se avanza al observar el bloqueo real. El plazo solo acota un fallo de la prueba.
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            let espera: bool = sqlx::query_scalar("
                SELECT EXISTS(SELECT FROM pg_locks
                    WHERE locktype = 'advisory' AND classid = 0 AND objid = 4900306
                        AND objsubid = 1 AND database = (SELECT oid FROM pg_database WHERE datname = current_database())
                        AND NOT granted)
            ").fetch_one(&mut *control).await.expect("estado del bloqueo");
            if espera {
                break;
            }
            tokio::task::yield_now().await;
        }
    }).await.expect("el guardado llegó a la escritura instrumentada");
}

#[sqlx::test(migrations = false)]
async fn ac_06_cancelar_despues_de_una_escritura_revierte_y_permite_reintentar(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let (previo, cambio) = archivos();
    guardar_y_contar(&base, &previo, F1, (1, 0, 0)).await;
    let inicial = todas(&base, Senal::Pulso).await;
    assert_eq!(inicial.len(), 1);
    let mut control = conexion(&opciones).await;
    bloquear_escritura(&mut control, 2).await;
    {
        let intento = guardar(&base, &cambio, t(F2));
        tokio::select! {
            resultado = intento => panic!("el guardado terminó antes de cancelarlo: {resultado:?}"),
            () = esperar_escritura(&mut control) => {}
        }
    }
    sql(
        &mut control,
        "SELECT pg_advisory_unlock(4900306); DROP TRIGGER qa_pausa ON lecturas;",
    )
    .await;
    comprobar_reintento(&base, &previo, &cambio, &inicial).await;
}

#[sqlx::test(migrations = false)]
async fn ac_06_sueno_y_periodos_vacios_rechazan_el_archivo_entero(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let (previo, cambio) = archivos();
    guardar_y_contar(&base, &previo, F1, (1, 0, 0)).await;
    let inicial = todas(&base, Senal::Pulso).await;
    assert_eq!(inicial.len(), 1);
    let sueno = lectura_de_reloj(
        "A",
        Dato::Sueno(
            Sueno::nuevo(vec![Tramo {
                periodo: periodo(I, E1),
                fase: Fase::Ligero,
            }])
            .expect("sueño válido"),
        ),
    );
    let vacio = pasos(
        "A",
        "2026-02-01T08:00:00.0000001Z",
        "2026-02-01T08:00:00.0000009Z",
        10,
    );
    let mut datos = cambio.lecturas.clone();
    datos.push(sueno.clone());
    datos.push(vacio.clone());
    let error = guardar(&base, &lote("Drive", "inválido", datos), t(F2))
        .await
        .expect_err("se rechaza el sueño");
    assert!(
        matches!(error, ErrorLecturas::SenalNoAdmitida(Senal::Sueno)),
        "{error:?}"
    );
    assert_eq!(todas(&base, Senal::Pulso).await, inicial);
    let datos = vec![cambio.lecturas[1].clone(), vacio, sueno];
    let error = guardar(&base, &lote("Drive", "inválido", datos), t(F2))
        .await
        .expect_err("se rechaza el período");
    assert!(
        matches!(
            error,
            ErrorLecturas::DatoInvalido(DatoInvalido::PeriodoInvertido)
        ),
        "{error:?}"
    );
    assert_eq!(todas(&base, Senal::Pulso).await, inicial);
    assert!(todas(&base, Senal::Pasos).await.is_empty());
    let error = guardadas(&base, Senal::Sueno, t(I), t(E1))
        .await
        .expect_err("sueño no admitido");
    assert!(
        matches!(error, ErrorLecturas::SenalNoAdmitida(Senal::Sueno)),
        "{error:?}"
    );
}

#[sqlx::test(migrations = false)]
async fn ac_06_una_actividad_antigua_con_periodo_vacio_tambien_rechaza_todo(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = base(&opciones);
    let buena = actividad(TipoActividad::Caminata, I, E1, Resumen::default());
    guardar_y_contar(
        &base,
        &lote("Drive", "vigente", vec![buena.clone()]),
        F2,
        (1, 0, 0),
    )
    .await;
    let invalida = actividad(
        TipoActividad::Carrera,
        "2026-02-01T08:00:00.0000001Z",
        "2026-02-01T08:00:00.0000009Z",
        Resumen {
            calorias: Some(40.0),
            ..Resumen::default()
        },
    );
    let archivo = lote("a mano", "viejo", vec![pulso_en("A", I, 70.0), invalida]);
    let error = guardar(&base, &archivo, t(F1))
        .await
        .expect_err("el período queda vacío al truncarlo");
    assert!(
        matches!(
            error,
            ErrorLecturas::DatoInvalido(DatoInvalido::PeriodoInvertido)
        ),
        "{error:?}"
    );
    let filas = todas(&base, Senal::Actividad).await;
    assert_eq!(filas.len(), 1);
    comprobar(&filas[0], &buena, "Drive", "vigente", F2);
    assert!(todas(&base, Senal::Pulso).await.is_empty());
}

#[sqlx::test(migrations = false)]
async fn ac_06_guardados_simultaneos_no_duplican_ni_pisan_el_archivo_reciente(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let primera = base(&opciones);
    let segunda = base(&opciones);
    for vuelta in 0..4 {
        let reloj = format!("simultáneo-{vuelta}");
        let momentos = [I, E1, E2];
        let viejo = lote(
            "Drive",
            "a",
            momentos.map(|i| pulso_en(&reloj, i, 70.0)).into(),
        );
        let nuevo = lote(
            "a mano",
            "b",
            momentos.map(|i| pulso_en(&reloj, i, 72.0)).into(),
        );
        let (otro, fecha, valor, via, archivo) = if vuelta % 2 == 0 {
            (&viejo, F1, 70.0, "Drive", "a")
        } else {
            (&nuevo, F2, 72.0, "a mano", "b")
        };
        let (a, b) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(
                guardar(&primera, &viejo, t(F1)),
                guardar(&segunda, otro, t(fecha))
            )
        })
        .await
        .expect("terminan ambos guardados");
        let a = a.expect("primer guardado");
        let b = b.expect("segundo guardado");
        assert_eq!(a.nuevas + b.nuevas, momentos.len());
        assert_eq!(
            a.corregidas + b.corregidas + a.repetidas + b.repetidas,
            momentos.len()
        );
        if vuelta % 2 == 0 {
            assert_eq!(a.corregidas + b.corregidas, 0);
            assert_eq!(a.repetidas + b.repetidas, momentos.len());
        }
        let filas: Vec<_> = todas(&primera, Senal::Pulso)
            .await
            .into_iter()
            .filter(|fila| fila.lectura.dispositivo.nombre() == reloj)
            .collect();
        assert_eq!(filas.len(), momentos.len());
        for (fila, instante) in filas.iter().zip(momentos) {
            comprobar(
                fila,
                &pulso_en(&reloj, instante, valor),
                via,
                archivo,
                fecha,
            );
        }
    }
}

#[sqlx::test(migrations = false)]
async fn ac_06_dos_guardados_en_curso_completan_cifras_distintas_de_la_actividad(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let primera = base(&opciones);
    let segunda = base(&opciones);
    let actividad_con = |resumen| actividad(TipoActividad::Caminata, I, E1, resumen);
    let previa = lote("Drive", "a", vec![actividad_con(Resumen::default())]);
    guardar_y_contar(&primera, &previa, F1, (1, 0, 0)).await;
    let distancia = lote(
        "Drive",
        "b",
        vec![actividad_con(Resumen {
            distancia_m: Some(1000.0),
            ..Resumen::default()
        })],
    );
    let calorias = lote(
        "a mano",
        "c",
        vec![actividad_con(Resumen {
            calorias: Some(50.0),
            ..Resumen::default()
        })],
    );
    let mut control = conexion(&opciones).await;
    bloquear_escritura(&mut control, 1).await;
    let primera_llamada = async {
        guardar_y_contar(&primera, &distancia, F2, (0, 1, 0)).await;
    };
    let segunda_llamada = async {
        esperar_escritura(&mut control).await;
        let llamada = guardar_y_contar(&segunda, &calorias, F2, (0, 1, 0));
        let mut llamada = std::pin::pin!(llamada);
        std::future::poll_fn(|cx| {
            use std::future::Future;
            assert!(
                llamada.as_mut().poll(cx).is_pending(),
                "el segundo guardado terminó con el primero bloqueado"
            );
            std::task::Poll::Ready(())
        })
        .await;
        sql(&mut control, "SELECT pg_advisory_unlock(4900306)").await;
        llamada.await;
    };
    tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(primera_llamada, segunda_llamada);
    })
    .await
    .expect("terminan ambos guardados");
    let filas = todas(&primera, Senal::Actividad).await;
    assert_eq!(filas.len(), 1);
    let esperada = actividad_con(Resumen {
        distancia_m: Some(1000.0),
        calorias: Some(50.0),
        ..Resumen::default()
    });
    assert_eq!(firma(&filas[0].lectura), firma(&esperada));
}
