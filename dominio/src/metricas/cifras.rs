use super::Valor;

const MILLONESIMAS_POR_CENTESIMA: i128 = 10_000;

/// Promedio exacto de una o más lecturas.
#[derive(Debug, Clone, Copy)]
pub struct Promedio {
    suma: i128,
    cantidad: usize,
}

impl Promedio {
    /// Devuelve dos decimales, con las mitades alejándose de cero.
    pub fn entregado(&self) -> f64 {
        let unidad = self.cantidad as i128 * MILLONESIMAS_POR_CENTESIMA;
        let resto = self.suma % unidad;
        let mut centesimas = self.suma / unidad;
        if resto.abs() * 2 >= unidad {
            centesimas += resto.signum();
        }
        centesimas as f64 / 100.
    }
}

impl PartialEq for Promedio {
    fn eq(&self, otro: &Self) -> bool {
        let a = self.cantidad as i128;
        let b = otro.cantidad as i128;
        // Los restos y las cantidades están acotados por el tamaño de una lista en memoria.
        self.suma / a == otro.suma / b && (self.suma % a) * b == (otro.suma % b) * a
    }
}

impl Eq for Promedio {}

/// Promedio, extremos exactos y cantidad de un grupo de lecturas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cifras {
    pub promedio: Promedio,
    pub minimo: Valor,
    pub maximo: Valor,
    pub cantidad: usize,
}

pub(super) fn calcular(mut valores: impl Iterator<Item = Valor>) -> Option<Cifras> {
    let primero = valores.next()?;
    let mut minimo = primero;
    let mut maximo = primero;
    let mut suma = i128::from(primero.millonesimas());
    let mut cantidad = 1;
    for valor in valores {
        minimo = minimo.min(valor);
        maximo = maximo.max(valor);
        suma += i128::from(valor.millonesimas());
        cantidad += 1;
    }
    Some(Cifras {
        promedio: Promedio { suma, cantidad },
        minimo,
        maximo,
        cantidad,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn el_redondeo_queda_a_media_centesima_o_menos(
            valores in prop::collection::vec(-1_000_000_000_000_000_i64..=1_000_000_000_000_000, 1..32)
        ) {
            let suma = valores.iter().map(|&valor| i128::from(valor)).sum::<i128>();
            let promedio = Promedio { suma, cantidad: valores.len() };
            let centesimas = (promedio.entregado() * 100.).round() as i128;
            let unidad = valores.len() as i128 * 10_000;
            let representado = centesimas * unidad;
            let distancia = 2 * (representado - suma).abs();
            prop_assert!(distancia <= unidad);
            if distancia == unidad {
                prop_assert!(representado.abs() > suma.abs());
            }
        }
    }

    #[test]
    fn las_mitades_a_cada_lado_de_cero_se_alejan_de_cero() {
        for signo in [-1, 1] {
            let promedio = Promedio {
                suma: signo * 10_000,
                cantidad: 2,
            };
            assert_eq!(promedio.entregado(), signo as f64 * 0.01);
        }
    }

    #[test]
    fn la_igualdad_compara_fracciones_sin_desbordar_con_sumas_grandes() {
        let mitad = Promedio {
            suma: 1,
            cantidad: 2,
        };
        let doble = Promedio {
            suma: 2,
            cantidad: 4,
        };
        assert_eq!(mitad, doble);
        let cantidad = isize::MAX as usize / 16;
        let suma = cantidad as i128 * 999_999_999_999_999;
        let grande = Promedio { suma, cantidad };
        assert_eq!(
            grande,
            Promedio {
                suma: suma * 2,
                cantidad: cantidad * 2,
            }
        );
        assert_ne!(
            grande,
            Promedio {
                suma: suma - 1,
                cantidad
            }
        );
    }
}
