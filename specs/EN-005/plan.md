# Plan técnico — EN-005

- **Historia:** [EN-005](EN-005.md)
- **Contorno usado:** `dominio/src/lib.rs` está vacío en `f5a0c37`; no hay código de fechas.

## Contrato de interfaz
La frontera observable es la interfaz pública del paquete `dominio`: EN-005 no añade rutas. Todo está en `dominio::fechas`, con tipos de `chrono` 0.4.

```rust
/// Fecha y hora de Costa Rica (UTC−6, sin zona) de un instante, venga con la diferencia horaria que venga.
pub fn hora_local<Z: TimeZone>(instante: &DateTime<Z>) -> NaiveDateTime;

/// Día de Costa Rica al que pertenece un instante: la fecha de `hora_local`.
pub fn dia<Z: TimeZone>(instante: &DateTime<Z>) -> NaiveDate;

/// Instante de una fecha y hora que vino sin zona: se entiende como hora de Costa Rica.
/// El resultado lleva la diferencia −06:00. `None` si ese instante no se puede representar.
pub fn desde_hora_local(local: NaiveDateTime) -> Option<DateTime<FixedOffset>>;

/// Días completos de Costa Rica, con el primero y el último incluidos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Periodo { /* campos privados */ }

impl Periodo {
    pub fn entre(desde: NaiveDate, hasta: NaiveDate) -> Result<Self, PeriodoInvalido>;
    /// Los últimos `dias` días que terminan en el día de `ahora`, incluido.
    pub fn ultimos_dias<Z: TimeZone>(dias: u32, ahora: &DateTime<Z>) -> Result<Self, PeriodoInvalido>;
    pub fn desde(&self) -> NaiveDate;
    pub fn hasta(&self) -> NaiveDate;
    /// `start` es la medianoche con que empieza `desde`; `end`, la que sigue a `hasta` y ya no entra.
    pub fn instantes(&self) -> Range<DateTime<Utc>>;
}

/// Implementa `std::error::Error` y `Display`, con un mensaje en español.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeriodoInvalido {
    /// `hasta` es anterior a `desde`.
    Invertido,
    /// Se pidieron 0 días.
    SinDias,
    /// Alguno de los días o de los instantes del período no se puede representar.
    FueraDeRango,
}
```

- Si un período tiene a la vez las fechas invertidas y fuera de rango, el error es `Invertido`.
- Ninguna función entra en pánico con ninguna entrada. En los extremos de `chrono`, `hora_local` se queda en el valor límite (`NaiveDateTime::MIN`).
- Nada lee el reloj: `ahora` siempre es un parámetro.

**Cómo comprueba QA el contrato:** con `specs/EN-005/EN-005.verify`. El guion crea en una carpeta temporal un paquete propio (con su `[workspace]` vacío) que depende de `dominio` por ruta y de `chrono` (`default-features = false, features = ["std"]`), copia el `Cargo.lock` del repositorio y corre sus pruebas con Cargo sin red (`--offline`), después de un `cargo fetch --locked` del repositorio. Compila en `target/verify`, dentro del repositorio, para no llenar `/tmp` y aprovechar la caché. Un nombre de prueba por criterio: `ac_01_…`. El guion exige que corran todas: cero pruebas no es verde.
El RED esperado hoy: no compila porque `dominio::fechas` no existe (`E0432` o `E0433`), y por ninguna otra causa.

**AC-07, con `specs/EN-005/EN-005-AC-07.verify`:** las configuraciones `clippy.toml` (la de `servidor` y `fuentes`) y `dominio/clippy.toml` prohíben `date_naive`, `naive_utc` y `naive_local` de `chrono::DateTime` con `disallowed-methods`, y el aviso de cada una nombra `dominio::fechas::dia` (D-08). El guion corre `cargo clippy -- -D warnings` sobre un paquete temporal que llama a cada uno de los tres métodos por separado, con cada configuración (`CLIPPY_CONF_DIR`), y exige el rechazo por `disallowed_methods`; el mismo paquete sin esa llamada pasa. RED esperado hoy: clippy acepta la llamada.

## Rebanada vertical
Solo `dominio/src/fechas/`, su línea en `lib.rs`, `chrono` en `dominio/Cargo.toml` y la regla del linter. Sin migración, sin rutas y sin cambios en `servidor/src` ni `fuentes/src`.

## Tareas
| ID | Resultado | Criterios que pone en verde | Depende de | Presupuesto de producción | Superficie | Agente |
|---|---|---|---|---|---|---|
| TASK-001 | El módulo de fechas y la regla del linter | AC-01 a AC-07 | none | 110 | `TASK-001.scope` | programmer |

## Riesgos técnicos y preguntas abiertas
- EN-006 (carril `fuentes`, en curso) puede tocar `Cargo.toml`, `Cargo.lock` y `lib.rs`. `lib.rs` se une solo; `Cargo.lock` se regenera.

## Para consolidar al cierre
- Catálogo: días y horas de Costa Rica solo por `dominio::fechas`; diferencia fija; el linter prohíbe `date_naive`.
- ADR-001: la fila "Fechas" pasa a `chrono` con diferencia fija (D-03).

## Riesgo y comprobaciones independientes (05 §3.1)
- **Señales:** `validation` (períodos) y `boundary` por prudencia. Sin estado, dinero, persistencia, reintentos ni concurrencia: son funciones puras.
- **Invariantes, para cualquier entrada generada:**
  1. `hora_local(desde_hora_local(x)) == x` siempre que haya instante.
  2. Cambiar la diferencia horaria de un instante no cambia su `dia` ni su `hora_local`.
  3. Un instante está en `periodo.instantes()` si y solo si `desde <= dia(instante) <= hasta`.
  4. `ultimos_dias(n, ahora)` termina en `dia(ahora)` y abarca exactamente `n` días.
  5. Los instantes de un período duran 24 horas por día.
- **Oráculo independiente:** aritmética de segundos desde 1970 con enteros: `floor((segundos − 21600) / 86400)` da el número de día, sin usar zonas de `chrono`.
- **Contraejemplo mínimo:** `2026-12-22T05:59:59Z` es del 21 de diciembre; `2026-12-22T06:00:00Z`, del 22.
- **Pasadas independientes:** 12, 3 y 2 casos (diseño, revisión y reto; Sonnet 5.6, esfuerzo medio), sin duplicados ni expectativas en disputa. Los 17 están en `EN-005.verify`; `acceptance-test-plan.md` dice dónde.
- **RED:** AC-01 a AC-06 en `EN-005.verify`; AC-07 en `EN-005-AC-07.verify`. **Propiedades:** en las pruebas del módulo, con `proptest` (`cargo test -p dominio fechas`).
- **Fuzzing (P3):** no aplica. EN-005 no lee texto ni bytes: recibe fechas ya construidas, y las propiedades generan todo ese dominio. El verificador confirma la decisión.
