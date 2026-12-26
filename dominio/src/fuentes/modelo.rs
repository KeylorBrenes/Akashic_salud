//! Lo que mide un reloj, en unidades fijas y sin valores imposibles.

/// Un instante con la diferencia horaria del lugar.
pub type Momento = chrono::DateTime<chrono::FixedOffset>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Senal {
    Pulso,
    Oxigeno,
    Pasos,
    Sueno,
    Actividad,
}

/// El nombre que se lee en un texto.
impl std::fmt::Display for Senal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Pulso => "pulso",
            Self::Oxigeno => "oxígeno",
            Self::Pasos => "pasos",
            Self::Sueno => "sueño",
            Self::Actividad => "actividad",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DatoInvalido {
    #[error("el valor no es posible")]
    ValorImposible,
    #[error("el período no termina después de empezar")]
    PeriodoInvertido,
    #[error("el sueño no tiene tramos")]
    SinTramos,
    #[error("el sueño tiene dos fases a la vez")]
    TramosCruzados,
    #[error("el dispositivo no tiene nombre")]
    DispositivoVacio,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Dispositivo(String);

impl Dispositivo {
    pub fn nuevo(nombre: &str) -> Result<Self, DatoInvalido> {
        let nombre = nombre.trim();
        if nombre.is_empty() {
            return Err(DatoInvalido::DispositivoVacio);
        }
        Ok(Self(nombre.to_owned()))
    }

    pub fn nombre(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Periodo {
    inicio: Momento,
    fin: Momento,
}

impl Periodo {
    pub fn nuevo(inicio: Momento, fin: Momento) -> Result<Self, DatoInvalido> {
        if fin <= inicio {
            return Err(DatoInvalido::PeriodoInvertido);
        }
        Ok(Self { inicio, fin })
    }

    pub fn inicio(&self) -> Momento {
        self.inicio
    }

    pub fn fin(&self) -> Momento {
        self.fin
    }
}

/// En positivo, para que NaN quede fuera sin un caso aparte.
fn es_pulso_posible(lpm: f64) -> bool {
    lpm > 0.0 && lpm <= 300.0
}

/// Un valor en un instante.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Medicion {
    senal: Senal,
    momento: Momento,
    valor: f64,
}

impl Medicion {
    /// En latidos por minuto.
    pub fn pulso(momento: Momento, lpm: f64) -> Result<Self, DatoInvalido> {
        Self::posible(Senal::Pulso, momento, lpm, es_pulso_posible(lpm))
    }

    pub fn oxigeno(momento: Momento, porcentaje: f64) -> Result<Self, DatoInvalido> {
        let vale = porcentaje > 0.0 && porcentaje <= 100.0;
        Self::posible(Senal::Oxigeno, momento, porcentaje, vale)
    }

    fn posible(
        senal: Senal,
        momento: Momento,
        valor: f64,
        vale: bool,
    ) -> Result<Self, DatoInvalido> {
        if !vale {
            return Err(DatoInvalido::ValorImposible);
        }
        Ok(Self {
            senal,
            momento,
            valor,
        })
    }

    pub fn senal(&self) -> Senal {
        self.senal
    }

    pub fn momento(&self) -> Momento {
        self.momento
    }

    pub fn valor(&self) -> f64 {
        self.valor
    }
}

/// Lo que se cuenta durante un período.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cantidad {
    periodo: Periodo,
    pasos: u32,
}

impl Cantidad {
    pub fn pasos(periodo: Periodo, pasos: u32) -> Self {
        Self { periodo, pasos }
    }

    pub fn senal(&self) -> Senal {
        Senal::Pasos
    }

    pub fn periodo(&self) -> Periodo {
        self.periodo
    }

    pub fn valor(&self) -> u32 {
        self.pasos
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fase {
    Profundo,
    Ligero,
    Rem,
    Despierto,
    SinClasificar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tramo {
    pub periodo: Periodo,
    pub fase: Fase,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sueno {
    periodo: Periodo,
    tramos: Vec<Tramo>,
}

impl Sueno {
    /// Ordena los tramos por inicio. No rellena huecos ni une tramos.
    pub fn nuevo(mut tramos: Vec<Tramo>) -> Result<Self, DatoInvalido> {
        tramos.sort_by_key(|tramo| tramo.periodo.inicio);
        let (Some(primero), Some(ultimo)) = (tramos.first(), tramos.last()) else {
            return Err(DatoInvalido::SinTramos);
        };
        let periodo = Periodo {
            inicio: primero.periodo.inicio,
            fin: ultimo.periodo.fin,
        };
        let cruzados = |par: &[Tramo]| par[1].periodo.inicio < par[0].periodo.fin;
        if tramos.windows(2).any(cruzados) {
            return Err(DatoInvalido::TramosCruzados);
        }
        Ok(Self { periodo, tramos })
    }

    pub fn periodo(&self) -> Periodo {
        self.periodo
    }

    pub fn tramos(&self) -> &[Tramo] {
        &self.tramos
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoActividad {
    Caminata,
    Carrera,
    Ciclismo,
    Otra,
}

/// `None` = la fuente no lo trae.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Resumen {
    pub distancia_m: Option<f64>,
    pub calorias: Option<f64>,
    pub pasos: Option<u32>,
    pub pulso_promedio: Option<f64>,
    pub pulso_maximo: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Actividad {
    tipo: TipoActividad,
    periodo: Periodo,
    resumen: Resumen,
}

impl Actividad {
    pub fn nueva(
        tipo: TipoActividad,
        periodo: Periodo,
        resumen: Resumen,
    ) -> Result<Self, DatoInvalido> {
        let magnitudes = [resumen.distancia_m, resumen.calorias];
        let pulsos = [resumen.pulso_promedio, resumen.pulso_maximo];
        let magnitudes_posibles = magnitudes
            .into_iter()
            .flatten()
            .all(|valor| valor.is_finite() && valor >= 0.0);
        if !magnitudes_posibles || !pulsos.into_iter().flatten().all(es_pulso_posible) {
            return Err(DatoInvalido::ValorImposible);
        }
        Ok(Self {
            tipo,
            periodo,
            resumen,
        })
    }

    pub fn tipo(&self) -> TipoActividad {
        self.tipo
    }

    pub fn periodo(&self) -> Periodo {
        self.periodo
    }

    pub fn resumen(&self) -> Resumen {
        self.resumen
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Dato {
    Medicion(Medicion),
    Cantidad(Cantidad),
    Sueno(Sueno),
    Actividad(Actividad),
}

impl Dato {
    pub fn senal(&self) -> Senal {
        match self {
            Self::Medicion(medicion) => medicion.senal(),
            Self::Cantidad(cantidad) => cantidad.senal(),
            Self::Sueno(_) => Senal::Sueno,
            Self::Actividad(_) => Senal::Actividad,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn en(segundos: i64) -> Momento {
        let zona = chrono::FixedOffset::east_opt(3600).expect("zona válida");
        let instante = chrono::DateTime::from_timestamp(segundos, 0).expect("instante válido");
        instante.with_timezone(&zona)
    }

    /// Segundos: cercanos, para que los instantes coincidan a menudo, o lejanos.
    fn instante() -> impl Strategy<Value = i64> {
        prop_oneof![-2..3_i64, -4_000_000_000..4_000_000_000_i64]
    }

    fn diferencia() -> impl Strategy<Value = chrono::FixedOffset> {
        (-86_399..86_400).prop_map(|s| chrono::FixedOffset::east_opt(s).expect("menos de un día"))
    }

    fn lapso(inicio: i64, fin: i64) -> Periodo {
        Periodo::nuevo(en(inicio), en(fin)).expect("período válido")
    }

    fn noche(lapsos: &[(i64, i64)]) -> Result<Sueno, DatoInvalido> {
        let tramo = |&(i, f): &(i64, i64)| Tramo {
            periodo: lapso(i, f),
            fase: Fase::Ligero,
        };
        Sueno::nuevo(lapsos.iter().map(tramo).collect())
    }

    #[test]
    fn los_vecinos_de_cada_limite() {
        let menor = f64::from_bits(1);
        let casos = [
            (0.0, false, false),
            (-0.0, false, false),
            (menor, true, true),
            (menor.next_up(), true, true),
            (100.0, true, true),
            (100.0_f64.next_up(), true, false),
            (300.0, true, false),
            (300.0_f64.next_up(), false, false),
            (f64::NAN, false, false),
            (f64::INFINITY, false, false),
            (f64::NEG_INFINITY, false, false),
        ];
        for (x, pulso, oxigeno) in casos {
            assert_eq!(Medicion::pulso(en(0), x).is_ok(), pulso, "pulso {x}");
            assert_eq!(Medicion::oxigeno(en(0), x).is_ok(), oxigeno, "oxígeno {x}");
        }
    }

    proptest! {
        #[test]
        fn solo_entran_los_valores_del_rango(
            x in prop_oneof![prop::num::f64::ANY, -5.0..305.0]
        ) {
            prop_assert_eq!(Medicion::pulso(en(0), x).is_ok(), x > 0.0 && x <= 300.0);
            prop_assert_eq!(Medicion::oxigeno(en(0), x).is_ok(), x > 0.0 && x <= 100.0);
        }

        #[test]
        fn el_orden_de_los_tramos_no_cambia_el_sueno(
            (lapsos, barajados) in Just(vec![(0, 10), (10, 20), (25, 30), (40, 41)])
                .prop_flat_map(|v| (Just(v.clone()), Just(v).prop_shuffle()))
        ) {
            prop_assert_eq!(noche(&barajados), noche(&lapsos));
        }

        #[test]
        fn el_dispositivo_se_guarda_sin_espacios_en_los_extremos(
            antes in r"\s{0,4}",
            nucleo in r"([^\s](.{0,8}[^\s])?)?",
            despues in r"\s{0,4}",
        ) {
            let escrito = format!("{antes}{nucleo}{despues}");
            match Dispositivo::nuevo(&escrito) {
                Ok(dispositivo) => {
                    prop_assert!(!nucleo.is_empty());
                    prop_assert_eq!(dispositivo.nombre(), &nucleo);
                    prop_assert_eq!(Dispositivo::nuevo(dispositivo.nombre()), Ok(dispositivo.clone()));
                }
                Err(motivo) => {
                    prop_assert!(nucleo.is_empty());
                    prop_assert_eq!(motivo, DatoInvalido::DispositivoVacio);
                }
            }
        }

        #[test]
        fn un_periodo_termina_en_un_instante_posterior(
            (inicio, fin) in (instante(), instante()),
            (zona_inicio, zona_fin) in (diferencia(), diferencia()),
        ) {
            let periodo = Periodo::nuevo(
                en(inicio).with_timezone(&zona_inicio),
                en(fin).with_timezone(&zona_fin),
            );
            prop_assert_eq!(periodo.is_ok(), fin > inicio);
        }

        #[test]
        fn distancia_y_calorias_son_finitas_y_no_negativas(
            x in prop_oneof![prop::num::f64::ANY, -5.0..5.0]
        ) {
            let vale = x.is_finite() && x >= 0.0;
            let distancia = Resumen { distancia_m: Some(x), ..Resumen::default() };
            let calorias = Resumen { calorias: Some(x), ..Resumen::default() };
            for resumen in [distancia, calorias] {
                let actividad = Actividad::nueva(TipoActividad::Otra, lapso(0, 60), resumen);
                prop_assert_eq!(actividad.is_ok(), vale);
            }
        }
    }

    #[test]
    fn tramos_pegados_o_con_hueco_valen_y_cruzados_no() {
        let sueno = noche(&[(20, 30), (0, 10), (10, 15)]).expect("sin cruces");
        let lapsos: Vec<_> = sueno.tramos().iter().map(|t| t.periodo).collect();
        assert_eq!(lapsos, [lapso(0, 10), lapso(10, 15), lapso(20, 30)]);
        assert_eq!(sueno.periodo(), lapso(0, 30));
        for cruzados in [[(0, 10), (9, 20)], [(0, 30), (5, 10)], [(0, 10), (0, 10)]] {
            assert_eq!(noche(&cruzados), Err(DatoInvalido::TramosCruzados));
        }
        assert_eq!(noche(&[]), Err(DatoInvalido::SinTramos));
    }

    #[test]
    fn resumen_de_una_actividad() {
        let nueva = |resumen| Actividad::nueva(TipoActividad::Otra, lapso(0, 60), resumen);
        let vacio = nueva(Resumen::default()).expect("válida");
        assert_eq!(vacio.resumen(), Resumen::default());
        let magnitudes = |x| {
            [
                Resumen {
                    distancia_m: Some(x),
                    ..Resumen::default()
                },
                Resumen {
                    calorias: Some(x),
                    ..Resumen::default()
                },
            ]
        };
        let pulsos = |x| {
            [
                Resumen {
                    pulso_promedio: Some(x),
                    ..Resumen::default()
                },
                Resumen {
                    pulso_maximo: Some(x),
                    ..Resumen::default()
                },
            ]
        };
        for (casos, vale) in [
            (magnitudes(0.0), true),
            (magnitudes(-1.0), false),
            (magnitudes(f64::NAN), false),
            (magnitudes(f64::INFINITY), false),
            (pulsos(300.0), true),
            (pulsos(0.0), false),
            (pulsos(301.0), false),
        ] {
            for resumen in casos {
                assert_eq!(nueva(resumen).is_ok(), vale, "{resumen:?}");
            }
        }
    }

    #[test]
    fn un_periodo_vacio_y_un_dispositivo_sin_nombre_no_existen() {
        let zona = chrono::FixedOffset::east_opt(0).expect("zona válida");
        let mismo_instante = en(10).with_timezone(&zona);
        assert_eq!(
            Periodo::nuevo(en(10), mismo_instante),
            Err(DatoInvalido::PeriodoInvertido)
        );
        for vacio in ["", "  "] {
            assert_eq!(
                Dispositivo::nuevo(vacio),
                Err(DatoInvalido::DispositivoVacio)
            );
        }
    }

    #[test]
    fn los_motivos_no_llevan_valores() {
        use DatoInvalido::*;
        let todos = [
            ValorImposible,
            PeriodoInvertido,
            SinTramos,
            TramosCruzados,
            DispositivoVacio,
        ];
        for motivo in todos {
            assert!(!motivo.to_string().contains(|c: char| c.is_ascii_digit()));
        }
    }
}
