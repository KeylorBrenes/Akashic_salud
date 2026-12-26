//! Períodos de días completos de Costa Rica.

use std::ops::Range;

use chrono::{DateTime, Days, NaiveDate, NaiveTime, TimeZone, Utc};

use super::{desde_hora_local, dia};

/// Días completos de Costa Rica, con el primero y el último incluidos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Periodo {
    desde: NaiveDate,
    hasta: NaiveDate,
    inicio: DateTime<Utc>,
    fin: DateTime<Utc>,
}

/// Por qué no se puede armar un período.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PeriodoInvalido {
    /// `hasta` es anterior a `desde`.
    #[error("la fecha final es anterior a la inicial")]
    Invertido,
    /// Se pidieron 0 días.
    #[error("la cantidad de días debe ser al menos 1")]
    SinDias,
    /// Alguno de los días o de los instantes del período no se puede representar.
    #[error("el período está fuera de las fechas que se pueden representar")]
    FueraDeRango,
}

impl Periodo {
    /// Del día `desde` al día `hasta`, ambos incluidos.
    pub fn entre(desde: NaiveDate, hasta: NaiveDate) -> Result<Self, PeriodoInvalido> {
        if hasta < desde {
            return Err(PeriodoInvalido::Invertido);
        }
        let inicio = medianoche(desde)?;
        let fin = medianoche(hasta.succ_opt().ok_or(PeriodoInvalido::FueraDeRango)?)?;
        Ok(Self {
            desde,
            hasta,
            inicio,
            fin,
        })
    }

    /// Los últimos `dias` días que terminan en el día de `ahora`, incluido.
    pub fn ultimos_dias<Z: TimeZone>(
        dias: u32,
        ahora: &DateTime<Z>,
    ) -> Result<Self, PeriodoInvalido> {
        let antes = dias.checked_sub(1).ok_or(PeriodoInvalido::SinDias)?;
        let hasta = dia(ahora);
        let desde = hasta
            .checked_sub_days(Days::new(antes.into()))
            .ok_or(PeriodoInvalido::FueraDeRango)?;
        Self::entre(desde, hasta)
    }

    /// Primer día del período.
    pub fn desde(&self) -> NaiveDate {
        self.desde
    }

    /// Último día del período, incluido.
    pub fn hasta(&self) -> NaiveDate {
        self.hasta
    }

    /// `start` es la medianoche con que empieza `desde`; `end`, la que sigue a `hasta` y ya no
    /// entra.
    pub fn instantes(&self) -> Range<DateTime<Utc>> {
        self.inicio..self.fin
    }
}

/// Instante en que empieza un día de Costa Rica.
fn medianoche(fecha: NaiveDate) -> Result<DateTime<Utc>, PeriodoInvalido> {
    desde_hora_local(fecha.and_time(NaiveTime::MIN))
        .map(|instante| instante.to_utc())
        .ok_or(PeriodoInvalido::FueraDeRango)
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Days, NaiveDate, NaiveTime, TimeDelta, Utc};
    use proptest::prelude::*;

    use super::*;
    use crate::fechas::dia;

    fn fecha(texto: &str) -> NaiveDate {
        texto.parse().unwrap()
    }

    fn utc(texto: &str) -> DateTime<Utc> {
        texto.parse().unwrap()
    }

    /// Primer instante cuya hora de Costa Rica se puede representar.
    fn primer_instante() -> DateTime<Utc> {
        DateTime::<Utc>::MIN_UTC + TimeDelta::hours(6)
    }

    /// Cualquier fecha del rango de `chrono`.
    fn cualquier_fecha() -> impl Strategy<Value = NaiveDate> {
        let dias = |d: NaiveDate| d.signed_duration_since(NaiveDate::default()).num_days();
        (dias(NaiveDate::MIN)..=dias(NaiveDate::MAX))
            .prop_map(|n| NaiveDate::default() + TimeDelta::days(n))
    }

    fn instante() -> impl Strategy<Value = DateTime<Utc>> {
        let rango = primer_instante().timestamp()..=DateTime::<Utc>::MAX_UTC.timestamp();
        (rango, 0..1_000_000_000u32).prop_map(|(s, n)| DateTime::from_timestamp(s, n).unwrap())
    }

    #[test]
    fn un_periodo_va_de_medianoche_a_medianoche_de_costa_rica() {
        let noviembre = Periodo::entre(fecha("2026-11-01"), fecha("2026-11-30")).unwrap();
        assert_eq!(noviembre.desde(), fecha("2026-11-01"));
        assert_eq!(noviembre.hasta(), fecha("2026-11-30"));
        assert_eq!(
            noviembre.instantes(),
            utc("2026-11-01T06:00:00Z")..utc("2026-12-01T06:00:00Z")
        );
    }

    #[test]
    fn los_ultimos_dias_incluyen_hoy_en_costa_rica() {
        let ahora = utc("2026-12-27T02:00:00Z");
        let siete = Periodo::ultimos_dias(7, &ahora).unwrap();
        assert_eq!(
            (siete.desde(), siete.hasta()),
            (fecha("2026-12-20"), fecha("2026-12-26"))
        );
        let hoy = Periodo::ultimos_dias(1, &ahora).unwrap();
        assert_eq!(hoy, Periodo::entre(siete.hasta(), siete.hasta()).unwrap());
    }

    #[test]
    fn un_periodo_imposible_dice_por_que() {
        use PeriodoInvalido::{FueraDeRango, Invertido, SinDias};
        let ahora = utc("2026-12-27T02:00:00Z");
        let invertido = Periodo::entre(fecha("2026-11-30"), fecha("2026-11-29"));
        assert_eq!(invertido, Err(Invertido));
        assert_eq!(
            Periodo::entre(NaiveDate::MAX, NaiveDate::MIN),
            Err(Invertido)
        );
        assert_eq!(Periodo::ultimos_dias(0, &ahora), Err(SinDias));
        assert_eq!(Periodo::ultimos_dias(u32::MAX, &ahora), Err(FueraDeRango));
        assert_eq!(
            Periodo::entre(NaiveDate::MAX, NaiveDate::MAX),
            Err(FueraDeRango)
        );
        assert!(Periodo::entre(NaiveDate::MIN, NaiveDate::MIN).is_ok());
        assert_eq!(
            Periodo::ultimos_dias(1, &DateTime::<Utc>::MAX_UTC),
            Err(FueraDeRango)
        );
        assert!(Periodo::ultimos_dias(1, &DateTime::<Utc>::MIN_UTC).is_ok());
        assert_eq!(
            [Invertido, SinDias, FueraDeRango].map(|e| e.to_string()),
            [
                "la fecha final es anterior a la inicial",
                "la cantidad de días debe ser al menos 1",
                "el período está fuera de las fechas que se pueden representar",
            ]
        );
    }

    proptest! {
        /// Instantes alrededor de los bordes del período, en cualquier parte del rango.
        #[test]
        fn un_instante_entra_si_y_solo_si_su_dia_entra(
            desde in cualquier_fecha(),
            largo in 0..1_000u64,
            al_final in any::<bool>(),
            segundos in -2 * 86_400..2 * 86_400i64,
        ) {
            let hasta = desde.checked_add_days(Days::new(largo));
            let Some(Ok(periodo)) = hasta.map(|h| Periodo::entre(desde, h)) else {
                return Ok(());
            };
            let borde = if al_final { periodo.hasta() } else { desde };
            let medianoche = borde.and_time(NaiveTime::MIN).and_utc();
            let Some(t) = medianoche.checked_add_signed(TimeDelta::seconds(segundos)) else {
                return Ok(());
            };
            prop_assume!(t >= primer_instante());
            let entra = desde <= dia(&t) && dia(&t) <= periodo.hasta();
            prop_assert_eq!(periodo.instantes().contains(&t), entra);
        }

        #[test]
        fn los_ultimos_dias_terminan_hoy_y_son_n(n in 1..=200_000_000u32, ahora in instante()) {
            if let Ok(periodo) = Periodo::ultimos_dias(n, &ahora) {
                prop_assert_eq!(periodo.hasta(), dia(&ahora));
                let dias = (periodo.hasta() - periodo.desde()).num_days() + 1;
                prop_assert_eq!(dias, i64::from(n));
            }
        }

        #[test]
        fn cada_dia_dura_24_horas(a in cualquier_fecha(), b in cualquier_fecha()) {
            if let Ok(periodo) = Periodo::entre(a.min(b), a.max(b)) {
                let dias = (periodo.hasta() - periodo.desde()).num_days() + 1;
                let instantes = periodo.instantes();
                prop_assert_eq!(instantes.end - instantes.start, TimeDelta::hours(24 * dias));
            }
        }
    }
}
