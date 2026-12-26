//! Días y horas de Costa Rica. Es la única puerta para saber a qué día pertenece un instante.

mod periodo;

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, TimeZone};

pub use periodo::{Periodo, PeriodoInvalido};

/// Costa Rica no cambia la hora: siempre UTC−6.
const COSTA_RICA: FixedOffset = match FixedOffset::west_opt(6 * 3600) {
    Some(diferencia) => diferencia,
    None => panic!("diferencia horaria fuera de rango"),
};

/// Fecha y hora de Costa Rica (UTC−6, sin zona) de un instante, venga con la diferencia horaria
/// que venga.
/// Si no se puede representar, se queda en `NaiveDateTime::MIN`.
#[expect(
    clippy::disallowed_methods,
    reason = "aquí se convierte el instante a la hora de Costa Rica que usa dia"
)]
pub fn hora_local<Z: TimeZone>(instante: &DateTime<Z>) -> NaiveDateTime {
    // `checked_add_offset` conserva los segundos intercalares; restar un `TimeDelta` no.
    instante
        .naive_utc()
        .checked_add_offset(COSTA_RICA)
        .unwrap_or(NaiveDateTime::MIN)
}

/// Día de Costa Rica al que pertenece un instante: la fecha de `hora_local`.
pub fn dia<Z: TimeZone>(instante: &DateTime<Z>) -> NaiveDate {
    hora_local(instante).date()
}

/// Instante de una fecha y hora que vino sin zona: se entiende como hora de Costa Rica.
/// El resultado lleva la diferencia −06:00. `None` si ese instante no se puede representar.
pub fn desde_hora_local(local: NaiveDateTime) -> Option<DateTime<FixedOffset>> {
    let utc = local.checked_sub_offset(COSTA_RICA)?;
    Some(COSTA_RICA.from_utc_datetime(&utc))
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Utc};
    use proptest::prelude::*;

    use super::*;

    fn utc(texto: &str) -> DateTime<Utc> {
        texto.parse().unwrap()
    }

    fn local(texto: &str) -> NaiveDateTime {
        texto.parse().unwrap()
    }

    /// Primer instante cuya hora de Costa Rica se puede representar; antes se queda en el límite.
    fn primer_instante() -> DateTime<Utc> {
        DateTime::<Utc>::MIN_UTC + TimeDelta::hours(6)
    }

    /// Cualquier instante con hora local representable, en todo el rango de `chrono`.
    fn instante() -> impl Strategy<Value = DateTime<Utc>> {
        let rango = primer_instante().timestamp()..=DateTime::<Utc>::MAX_UTC.timestamp();
        (rango, 0..1_000_000_000u32).prop_map(|(s, n)| DateTime::from_timestamp(s, n).unwrap())
    }

    /// Fecha y hora sin zona a `s` segundos de 1970; `n` desde 10^9 es un segundo intercalar.
    fn sin_zona_desde(s: i64, n: u32) -> Option<NaiveDateTime> {
        let dias = i32::try_from(s.div_euclid(86_400)).ok()?;
        let fecha = NaiveDate::from_num_days_from_ce_opt(dias + 719_163)?;
        let segundo = u32::try_from(s.rem_euclid(86_400)).ok()?;
        let hora = NaiveTime::from_num_seconds_from_midnight_opt(segundo, n)?;
        Some(fecha.and_time(hora))
    }

    /// Cualquier fecha y hora sin zona, incluidos los segundos intercalares.
    fn sin_zona() -> impl Strategy<Value = NaiveDateTime> {
        let rango = NaiveDateTime::MIN.and_utc().timestamp()..=DateTime::<Utc>::MAX_UTC.timestamp();
        (rango, 0..1_000_000_000u32, any::<bool>()).prop_map(|(s, n, intercalar)| {
            let base = sin_zona_desde(s, n).unwrap();
            let salto = sin_zona_desde(s - s.rem_euclid(60) + 59, n + 1_000_000_000);
            if intercalar {
                salto.unwrap_or(base)
            } else {
                base
            }
        })
    }

    /// Oráculo independiente: número de día con enteros desde 1970.
    fn dia_oraculo(instante: &DateTime<Utc>) -> NaiveDate {
        let n = (instante.timestamp() - 21_600).div_euclid(86_400);
        NaiveDate::from_num_days_from_ce_opt(i32::try_from(n).unwrap() + 719_163).unwrap()
    }

    #[test]
    fn el_dia_cambia_a_la_medianoche_de_costa_rica() {
        for (instante, esperado) in [
            ("2026-12-22T05:59:59Z", "2026-12-21T23:59:59"),
            ("2026-12-22T06:00:00Z", "2026-12-22T00:00:00"),
            ("2026-12-22T06:00:01Z", "2026-12-22T00:00:01"),
            ("2027-01-01T05:00:00Z", "2026-12-31T23:00:00"),
            ("2028-03-01T05:00:00Z", "2028-02-29T23:00:00"),
        ] {
            assert_eq!(hora_local(&utc(instante)), local(esperado));
            assert_eq!(dia(&utc(instante)), local(esperado).date());
        }
    }

    #[test]
    fn los_extremos_se_quedan_en_el_limite_o_se_rechazan() {
        assert_eq!(hora_local(&DateTime::<Utc>::MIN_UTC), NaiveDateTime::MIN);
        assert_eq!(dia(&DateTime::<Utc>::MIN_UTC), NaiveDate::MIN);
        assert_eq!(dia(&DateTime::<Utc>::MAX_UTC), NaiveDate::MAX);
        assert_eq!(desde_hora_local(NaiveDateTime::MAX), None);
        assert!(desde_hora_local(NaiveDateTime::MIN).is_some());
    }

    #[test]
    fn un_segundo_intercalar_conserva_su_hora_local() {
        let salto = NaiveDate::from_ymd_opt(2016, 12, 31)
            .and_then(|d| d.and_hms_milli_opt(23, 59, 59, 1_500))
            .unwrap();
        assert_eq!(hora_local(&desde_hora_local(salto).unwrap()), salto);
    }

    proptest! {
        #[test]
        fn la_hora_sin_zona_va_y_vuelve(x in sin_zona()) {
            if let Some(instante) = desde_hora_local(x) {
                prop_assert_eq!(hora_local(&instante), x);
            }
        }

        #[test]
        fn la_diferencia_horaria_no_cambia_el_dia(t in instante(), segundos in -86_399..=86_399i32) {
            let otro = t.with_timezone(&FixedOffset::east_opt(segundos).unwrap());
            prop_assert_eq!(hora_local(&otro), hora_local(&t));
            prop_assert_eq!(dia(&otro), dia(&t));
        }

        #[test]
        fn el_dia_coincide_con_la_aritmetica_entera(t in instante()) {
            prop_assert_eq!(dia(&t), dia_oraculo(&t));
        }
    }
}
