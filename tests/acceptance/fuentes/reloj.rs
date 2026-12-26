//! El reloj inventado («Zorb»), sus dobles y las ayudas de `reloj_inventado.rs`.
//! Formato: cabecera `ZORB/1|<dispositivo>`, una fila por línea, fecha `AAAAMMDDhhmmss+hhmm`,
//! pulso en latidos por segundo, oxígeno como fracción y distancia en kilómetros.

use chrono::{DateTime, TimeDelta};
use dominio::fuentes::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::task::{Context, Poll, Waker};

pub const TODAS: [Senal; 5] = [
    Senal::Pulso,
    Senal::Oxigeno,
    Senal::Pasos,
    Senal::Sueno,
    Senal::Actividad,
];
pub const INICIO: &str = "2026-03-10T10:00:00+05:45";
pub const FIN: &str = "2026-03-10T10:30:00+05:45";

// ── El reloj inventado ──

fn hora(s: &str) -> Result<Momento, MotivoDescarte> {
    DateTime::parse_from_str(s, "%Y%m%d%H%M%S%.f%z").map_err(|_| MotivoDescarte::Ilegible("fecha"))
}

/// `-` es «no viene».
fn campo<T: std::str::FromStr>(s: &str) -> Result<Option<T>, MotivoDescarte> {
    if s == "-" {
        return Ok(None);
    }
    s.parse()
        .map(Some)
        .map_err(|_| MotivoDescarte::Ilegible("número"))
}

fn numero(s: &str) -> Result<f64, MotivoDescarte> {
    campo(s)?.ok_or(MotivoDescarte::Ilegible("falta un número"))
}

fn rango(inicio: &str, fin: &str) -> Result<Periodo, MotivoDescarte> {
    Periodo::nuevo(hora(inicio)?, hora(fin)?).map_err(MotivoDescarte::Invalido)
}

fn fila(partes: &[&str]) -> Result<Dato, MotivoDescarte> {
    let malo = MotivoDescarte::Invalido;
    Ok(match *partes {
        ["P", t, v] => Dato::Medicion(Medicion::pulso(hora(t)?, numero(v)? * 60.0).map_err(malo)?),
        ["O", t, v] => {
            Dato::Medicion(Medicion::oxigeno(hora(t)?, numero(v)? * 100.0).map_err(malo)?)
        }
        ["C", i, f, n] => Dato::Cantidad(Cantidad::pasos(
            rango(i, f)?,
            campo(n)?.ok_or(MotivoDescarte::Ilegible("faltan los pasos"))?,
        )),
        ["A", tipo, i, f, km, kcal, pasos, medio, maximo] => {
            let tipo = match tipo {
                "andar" => TipoActividad::Caminata,
                "correr" => TipoActividad::Carrera,
                "pedal" => TipoActividad::Ciclismo,
                _ => TipoActividad::Otra,
            };
            let resumen = Resumen {
                distancia_m: campo::<f64>(km)?.map(|km| km * 1000.0),
                calorias: campo(kcal)?,
                pasos: campo(pasos)?,
                pulso_promedio: campo::<f64>(medio)?.map(|x| x * 60.0),
                pulso_maximo: campo::<f64>(maximo)?.map(|x| x * 60.0),
            };
            Dato::Actividad(Actividad::nueva(tipo, rango(i, f)?, resumen).map_err(malo)?)
        }
        _ => return Err(MotivoDescarte::Ilegible("fila")),
    })
}

pub struct Reloj;

impl Traductor for Reloj {
    fn senales(&self) -> &[Senal] {
        &TODAS
    }

    fn reconoce(&self, archivo: &ArchivoOriginal) -> bool {
        archivo.contenido.starts_with(b"ZORB/1|")
    }

    /// Las filas `S` forman una noche; si sus tramos se cruzan, se descarta entera (D-08).
    fn traducir(&self, archivo: &ArchivoOriginal) -> Result<Traduccion, Ilegible> {
        let texto = std::str::from_utf8(&archivo.contenido).map_err(|_| Ilegible("texto"))?;
        let texto = texto.strip_suffix('\n').ok_or(Ilegible("truncado"))?;
        let mut lineas = texto.split('\n');
        let cabecera = lineas.next().and_then(|l| l.strip_prefix("ZORB/1|"));
        let dispositivo = Dispositivo::nuevo(cabecera.ok_or(Ilegible("cabecera"))?)
            .map_err(|_| Ilegible("dispositivo"))?;
        let mut salida = Traduccion::default();
        let (mut noche, mut primera) = (Vec::new(), 0);
        let anotar = |salida: &mut Traduccion, posicion, resultado| match resultado {
            Ok(dato) => salida.lecturas.push(Lectura {
                dispositivo: dispositivo.clone(),
                dato,
            }),
            Err(motivo) => salida.descartes.push(Descarte { posicion, motivo }),
        };
        for (posicion, linea) in (1..).zip(lineas) {
            let partes: Vec<&str> = linea.split('|').collect();
            let ["S", i, f, fase] = partes[..] else {
                anotar(&mut salida, posicion, fila(&partes));
                continue;
            };
            let fase = match fase {
                "hondo" => Fase::Profundo,
                "suave" => Fase::Ligero,
                "ojos" => Fase::Rem,
                "vela" => Fase::Despierto,
                _ => Fase::SinClasificar,
            };
            match rango(i, f) {
                Ok(periodo) => {
                    primera = if noche.is_empty() { posicion } else { primera };
                    noche.push(Tramo { periodo, fase });
                }
                Err(motivo) => salida.descartes.push(Descarte { posicion, motivo }),
            }
        }
        if !noche.is_empty() {
            let sueno = Sueno::nuevo(noche)
                .map(Dato::Sueno)
                .map_err(MotivoDescarte::Invalido);
            anotar(&mut salida, primera, sueno);
        }
        Ok(salida)
    }
}

/// Traductor de respuesta fija, que cuenta cuántas veces le piden traducir.
pub struct Fijo {
    pub senales: Vec<Senal>,
    pub reconoce: &'static [u8],
    pub salida: Result<Traduccion, Ilegible>,
    pub llamadas: Arc<AtomicU32>,
}

impl Traductor for Fijo {
    fn senales(&self) -> &[Senal] {
        &self.senales
    }
    fn reconoce(&self, archivo: &ArchivoOriginal) -> bool {
        archivo.contenido.starts_with(self.reconoce)
    }
    fn traducir(&self, _: &ArchivoOriginal) -> Result<Traduccion, Ilegible> {
        self.llamadas.fetch_add(1, Ordering::SeqCst);
        self.salida.clone()
    }
}

/// Recolector de una vía que siempre tiene el mismo archivo.
pub struct Via(pub &'static str, pub String);

impl Recolector for Via {
    async fn novedades(&self, _: Option<&Marca>) -> Result<Novedades, ErrorRecoleccion> {
        let archivos = vec![archivo(self.0, "sint-a.zrb", &self.1)];
        Ok(Novedades {
            archivos,
            marca: Marca("1".into()),
        })
    }
}

// ── Ayudas ──

pub fn t(s: &str) -> Momento {
    DateTime::parse_from_rfc3339(s).expect("fecha de prueba bien escrita")
}

pub fn periodo(inicio: &str, fin: &str) -> Periodo {
    Periodo::nuevo(t(inicio), t(fin)).expect("período de prueba válido")
}

pub fn archivo(via: &str, nombre: &str, contenido: &str) -> ArchivoOriginal {
    let fecha = t("2026-03-12T00:00:00Z");
    ArchivoOriginal {
        via: via.into(),
        nombre: nombre.into(),
        fecha,
        contenido: contenido.into(),
    }
}

pub fn zorb(filas: &str) -> ArchivoOriginal {
    archivo(
        "via-x",
        "sint-a.zrb",
        &format!("ZORB/1|  Zorb 1  \n{filas}"),
    )
}

pub fn leer(
    traductor: impl Traductor + 'static,
    a: &ArchivoOriginal,
) -> Result<Lote, ErrorTraduccion> {
    let traductores: [Box<dyn Traductor>; 1] = [Box::new(traductor)];
    traducir(&traductores, a)
}

pub fn fijo(lecturas: Vec<Lectura>) -> Fijo {
    let salida = Ok(Traduccion {
        lecturas,
        descartes: vec![],
    });
    Fijo {
        senales: TODAS.into(),
        reconoce: b"ZORB",
        salida,
        llamadas: Arc::default(),
    }
}

pub fn lectura(dato: Dato) -> Lectura {
    Lectura {
        dispositivo: Dispositivo::nuevo("Zorb 1").expect("nombre no vacío"),
        dato,
    }
}

pub fn pulso(lpm: f64) -> Dato {
    Dato::Medicion(Medicion::pulso(t(INICIO), lpm).expect("pulso de prueba posible"))
}

/// Una de cada señal, en el orden de `TODAS`.
pub fn una_de_cada() -> Vec<Dato> {
    let p = periodo(INICIO, FIN);
    let tramos = vec![Tramo {
        periodo: p,
        fase: Fase::SinClasificar,
    }];
    let actividad = Actividad::nueva(TipoActividad::Otra, p, Resumen::default());
    vec![
        pulso(60.0),
        Dato::Medicion(Medicion::oxigeno(t(INICIO), 98.0).expect("oxígeno posible")),
        Dato::Cantidad(Cantidad::pasos(p, 0)),
        Dato::Sueno(Sueno::nuevo(tramos).expect("sueño válido")),
        Dato::Actividad(actividad.expect("actividad válida")),
    ]
}

pub fn lapso(p: Periodo) -> String {
    format!("{}/{}", p.inicio().to_rfc3339(), p.fin().to_rfc3339())
}

/// Todo lo que se ve de una lectura, con la diferencia horaria a la vista.
pub fn firma(l: &Lectura) -> String {
    let dato = match &l.dato {
        Dato::Medicion(m) => {
            format!("{:?} {} {}", m.senal(), m.momento().to_rfc3339(), m.valor())
        }
        Dato::Cantidad(c) => format!("{:?} {} {}", c.senal(), lapso(c.periodo()), c.valor()),
        Dato::Sueno(s) => {
            let tramos = s
                .tramos()
                .iter()
                .map(|x| format!("{} {:?}", lapso(x.periodo), x.fase));
            format!(
                "Sueno {} {:?}",
                lapso(s.periodo()),
                tramos.collect::<Vec<_>>()
            )
        }
        Dato::Actividad(a) => format!("{:?} {} {:?}", a.tipo(), lapso(a.periodo()), a.resumen()),
    };
    format!("{} | {dato}", l.dispositivo.nombre())
}

pub fn firmas(lecturas: &[Lectura]) -> Vec<String> {
    lecturas.iter().map(firma).collect()
}

pub const CINCO: &str = "\
P|20260310235000+0545|1.2
O|20260310235100+0545|0.97
C|20260310235200+0545|20260310235700+0545|40
A|andar|20260311060000+0545|20260311063000+0545|1.5|-|-|-|-
S|20260311000000+0545|20260311003000+0545|hondo
";

pub fn firma_de_tramos(tramos: &[Tramo]) -> Vec<String> {
    tramos
        .iter()
        .map(|x| format!("{} {:?}", lapso(x.periodo), x.fase))
        .collect()
}

/// Ejecuta un futuro que ya tiene su respuesta, sin un entorno asíncrono.
pub fn esperar<F: Future>(futuro: F) -> F::Output {
    let mut futuro = std::pin::pin!(futuro);
    match futuro
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(salida) => salida,
        Poll::Pending => panic!("el recolector de prueba no espera"),
    }
}

/// Un tramo entre dos minutos contados desde `INICIO`.
pub fn minutos(desde: i64, hasta: i64) -> Tramo {
    let en = |m| t(INICIO) + TimeDelta::minutes(m);
    let periodo = Periodo::nuevo(en(desde), en(hasta)).expect("tramo válido");
    Tramo {
        periodo,
        fase: Fase::Ligero,
    }
}
