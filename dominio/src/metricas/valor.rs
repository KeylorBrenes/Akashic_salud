const MILLON: f64 = 1_000_000.;
const LIMITE: f64 = 1_000_000_000.;

/// Un valor medido, guardado en millonésimas exactas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Valor(i64);

/// Motivo por el que una lectura no se puede guardar como valor exacto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ValorInvalido {
    #[error("La lectura no es un número finito")]
    NoEsNumero,
    #[error("La lectura está fuera del rango permitido")]
    FueraDeRango,
    #[error("La lectura tiene más de seis decimales")]
    DemasiadosDecimales,
}

impl Valor {
    /// Acepta hasta mil millones en valor absoluto y hasta seis decimales.
    pub fn nuevo(valor: f64) -> Result<Self, ValorInvalido> {
        if !valor.is_finite() {
            return Err(ValorInvalido::NoEsNumero);
        }
        if valor.abs() > LIMITE {
            return Err(ValorInvalido::FueraDeRango);
        }
        let millonesimas = (valor * MILLON).round();
        if millonesimas / MILLON != valor {
            return Err(ValorInvalido::DemasiadosDecimales);
        }
        Ok(Self(millonesimas as i64))
    }

    /// Devuelve la lectura original. El cero negativo se representa como cero.
    pub fn valor(&self) -> f64 {
        self.0 as f64 / MILLON
    }

    pub(super) fn millonesimas(self) -> i64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn las_millonesimas_se_guardan_exactas(m in -1_000_000_000_000_000_i64..=1_000_000_000_000_000) {
            let lectura = m as f64 / MILLON;
            let valor = Valor::nuevo(lectura).unwrap();
            prop_assert_eq!(valor.0, m);
            prop_assert_eq!(valor.valor(), lectura);
        }

        #[test]
        fn una_lectura_aceptada_vuelve_identica(lectura in any::<f64>()) {
            if let Ok(valor) = Valor::nuevo(lectura) {
                prop_assert_eq!(valor.valor(), lectura);
            }
        }
    }

    #[test]
    fn los_vecinos_fuera_del_limite_tienen_prioridad_sobre_la_precision() {
        for lectura in [LIMITE, -LIMITE] {
            let vecino = f64::from_bits(lectura.to_bits() + 1);
            assert_eq!(Valor::nuevo(vecino), Err(ValorInvalido::FueraDeRango));
        }
        assert_eq!(Valor::nuevo(f64::INFINITY), Err(ValorInvalido::NoEsNumero));
    }

    #[test]
    fn el_positivo_mas_pequeno_no_se_convierte_en_cero() {
        assert_eq!(
            Valor::nuevo(f64::MIN_POSITIVE),
            Err(ValorInvalido::DemasiadosDecimales)
        );
        assert_eq!(Valor::nuevo(-0.).unwrap().valor().to_bits(), 0);
    }
}
