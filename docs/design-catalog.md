# Catálogo de diseño — Akashic Salud

La memoria de diseño del proyecto (10 §6). El orquestador lo lee antes de cada nota de diseño y lo actualiza al cerrar cada ítem.

## Patrones en uso (nivel 2)
| Patrón | Dónde | Razón presente | Desde |
|---|---|---|---|
| Cada carril expone `rutas() -> OpenApiRouter<Arc<Estado>>`, y `rutas.rs` las suma con una línea `.merge(<carril>::rutas())` | `servidor/src/rutas.rs`, `base/mod.rs` | Unos 45 carriles suman rutas: la ruta y su descripción entran juntas, sin una lista central que choque | EN-001 |
| Vivo y listo separados. "Listo" se comprueba en cada pregunta: no hay temporizador ni respuesta guardada | `base/salud.rs`, `BaseDeDatos::comprobar` | Salud sigue vivo sin su base y se recupera solo | EN-001 |
| `comprobar` usa una conexión propia, nunca del pool, y corre las migraciones cada vez | `base/base_de_datos.rs` | Una red colgada no agota el pool, y una base recreada vacía se pone al día | EN-001 |
| `BaseDeDatos::conexiones` es la única puerta a los datos: pone la base al día la primera vez y entrega el pool | `base/base_de_datos.rs` | Ningún carril consulta una base sin migrar. BUG-001 le pone tope a la espera | EN-001 |
| Un solo tipo de error, `Problema` (Problem Details), con un constructor por error; también en el 404 y el 405 | `base/problema.rs`, `base/aplicacion.rs` | El contrato exige la misma forma en todo error, también en los que el framework decide por defecto | EN-001 |
| Los días, las horas sin zona y los períodos salen solo de `dominio::fechas`: `dia`, `hora_local`, `desde_hora_local` y `Periodo` | `dominio/src/fechas/` | Ocho ítems del backlog la requieren; si una lo hace en UTC, todo lo medido desde las 6 de la tarde cae al día siguiente | EN-005 |
| Un tipo que solo existe si es válido: campos privados, reglas en el constructor y lecturas que no fallan | `fechas/periodo.rs` | Quien recibe un `Periodo` no vuelve a revisarlo | EN-005 |
| Un período se consulta con `instantes()`: incluye `start` y excluye `end` | `fechas/periodo.rs` | Ningún carril suma horas ni busca "el último segundo" del día | EN-005 |

## Decidido no usar
| Patrón o abstracción | Razón | Señal que haría reconsiderarlo | Desde |
|---|---|---|---|
| Trait sobre la base o repositorio genérico | Una sola base | Un segundo almacén real | EN-001 |
| Recordar que la base está lista o migrada para contestar "listo" | Daría un falso listo si la base se cae o se recrea vacía | — | EN-001 |
| Migraciones en una tarea aparte del plazo | Todavía no hay ninguna lenta | Una migración que tarde más de 4 s: hoy no terminaría | EN-001 |
| Extractor de JSON y errores de validación | Ninguna ruta recibe un cuerpo | La primera que lo reciba (US-001 o US-008): lo crea en `base/`, y la otra lo usa | EN-001 |
| Imagen Docker y `compose.yaml` | Van al final, por decisión del dueño | EN-015 | EN-001 |
| `chrono-tz` o una zona configurable | Seis horas fijas: ningún día dura distinto ni hay horas repetidas (EN-005, D-03) | Que Costa Rica vuelva a cambiar la hora | EN-005 |
| Tipos propios `Dia` o `Instante` | `NaiveDate` y `DateTime` ya lo dicen | — | EN-005 |
| Trait de reloj | `ahora` llega como parámetro | — | EN-005 |

## Cómo se aplica el nivel 1 en este proyecto
- **Configuración:** solo por variables de entorno, con una función pura de búsqueda (`Configuracion::desde`). Un error nombra la variable y nunca guarda la causa ni el valor. Se lee antes de iniciar los registros, porque el cliente de PostgreSQL escribe el valor de las opciones que no conoce.
- **Secretos:** ningún tipo que contenga la clave deriva `Debug`.
- **Causa de un error:** su `Display` la incluye y va al registro; el cuerpo de la respuesta es fijo.
- **Tiempo:** los plazos llegan por el constructor, y ninguna prueba espera tiempo real.
- **Pruebas con base real:** `ci/postgres.sh` levanta el contenedor compartido y es el único que conoce su imagen y puerto. En Rust, `#[sqlx::test]` crea la base de cada prueba; en aceptación, `support/base-de-datos.ts`.
- **Consultas `query!`:** todavía no hay. La primera instala `sqlx-cli` (la misma versión que `sqlx`), genera `.sqlx/` con `cargo sqlx prepare --workspace` y lo sube a git. `SQLX_OFFLINE` ya está puesto.
- **`Migrator::run_direct`:** función oculta de `sqlx`, porque con `run` la ruta no compila. Se revisa al actualizar `sqlx`.

## Reglas de nivel 1 que cubre la CI
| Regla | Herramienta y configuración |
|---|---|
| `dominio` no lee el reloj | `dominio/clippy.toml`, `disallowed-methods` |
| `dominio` no nombra marcas | `no_brands` en `ci/stack.sh` |
| `dominio` no depende de `fuentes` ni de `servidor` | El compilador, por los `Cargo.toml` |
| Sin `unwrap` fuera de las pruebas | `clippy::unwrap_used` en `Cargo.toml` |
| El día no se saca de la hora universal: `date_naive`, `naive_utc` y `naive_local` prohibidos. `day()` y `format()` sobre un `DateTime` quedan a cargo de la revisión | `clippy.toml` y `dominio/clippy.toml`, `disallowed-methods`; lo comprueba `EN-005-AC-07.verify` |
| Formato y comentarios de 100 columnas | `rustfmt.toml`, `ci/aes-comment-width.sh` |
