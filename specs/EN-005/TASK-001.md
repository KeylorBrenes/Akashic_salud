# TASK-001 — Días, horas sin zona y períodos en hora de Costa Rica

- **Story/Enabler/Bug/Batch:** EN-005
- **Track:** T2
- **Status:** Ready
- **Assigned agent:** programmer
- **Model level:** standard
- **Data the role sees:** code only
- **Depends on:** none
- **Risk:** Medium
- **Accumulated FAIL cycles:** 0 / 3

## Objetivo y resultado
`dominio::fechas` existe con el contrato de `plan.md`, y el linter impide sacar el día de un instante por otro camino.

## Alcance
Las piezas de la nota de diseño y sus pruebas.

## Fuera de alcance
- Agrupar por semana, mes u hora; comparar con el período anterior (US-143).
- Leer textos de fechas; `serde`; tipos de la API; cualquier cambio en `servidor/src` o `fuentes/src`.
- Leer el reloj.

## Criterios que pone en verde
AC-01 a AC-07 (última tarea: corre el ítem entero).

## Superficie
`TASK-001.scope`.

## Nota de diseño

### Piezas
| Pieza | Nueva | Responsabilidad |
|---|---|---|
| `dominio/src/fechas/mod.rs` | sí | `hora_local`, `dia` y `desde_hora_local`; declara `mod periodo` y reexporta `Periodo` y `PeriodoInvalido` |
| `dominio/src/fechas/periodo.rs` | sí | `Periodo` y `PeriodoInvalido` |
| `dominio/src/lib.rs` | no | Una línea: `pub mod fechas;` |
| `Cargo.toml` (raíz) | no | `chrono = { version = "0.4", default-features = false, features = ["std"] }`, fuera del comentario "Sin usar todavía". `chrono-tz` y `csv` no se tocan: EN-006 está en curso |
| `dominio/Cargo.toml` | no | `chrono` y `thiserror`; `proptest` en `dev-dependencies`, todo con `workspace = true` |
| `clippy.toml` y `dominio/clippy.toml` | no | `disallowed-methods` para `date_naive`, `naive_utc` y `naive_local` de `chrono::DateTime`, cada uno con `allow-invalid = true` y una razón que manda a `dominio::fechas::dia`. En `clippy.toml` la lista es nueva; en `dominio/clippy.toml` se suma a la que hay |

### Patrón
**Ninguno.** Funciones puras y un tipo con sus reglas en el constructor. Un `Periodo` que existe es válido: por eso sus campos son privados y `instantes` no devuelve error.

### Cómo se calcula
- La diferencia es una constante: `FixedOffset::west_opt(6 * 3600)`, resuelta en compilación.
- `hora_local`: parte de `instante.naive_utc()` y resta seis horas con `checked_add_offset`, que conserva los segundos intercalares. Es el único lugar de producción que usa `naive_utc`: lleva `#[expect(clippy::disallowed_methods, reason = "…")]` en la función, y ninguna otra cosa se exceptúa. Las pruebas usan lo permitido. Si no cabe, `NaiveDateTime::MIN`. No se usa `naive_local`, que entra en pánico en los extremos.
- `dia`: la fecha de `hora_local`. Es la única función que la calcula.
- `desde_hora_local`: `None` si el instante no cabe. Ojo con las funciones de `chrono` que entran en pánico en los extremos: se usan las que devuelven `Option`.
- `Periodo::entre`: primero comprueba el orden (`Invertido`); después, que las dos medianoches se puedan representar (`FueraDeRango`).
- `Periodo::ultimos_dias`: 0 da `SinDias`; si no, resta `dias − 1` días al día de `ahora` y termina en `entre`.
- `instantes`: las medianoches salen de `desde_hora_local`. Sin `unwrap` ni `expect` fuera de las pruebas: `Periodo` guarda los dos instantes que `entre` ya calculó, además de las dos fechas.

### Lo que no se hace
- No se usa `chrono-tz` ni una zona configurable (D-03).
- No se crea un tipo propio `Dia` ni `Instante`: `NaiveDate` y `DateTime` ya dicen lo que son.
- No se crea un trait de reloj: `ahora` es un parámetro.
- No se agrega `Periodo::contiene`, un iterador de días ni la cantidad de días: nadie los pide todavía.
- No se cambia el comportamiento por año (1979 a 1992).

### Mensajes de `PeriodoInvalido`
| Variante | Texto |
|---|---|
| `Invertido` | `la fecha final es anterior a la inicial` |
| `SinDias` | `la cantidad de días debe ser al menos 1` |
| `FueraDeRango` | `el período está fuera de las fechas que se pueden representar` |

### Pruebas técnicas
En `#[cfg(test)]` de cada archivo. Casos:
- **Ejemplos:** los de los criterios; un segundo antes, justo en y un segundo después de la medianoche; cambio de año; 29 de febrero.
- **Extremos:** `DateTime::<Utc>::MIN_UTC` y `MAX_UTC`; `NaiveDate::MIN` y `MAX`; `NaiveDateTime::MIN` y `MAX`; `ultimos_dias(u32::MAX, …)`; fechas invertidas en los extremos. Ninguno entra en pánico.
- **Propiedades con `proptest`:** las cinco de `plan.md`, en todo el rango de `chrono`. El oráculo del día es la aritmética entera de `plan.md`, nunca otra función del módulo.
- **La regla del linter** la comprueba `EN-005-AC-07.verify`; no lleva prueba en el módulo.

### Pruebas existentes que obliga a cambiar
Ninguna: `dominio` está vacío y no hay rutas nuevas.

### Catálogo
Cambia al cierre: `dominio::fechas` como única puerta a los días, la diferencia fija y la regla del linter.

## Validación
```
cargo test -p dominio
bash ci/run-verify.sh green . specs/EN-005/*.verify
cargo clippy --workspace --all-targets --locked -- -D warnings && cargo fmt --all --check
```

## Presupuesto
- **Production budget:** 110
- **Test budget:** 220

Por pieza: `mod.rs` 35, `periodo.rs` 60, manifiestos y linter 15.

## Plan de commits
1. `feat(EN-005): día y hora de Costa Rica de un instante` — `mod.rs`, dependencias, `lib.rs` y sus pruebas
2. `feat(EN-005): períodos de días completos` — `periodo.rs` y sus pruebas
3. `chore(EN-005): el linter prohíbe cortar los días por otro camino` — los dos `clippy.toml`

## Condición de cierre
Los tres comandos de validación en verde y las propiedades corridas.
