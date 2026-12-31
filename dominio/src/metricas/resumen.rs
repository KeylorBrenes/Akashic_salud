use super::{Cifras, Valor, cifras::calcular};
use crate::fechas::Periodo;
use chrono::NaiveDate;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;

/// Una lectura y su día de Costa Rica.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Medida {
    pub dia: NaiveDate,
    pub valor: Valor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    SinDatos,
    SoloParciales,
    Pocas,
}

/// Lecturas completas disponibles y cuántas más hacen falta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Faltante {
    pub motivo: Motivo,
    pub hay: usize,
    pub faltan: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoDia {
    Completo,
    Parcial,
    SinDatos,
}

/// Un día del período. Solo los días con lecturas tienen cifras.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiaResumido {
    pub dia: NaiveDate,
    pub estado: EstadoDia,
    pub cifras: Option<Cifras>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConteoDias {
    pub completos: usize,
    pub parciales: usize,
    pub sin_datos: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resumen {
    pub cifras: Result<Cifras, Faltante>,
    pub conteo: ConteoDias,
    pub dias: Vec<DiaResumido>,
}

/// Resume el período hasta hoy. Solo las lecturas completas cuentan para el mínimo del período.
pub fn resumir(
    periodo: &Periodo,
    hoy: NaiveDate,
    medidas: &[Medida],
    parciales: &BTreeSet<NaiveDate>,
    minimo: NonZeroUsize,
) -> Resumen {
    let desde = periodo.desde();
    let hasta = periodo.hasta().min(hoy);
    let mut por_dia = BTreeMap::<_, Vec<_>>::new();
    for medida in medidas {
        if (desde..=hasta).contains(&medida.dia) {
            por_dia.entry(medida.dia).or_default().push(medida.valor);
        }
    }
    let completas = por_dia
        .iter()
        .filter(|(dia, _)| !parciales.contains(dia))
        .flat_map(|(_, valores)| valores.iter().copied());
    let cifras = match calcular(completas) {
        Some(cifras) if cifras.cantidad >= minimo.get() => Ok(cifras),
        Some(cifras) => Err(Faltante {
            motivo: Motivo::Pocas,
            hay: cifras.cantidad,
            faltan: minimo.get() - cifras.cantidad,
        }),
        None => Err(Faltante {
            motivo: if por_dia.is_empty() {
                Motivo::SinDatos
            } else {
                Motivo::SoloParciales
            },
            hay: 0,
            faltan: minimo.get(),
        }),
    };
    let mut conteo = ConteoDias {
        completos: 0,
        parciales: 0,
        sin_datos: 0,
    };
    let mut dias = Vec::new();
    for dia in desde.iter_days().take_while(|&dia| dia <= hasta) {
        let cifras = por_dia
            .get(&dia)
            .and_then(|valores| calcular(valores.iter().copied()));
        let estado = if cifras.is_none() {
            conteo.sin_datos += 1;
            EstadoDia::SinDatos
        } else if parciales.contains(&dia) {
            conteo.parciales += 1;
            EstadoDia::Parcial
        } else {
            conteo.completos += 1;
            EstadoDia::Completo
        };
        dias.push(DiaResumido {
            dia,
            estado,
            cifras,
        });
    }
    Resumen {
        cifras,
        conteo,
        dias,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_tres_conteos_cubren_todo_el_periodo_en_el_limite_del_calendario() {
        let ultimo = NaiveDate::MAX.pred_opt().unwrap();
        let anterior = ultimo.pred_opt().unwrap();
        let primero = anterior.pred_opt().unwrap();
        let periodo = Periodo::entre(primero, ultimo).unwrap();
        let valor = Valor::nuevo(1.).unwrap();
        let medidas = [
            Medida {
                dia: anterior,
                valor,
            },
            Medida { dia: ultimo, valor },
        ];
        let resumen = resumir(
            &periodo,
            ultimo,
            &medidas,
            &[anterior].into(),
            NonZeroUsize::MIN,
        );
        let conteo = resumen.conteo;
        assert_eq!(conteo.completos + conteo.parciales + conteo.sin_datos, 3);
        assert_eq!(resumen.dias.last().unwrap().dia, ultimo);
    }
}
