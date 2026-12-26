# TASK-001 — Una sola manera de conectar una fuente, demostrada con el reloj inventado

- **Historia:** EN-006
- **Track:** T2
- **Estado:** Ready
- **Agente:** programmer
- **Nivel de modelo:** estándar
- **Datos que ve el rol:** solo código
- **Depende de:** none
- **Riesgo:** Medio
- **Ciclos FAIL acumulados:** 0 / 3

## Objetivo y resultado esperado
`dominio::fuentes` cumple el contrato de `plan.md` y AC-01 a AC-05 quedan en verde.

## Alcance
El modelo común, el archivo original, las interfaces `Recolector` y `Traductor`, la función `traducir` y la conexión de la prueba de QA en `fuentes/Cargo.toml`.

## Fuera de alcance
- Traductores y recolectores reales, y una lista de traductores registrados: llega con el primero (US-134).
- Guardar, reconocer duplicados, fechas de Costa Rica, huella del archivo, recorrido GPS y variabilidad.
- `servidor/`, `migrations/`, `tests/acceptance/`, `specs/` y `ci/`.

## Criterios que pone en verde
Todos: es la única tarea del ítem, así que no lleva `.criteria`.

## Contexto técnico
El contrato de `plan.md`, `docs/architecture.md` ("La idea central", "Datos", "Carriles") y `docs/design-catalog.md`.

## Superficie de cambio
`specs/EN-006/TASK-001.scope`.

## Restricciones y permisos
Dependencias autorizadas, todas ya declaradas en `[workspace.dependencies]` y presentes en `Cargo.lock`:
- `dominio`: `chrono` y `thiserror`; para pruebas, `proptest`.
- `fuentes`: para pruebas, `chrono` y `proptest`.

`Cargo.toml` de la raíz solo cambia para quitar `chrono` del bloque "Sin usar todavía". `Cargo.lock` cambia solo en las dependencias de los dos paquetes. El PR necesita la etiqueta `aes:deps-approved`; el guard mostrará `PENDING`, y eso no es un BLOCKED.

`dominio/` no puede nombrar marcas de reloj (`no_brands`), tampoco en comentarios ni pruebas.

## Nota de diseño

### Piezas
| Pieza | Nueva | Responsabilidad |
|---|---|---|
| `dominio/src/lib.rs` | existe | Una línea: `pub mod fuentes;` |
| `dominio/src/fuentes/mod.rs` | sí | Declara los archivos privados y reexporta su contenido: por fuera se ve un módulo plano |
| `dominio/src/fuentes/modelo.rs` | sí | Lo que mide un reloj, en unidades fijas, sin valores imposibles: `Momento`, `Senal`, `Dispositivo`, `Periodo`, `Medicion`, `Cantidad`, `Fase`, `Tramo`, `Sueno`, `TipoActividad`, `Resumen`, `Actividad`, `Dato` y `DatoInvalido` |
| `dominio/src/fuentes/recolector.rs` | sí | Cómo llega un archivo: `ArchivoOriginal`, `Marca`, `Novedades`, `ErrorRecoleccion` y `Recolector` |
| `dominio/src/fuentes/traductor.rs` | sí | Qué dice un archivo: `Lectura`, `MotivoDescarte`, `Descarte`, `Traduccion`, `Ilegible`, `Traductor`, `Lote`, `ErrorTraduccion` y `traducir` |
| `fuentes/Cargo.toml` | existe | Conecta la prueba de QA: `[[test]]` con `name = "reloj_inventado"` y `path = "../tests/acceptance/fuentes/reloj_inventado.rs"` |

### Patrón (nivel 2)
- **Dos interfaces (`Recolector` y `Traductor`).** Razón presente: la vía y el formato cambian por separado; hay varios formatos en el backlog (US-134, US-023, US-037, US-041) y una segunda fuente prevista (US-089).
- **`&[Box<dyn Traductor>]`** en `traducir`: los traductores son de tipos distintos y se eligen al leer cada archivo.
- **`Recolector` con `impl Future + Send`**, sin `dyn` ni la biblioteca `async-trait`: cada vía se arranca con su tipo.

### Nivel 1 donde no es obvio
- **Un valor imposible no se puede construir.** Los campos de `Dispositivo`, `Periodo`, `Medicion`, `Cantidad`, `Sueno` y `Actividad` son privados, y su constructor es la única entrada.
- **Un solo lugar para el rango del pulso:** una función privada de `modelo.rs`, que usan `Medicion::pulso` y `Actividad::nueva`. Está escrita en positivo (`lpm > 0.0 && lpm <= 300.0`): así NaN queda fuera sin un caso aparte.
- **`Sueno::nuevo`** ordena por inicio y compara cada tramo con el siguiente: se cruzan si el siguiente empieza antes de que termine el anterior. No rellena huecos ni une tramos.
- **Los textos de error son `&'static str`:** un valor leído del archivo no cabe en ellos. `Display` (con `thiserror`) está en español y nunca incluye valores, nombres de archivo ni contenido. El de `ErrorTraduccion::SinDatosValidos` dice cuántas filas fallaron.
- **`Debug` de `ArchivoOriginal`** se escribe a mano: vía y tamaño en bytes. `Novedades` no deriva `Debug`.
- **`traducir`** sigue las cuatro reglas del contrato, en ese orden, y copia la vía y el nombre del archivo al `Lote`. Así un traductor no puede olvidarlos.
- **Tiempo:** nada lee el reloj. `chrono` se usa tal cual viene en el workspace.

### Lo que no se hace
- No hay `Default`, `From<f64>` ni `serde` en los tipos del modelo: nadie los usa todavía. `Default` va solo en `Resumen` y `Traduccion`.
- No hay un tipo por unidad (`Lpm`, `Metros`): el constructor y el nombre del campo ya la dicen.
- No se convierten unidades en `dominio`: es trabajo de cada traductor.
- `traducir` no registra nada, no atrapa pánicos ni ordena las lecturas.
- No se crean carpetas vacías en `fuentes/src` ni ayudantes para traductores futuros.
- La prueba de QA no se copia ni se edita. Si no compila contra el contrato, es un BLOCKED.

### Pruebas que la tarea obliga a cambiar
Ninguna: no hay código que use estos módulos.

### ¿Cambia el catálogo?
Sí, al cierre (lista en `plan.md`).

## Comandos exactos de validación
```
cargo test -p dominio
cargo test -p fuentes --test reloj_inventado
bash ci/run-verify.sh green origin/dev specs/EN-006/*.verify
bash ci/validate.sh
```

## Pruebas de regresión afectadas
Ninguna. EN-001 no cambia: `servidor` no usa `dominio::fuentes`.

## Pruebas técnicas que pide la nota
Las que la prueba de QA no ve o que protegen un límite. Van en `#[cfg(test)]` de cada archivo.

| Pieza | Casos |
|---|---|
| `Medicion` | `proptest` sobre todos los `f64`: se acepta si y solo si está en el rango; y los vecinos exactos de cada límite (0, −0, el menor positivo, 300, 100 y el siguiente de cada uno), NaN e infinitos |
| `Actividad` | Distancia y calorías: 0 vale, negativo y NaN no. El pulso promedio y el máximo usan el rango de `Medicion::pulso`. Un resumen vacío es válido y sigue vacío |
| `Sueno` | `proptest`: cualquier orden de los mismos tramos da el mismo sueño. Tramos pegados y con hueco, válidos; cruzados por un segundo, contenidos y repetidos, no. Un hueco no se rellena |
| `Periodo`, `Dispositivo` | Fin igual al inicio, también con otra diferencia horaria; nombre vacío y solo espacios |
| `ArchivoOriginal` | Su `Debug` no contiene el nombre ni el contenido |
| `traducir` | Las cuatro reglas y su orden; con dos que reconocen, no se llama a `traducir` de ninguno; el resultado no depende del orden de la lista |
| Errores | Ningún `Display` contiene un valor, un nombre de archivo ni contenido |

## Presupuesto
- **Producción:** 290 (modelo 185, recolector 40, traductor 60, resto 5)
- **Pruebas:** 260, sin contar la de QA

## Plan de commits
1. `feat(EN-006): modelo común de lo que mide un reloj` — y sus pruebas
2. `feat(EN-006): archivo original y recolector` — y sus pruebas
3. `feat(EN-006): traductor y reglas para leer un archivo` — y sus pruebas
4. `test(EN-006): conecta el reloj inventado` — `fuentes/Cargo.toml` y `Cargo.lock`

Cada commit compila y pasa sus pruebas.

## Condición de terminado
Los comandos de validación en verde y el informe con su salida.
