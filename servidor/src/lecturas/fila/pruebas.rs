use super::*;
use proptest::prelude::*;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use std::time::Duration;

use crate::base::base_de_datos::BaseDeDatos;

fn fila_pulso() -> Fila {
    Fila {
        dispositivo: "Reloj".into(),
        campo: nombre_campo(Campo::Pulso).into(),
        momento: DateTime::UNIX_EPOCH,
        desfase_s: 0,
        fin: None,
        fin_desfase_s: None,
        valor: Some(70.0),
        tipo: None,
        fecha_archivo: DateTime::UNIX_EPOCH,
    }
}

#[test]
fn una_fila_corrupta_da_un_motivo_fijo() {
    let casos = [
        (
            Fila {
                campo: "?".into(),
                ..fila_pulso()
            },
            "campo desconocido",
        ),
        (
            Fila {
                dispositivo: " Reloj".into(),
                ..fila_pulso()
            },
            "dispositivo inválido",
        ),
        (
            Fila {
                desfase_s: 86400,
                ..fila_pulso()
            },
            "desfase imposible",
        ),
        (
            Fila {
                valor: None,
                ..fila_pulso()
            },
            "forma inválida",
        ),
        (
            Fila {
                valor: Some(f64::NAN),
                ..fila_pulso()
            },
            "medición inválida",
        ),
        (
            Fila {
                campo: nombre_campo(Campo::ActividadPasos).into(),
                valor: Some(1.5),
                ..fila_pulso()
            },
            "pasos imposibles",
        ),
        (
            Fila {
                fin: Some(DateTime::UNIX_EPOCH),
                fin_desfase_s: Some(0),
                ..fila_pulso()
            },
            "período inválido",
        ),
        (
            Fila {
                campo: nombre_campo(Campo::Actividad).into(),
                fin: DateTime::from_timestamp_micros(1),
                fin_desfase_s: Some(0),
                valor: None,
                tipo: Some("?".into()),
                ..fila_pulso()
            },
            "tipo desconocido",
        ),
    ];
    for (fila, esperado) in casos {
        assert!(matches!(fila.registro(), Err(Corrupta(motivo)) if motivo == esperado));
    }
}

#[sqlx::test(migrations = false)]
async fn la_tabla_rechaza_filas_de_forma_invalida(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = BaseDeDatos::nueva(opciones, Duration::from_secs(10));
    let pool = base.conexiones().await.unwrap();
    let inicio = DateTime::UNIX_EPOCH;
    let fin = DateTime::from_timestamp_micros(1);
    let casos = [
        ("?", None, None, Some(1.0), None),
        ("pasos", None, None, Some(1.0), None),
        ("pasos", fin, Some(0), None, None),
        ("pasos", fin, Some(0), Some(1.0), Some("otra")),
        ("actividad", None, None, None, Some("otra")),
        ("actividad", fin, Some(0), None, None),
        ("actividad", fin, Some(0), Some(1.0), Some("otra")),
        ("actividad", fin, Some(0), None, Some("?")),
        ("pulso", fin, Some(0), Some(1.0), None),
        ("pulso", None, None, None, None),
        ("pulso", None, None, Some(1.0), Some("otra")),
        ("pasos", fin, None, Some(1.0), None),
        ("pulso", None, Some(0), Some(1.0), None),
        ("pasos", Some(inicio), Some(0), Some(1.0), None),
    ];
    for (campo, fin, desfase, valor, tipo) in casos {
        let error = sqlx::query(
            "INSERT INTO lecturas VALUES ('Reloj', $1, $2, 0, $3, $4, $5, $6, 'vía', 'a', $2)",
        )
        .bind(campo)
        .bind(inicio)
        .bind(fin)
        .bind(desfase)
        .bind(valor)
        .bind(tipo)
        .execute(pool)
        .await
        .unwrap_err();
        assert_eq!(
            error.as_database_error().unwrap().code().as_deref(),
            Some("23514")
        );
    }
}

proptest! {
    #[test]
    fn cada_campo_y_tipo_conserva_los_desfases(inicio in -86399i32..86400, fin in -86399i32..86400, pasos in any::<u32>()) {
        use Campo::*;
        use TipoActividad::*;
        let momento = DateTime::from_timestamp_micros(-1).unwrap();
        let final_utc = DateTime::from_timestamp_micros(1).unwrap();
        let final_local = final_utc.with_timezone(&FixedOffset::east_opt(fin).unwrap());
        let dispositivo = Dispositivo::nuevo("Reloj").unwrap();
        let contenidos = [
            (Pulso, Contenido::Valor(70.0)), (Oxigeno, Contenido::Valor(95.0)),
            (Pasos, Contenido::Pasos { fin: final_local, pasos }),
            (ActividadDistancia, Contenido::Valor(500.0)),
            (ActividadCalorias, Contenido::Valor(12.0)),
            (ActividadPasos, Contenido::Valor(f64::from(pasos))),
            (ActividadPulsoPromedio, Contenido::Valor(80.0)),
            (ActividadPulsoMaximo, Contenido::Valor(90.0)),
        ].into_iter().chain([Caminata, Carrera, Ciclismo, Otra].map(|tipo| {
            (Actividad, Contenido::Actividad { fin: final_local, tipo })
        }));
        for (campo, contenido) in contenidos {
            let registro = Registro {
                clave: Clave { dispositivo: dispositivo.clone(), campo, instante: momento },
                desfase: FixedOffset::east_opt(inicio).unwrap(),
                contenido,
                fecha: momento.fixed_offset(),
            };
            let fila = Fila::de_registro(&registro);
            let vuelto = fila.registro().unwrap();
            prop_assert_eq!(&vuelto.clave, &registro.clave);
            prop_assert_eq!(vuelto.desfase, registro.desfase);
            prop_assert_eq!(vuelto.fecha, registro.fecha);
            prop_assert_eq!(Fila::de_registro(&vuelto), fila);
        }
    }
}
