# Plan técnico — EN-006

- **Historia:** [EN-006](EN-006.md)
- **Contorno estructural:** `dominio/src/lib.rs` y `fuentes/src/lib.rs` están vacíos en `f5a0c37`.

## Contrato de interfaz
Biblioteca de Rust. Todo es público en `dominio::fuentes` (módulo plano: los archivos internos no se ven desde fuera). `Momento` es `chrono::DateTime<chrono::FixedOffset>`: el instante más la diferencia horaria. Ojo: `==` de chrono compara solo el instante; la diferencia horaria se compara con `.offset()`.

```rust
pub type Momento = chrono::DateTime<chrono::FixedOffset>;

// ── Modelo ──
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Senal { Pulso, Oxigeno, Pasos, Sueno, Actividad }

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Dispositivo(/* privado */);
impl Dispositivo {
    /// Recorta los espacios de los extremos. Vacío → Err(DispositivoVacio).
    pub fn nuevo(nombre: &str) -> Result<Self, DatoInvalido>;
    pub fn nombre(&self) -> &str;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Periodo { /* privado */ }
impl Periodo {
    /// fin <= inicio → Err(PeriodoInvertido)
    pub fn nuevo(inicio: Momento, fin: Momento) -> Result<Self, DatoInvalido>;
    pub fn inicio(&self) -> Momento;
    pub fn fin(&self) -> Momento;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Medicion { /* privado */ }
impl Medicion {
    /// 0 < lpm <= 300; si no (también NaN e infinito) → Err(ValorImposible)
    pub fn pulso(momento: Momento, lpm: f64) -> Result<Self, DatoInvalido>;
    /// 0 < porcentaje <= 100; si no (también NaN e infinito) → Err(ValorImposible)
    pub fn oxigeno(momento: Momento, porcentaje: f64) -> Result<Self, DatoInvalido>;
    pub fn senal(&self) -> Senal;
    pub fn momento(&self) -> Momento;
    pub fn valor(&self) -> f64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cantidad { /* privado */ }
impl Cantidad {
    pub fn pasos(periodo: Periodo, pasos: u32) -> Self; // 0 es válido
    pub fn senal(&self) -> Senal;
    pub fn periodo(&self) -> Periodo;
    pub fn valor(&self) -> u32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fase { Profundo, Ligero, Rem, Despierto, SinClasificar }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tramo { pub periodo: Periodo, pub fase: Fase }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sueno { /* privado */ }
impl Sueno {
    /// Ordena los tramos por inicio. Vacío → Err(SinTramos); dos que se cruzan → Err(TramosCruzados).
    /// Que uno empiece donde termina otro es válido. Un hueco entre tramos también: no se rellena.
    pub fn nuevo(tramos: Vec<Tramo>) -> Result<Self, DatoInvalido>;
    pub fn periodo(&self) -> Periodo;   // inicio del primero, fin del último
    pub fn tramos(&self) -> &[Tramo];   // ordenados
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoActividad { Caminata, Carrera, Ciclismo, Otra }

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
pub struct Actividad { /* privado */ }
impl Actividad {
    /// Distancia y calorías: finitas y >= 0. Pulsos: el mismo rango que Medicion::pulso.
    /// Cualquier otro valor presente → Err(ValorImposible).
    pub fn nueva(tipo: TipoActividad, periodo: Periodo, resumen: Resumen) -> Result<Self, DatoInvalido>;
    pub fn tipo(&self) -> TipoActividad;
    pub fn periodo(&self) -> Periodo;
    pub fn resumen(&self) -> Resumen;
}

#[derive(Debug, Clone, PartialEq)]
pub enum Dato { Medicion(Medicion), Cantidad(Cantidad), Sueno(Sueno), Actividad(Actividad) }
impl Dato { pub fn senal(&self) -> Senal; }

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DatoInvalido { ValorImposible, PeriodoInvertido, SinTramos, TramosCruzados, DispositivoVacio }

// ── Archivo y recolector ──
/// Sin `derive(Debug)`: su Debug escribe solo la vía y el tamaño, nunca el nombre ni el contenido.
#[derive(Clone, PartialEq, Eq)]
pub struct ArchivoOriginal {
    pub via: String,
    pub nombre: String,
    /// Última modificación según la vía o, si no la da, cuándo se recibió.
    pub fecha: Momento,
    pub contenido: Vec<u8>,
}

/// Punto desde el que seguir. Solo lo entiende el recolector que lo creó.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marca(pub String);
pub struct Novedades { pub archivos: Vec<ArchivoOriginal>, pub marca: Marca }
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub struct ErrorRecoleccion(pub &'static str);

pub trait Recolector: Send + Sync {
    /// Lo nuevo desde la marca (`None`: todo). Puede traer solo una parte: se repite con la marca
    /// nueva hasta que no haya archivos. Con la misma marca vuelve a traer lo mismo.
    fn novedades(
        &self,
        desde: Option<&Marca>,
    ) -> impl Future<Output = Result<Novedades, ErrorRecoleccion>> + Send;
}

// ── Traductor ──
#[derive(Debug, Clone, PartialEq)]
pub struct Lectura { pub dispositivo: Dispositivo, pub dato: Dato }

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MotivoDescarte { Invalido(DatoInvalido), Ilegible(&'static str) }

/// `posicion`: número de fila o de registro dentro del archivo, desde 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Descarte { pub posicion: u32, pub motivo: MotivoDescarte }

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Traduccion { pub lecturas: Vec<Lectura>, pub descartes: Vec<Descarte> }

/// El archivo entero no se puede leer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub struct Ilegible(pub &'static str);

pub trait Traductor: Send + Sync {
    fn senales(&self) -> &[Senal];
    fn reconoce(&self, archivo: &ArchivoOriginal) -> bool;
    fn traducir(&self, archivo: &ArchivoOriginal) -> Result<Traduccion, Ilegible>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lote {
    pub via: String,       // la del archivo
    pub archivo: String,   // el nombre del archivo
    pub lecturas: Vec<Lectura>,   // en el orden del traductor
    pub descartes: Vec<Descarte>, // en el orden del traductor
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErrorTraduccion {
    NoReconocido,
    Ambiguo,
    Ilegible(Ilegible),
    SenalNoDeclarada(Senal),
    /// Ninguna lectura y al menos un descarte.
    SinDatosValidos(Vec<Descarte>),
}

pub fn traducir(
    traductores: &[Box<dyn Traductor>],
    archivo: &ArchivoOriginal,
) -> Result<Lote, ErrorTraduccion>;
```

Reglas de `traducir`, en este orden:
1. Ningún traductor reconoce el archivo → `NoReconocido`. Más de uno → `Ambiguo`, y no se llama a `traducir` de ninguno.
2. El traductor responde `Ilegible` → `ErrorTraduccion::Ilegible`.
3. Una lectura de una señal que no está en `senales()` → `SenalNoDeclarada`, con la primera que aparezca.
4. Sin lecturas y con descartes → `SinDatosValidos`. Sin lecturas ni descartes → `Ok`, con el lote vacío.

Ningún mensaje (`Display`) lleva valores, nombres de archivo ni contenido (EN-007). Están en español.

### Cómo se comprueba (D-07)
- La prueba de QA es `tests/acceptance/fuentes/reloj_inventado.rs`: una prueba de integración de Rust con el reloj inventado; `reloj.rs`, `rechazos.rs` y `propiedades.rs`, en la misma carpeta, entran por `mod`. Usa solo `dominio::fuentes`, `chrono`, `proptest` y la biblioteca estándar. Cada función empieza con su criterio: `ac_01_…`.
- El programador la conecta en `fuentes/Cargo.toml`, sin copiarla: `[[test]] name = "reloj_inventado"`, `path = "../tests/acceptance/fuentes/reloj_inventado.rs"`. Desde entonces también corre con `cargo test --workspace`.
- Un comando por criterio, `specs/EN-006/EN-006-AC-0N.verify`: corre `cargo test -p fuentes --locked --test reloj_inventado ac_0N_`. Falla si no corrió ninguna prueba o si el `[[test]]` no apunta a ese archivo.
- Antes del código, RED es "no hay una prueba con ese nombre". Para saber que la prueba compila contra el contrato, QA la compila en su carpeta temporal contra una copia del contrato con cuerpos `todo!()`, que no se entrega.

## Corte vertical
`dominio/src/fuentes/` y la prueba en `fuentes`. Sin migración, sin API y sin cambios en `servidor`.

## Tareas
| ID | Resultado | Criterios que pone en verde | Depende de | Presupuesto de producción | Superficie | Agente |
|---|---|---|---|---|---|---|
| TASK-001 | El modelo común, las dos interfaces y el reloj inventado conectado | Todos | ninguna | 300 | `TASK-001.scope` | programmer |

## Riesgos técnicos
- **EN-005 (carril `fechas`) está en curso** y también declara `chrono` en `dominio/Cargo.toml` y un módulo en `dominio/src/lib.rs`. `lib.rs` se une solo; en `Cargo.toml` y `Cargo.lock`, el segundo en integrarse toma lo de `dev` y agrega lo que falte.
- `Recolector` no admite `dyn` por ser asíncrono. No hace falta: cada vía se arranca con su tipo.

## Para consolidar al cierre
- Catálogo: módulo `dominio::fuentes`, constructores que no dejan existir un valor imposible, motivos `&'static str` para que un error no pueda llevar un dato de salud, y `Debug` sin contenido en `ArchivoOriginal`.
- `docs/architecture.md`: el recorrido de una actividad llega con US-041.

## Riesgo y comprobaciones independientes (05 §3.1)
- **Dominios:** validación (rangos y períodos) y frontera (contenido de un archivo ajeno).
- **Propiedades:**

| Criterio | Invariante | Dominio generado | Oráculo independiente |
|---|---|---|---|
| AC-04 | Se acepta un pulso si y solo si 0 < x ≤ 300; un oxígeno, si y solo si 0 < x ≤ 100 | Todos los `f64`, con NaN, infinitos, −0 y los vecinos de cada límite | La tabla de la historia |
| AC-01 | El mismo sueño sale igual sea cual sea el orden de sus tramos | Tramos contiguos o con huecos, permutados | La lista ordenada antes de permutar |
| AC-04 | lecturas + descartes = filas, y cada descarte apunta a su fila mala | Archivos del reloj inventado con filas buenas y malas mezcladas | El generador, que sabe cuáles hizo malas |
| AC-05 | El resultado no depende del orden de los traductores | Listas de traductores permutadas | El número de los que reconocen el archivo |

- **Riesgo según `aes-risk.py`:** alto (`boundary`, `state`, `validation`). `state` no aplica: nada guarda estado.
- **Pasadas independientes:** 20, 7 y 9 casos (Claude Sonnet 5.6, esfuerzo medio). Un caso repetido con otra expectativa se resolvió con el contrato (`Descarte` no tiene `Display`), y una ambigüedad, con D-08. Los 34 que quedan están en la prueba de QA (`acceptance-test-plan.md`).
- **P3 (fuzzing):** no aplica. EN-006 no trae un lector de archivos reales; el del reloj inventado es código de prueba. El primero será el del pulso (US-134).
- **Secuencias con estado y mutación de estado:** no hay estado guardado. La mutación se aplica a los límites y a las cuatro reglas de `traducir`.
