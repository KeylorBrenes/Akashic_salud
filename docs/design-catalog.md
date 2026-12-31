# Catálogo de diseño — Akashic Salud

La memoria de diseño del proyecto (10 §6). El orquestador lo lee antes de cada nota de diseño y lo actualiza al cerrar cada ítem.

## Patrones en uso (nivel 2)
| Patrón | Dónde | Razón presente | Desde |
|---|---|---|---|
| Cada carril expone `rutas() -> OpenApiRouter<Arc<Estado>>`, y `rutas.rs` las suma con una línea `.merge(<carril>::rutas())` | `servidor/src/rutas.rs`, `base/mod.rs` | Unos 45 carriles suman rutas: la ruta y su descripción entran juntas, sin una lista central que choque | EN-001 |
| Vivo y listo separados. "Listo" se comprueba para cada pregunta: no hay temporizador, y solo se comparte una comprobación que empezó después de la pregunta | `base/salud.rs`, `BaseDeDatos::comprobar` | Salud sigue vivo sin su base y se recupera solo | EN-001 |
| `comprobar` usa una conexión propia, nunca del pool, y corre las migraciones cada vez | `base/base_de_datos.rs` | Una red colgada no agota el pool, y una base recreada vacía se pone al día | EN-001 |
| Una sola comprobación de la base a la vez, en una tarea que se queda con el turno (`lock_owned` y `spawn`) y tiene su propio límite de medio plazo. No depende de quien la pidió; su éxito, marcado con la hora en que **empezó**, sirve a quienes ya esperaban | `BaseDeDatos::comprobar` | De las 15 conexiones previstas quedan 2 libres. Atada a quien la pide, tras un corte y con preguntas continuas ninguna terminaba | BUG-001 |
| El servidor recibe el mismo límite que el cliente (`statement_timeout`) en la conexión que se puede abandonar | `base/base_de_datos.rs`, `revisar` | Soltar el socket no cierra una sesión que espera un bloqueo | BUG-001 |
| `BaseDeDatos::conexiones` es la única puerta a los datos: pone la base al día la primera vez y entrega el pool | `base/base_de_datos.rs` | Ningún carril consulta una base sin migrar. Cada llamada contesta en su propio plazo (BUG-001); pedir después una conexión al pool tiene el suyo aparte | EN-001 |
| Un solo tipo de error, `Problema` (Problem Details), con un constructor por error; también en el 404 y el 405 | `base/problema.rs`, `base/aplicacion.rs` | El contrato exige la misma forma en todo error, también en los que el framework decide por defecto | EN-001 |
| Los días, las horas sin zona y los períodos salen solo de `dominio::fechas`: `dia`, `hora_local`, `desde_hora_local` y `Periodo` | `dominio/src/fechas/` | Ocho ítems del backlog la requieren; si una lo hace en UTC, todo lo medido desde las 6 de la tarde cae al día siguiente | EN-005 |
| Un tipo que solo existe si es válido: campos privados, reglas en el constructor y lecturas que no fallan | `fechas/periodo.rs` | Quien recibe un `Periodo` no vuelve a revisarlo | EN-005 |
| Un período se consulta con `instantes()`: incluye `start` y excluye `end` | `fechas/periodo.rs` | Ningún carril suma horas ni busca "el último segundo" del día | EN-005 |
| Una fuente son dos piezas: `Recolector` (cómo llega el archivo) y `Traductor` (qué dice). Un traductor nuevo no toca `dominio` ni la API | `dominio/src/fuentes/`; ejemplo completo en `tests/acceptance/fuentes/reloj.rs` | La vía y el formato cambian por separado: cuatro traductores en el backlog y una segunda fuente (US-089) | EN-006 |
| Todo archivo se lee con `dominio::fuentes::traducir`: elige el traductor, rechaza lo no declarado y pone la vía y el nombre | `fuentes/traductor.rs` | Ningún traductor puede olvidar una regla ni el origen de los datos | EN-006 |
| Lo malo se anota, no se corrige: una fila mala es un `Descarte` con su posición y su motivo, y el resto entra | `fuentes/traductor.rs` | Decisión del dueño (EN-006, D-01); la usa US-088 | EN-006 |
| Una historia del reloj se prueba con el caso que le toca de `catalogo.json`, buscado por su `id`; un caso raro nuevo entra ahí con su prueba | `fuentes/tests/ejemplos/`; en aceptación, `support/ejemplos.ts` | Seis historias leen estos archivos, y ninguna puede usar datos reales | EN-008 |
| Promedio, mínimo, máximo y cantidad salen solo de `dominio::metricas::resumir`. La sección le dice qué días son parciales y cuántas lecturas pide su métrica | `dominio/src/metricas/` | La pantalla, los resúmenes y la IA dicen el mismo número (R2, R15): US-003, US-143 y toda métrica del backlog | EN-012 |
| Las cifras se calculan con enteros (`Valor` guarda millonésimas) y solo se redondea al entregar, con `Promedio::entregado()` | `metricas/valor.rs`, `metricas/cifras.rs` | Decisión del dueño (EN-012, D-03): el error no se acumula y el orden de las lecturas no cambia el resultado | EN-012 |
| Un `Promedio` no se construye fuera de su módulo ni se convierte en `Valor` | `metricas/cifras.rs` | Un promedio no se vuelve a promediar | EN-012 |
| Las lecturas del reloj se guardan solo con `servidor::lecturas::guardar` y se leen con `guardadas`. Ningún carril escribe la tabla `lecturas` | `servidor/src/lecturas/` | Todo o nada por archivo, y un dato una sola vez | EN-003 |
| La regla de qué dato gana es pura y vive en `dominio::lecturas::fusionar`: recibe lo guardado y lo entrante, y responde qué escribir y cuánto fue nuevo, corregido o repetido | `dominio/src/lecturas/` | Se prueba sin base, con cualquier orden de archivos | EN-003 |
| Una fila por cifra de actividad, cada una con la fecha de su archivo | tabla `lecturas`, `Campo` | Con una sola fecha por actividad, el resultado dependería del orden de llegada. Una cifra nueva no pide otra columna: suma su valor de `campo` | EN-003 |
| Un turno para guardar: `pg_advisory_xact_lock` dentro de la transacción, con `lock_timeout` de 10 s. Lo previo se lee **después** de tener el turno | `lecturas/guardar.rs` | La carga automática y la manual pueden coincidir, y la regla lee, decide y escribe | EN-003 |
| Escribir muchas filas con un solo `INSERT … SELECT FROM UNNEST(…) ON CONFLICT` | `lecturas/guardar.rs` | Un mes de pulso son unas 8.000 filas | EN-003 |

## Decidido no usar
| Patrón o abstracción | Razón | Señal que haría reconsiderarlo | Desde |
|---|---|---|---|
| Trait sobre la base o repositorio genérico | Una sola base | Un segundo almacén real | EN-001 |
| Un programa que genere los datos de ejemplo | Los archivos se leen a ojo y no hay nada que mantener | Necesitar meses con el volumen real, para medir velocidad | EN-008 |
| Recordar que la base está lista o migrada para contestar "listo" | Daría un falso listo si la base se cae o se recrea vacía | — | EN-001 |
| Migraciones en una tarea aparte del plazo | Todavía no hay ninguna lenta | Una migración que tarde más de 2 s: hoy no terminaría (BUG-001, D-08) | EN-001 |
| Varias comprobaciones a la vez, o guardar un "listo" por un tiempo | No caben en las conexiones, o darían un falso listo | — | BUG-001 |
| Extractor de JSON y errores de validación | Ninguna ruta recibe un cuerpo | La primera que lo reciba (US-001 o US-008): lo crea en `base/`, y la otra lo usa | EN-001 |
| Imagen Docker y `compose.yaml` | Van al final, por decisión del dueño | EN-015 | EN-001 |
| `chrono-tz` o una zona configurable | Seis horas fijas: ningún día dura distinto ni hay horas repetidas (EN-005, D-03) | Que Costa Rica vuelva a cambiar la hora | EN-005 |
| Tipos propios `Dia` o `Instante` | `NaiveDate` y `DateTime` ya lo dicen | — | EN-005 |
| Trait de reloj | `ahora` llega como parámetro | — | EN-005 |
| Un tipo por unidad (`Lpm`, `Metros`) | El constructor y el nombre del campo ya la dicen | Una función que reciba dos magnitudes distintas y las pueda confundir | EN-006 |
| `async-trait` o `dyn Recolector` | Cada vía se arranca con su tipo | Elegir la vía en marcha | EN-006 |
| Lista de traductores vacía "por si acaso" | No hay ninguno real | US-134, que trae el primero | EN-006 |
| Una biblioteca de decimales | Los enteros bastan para sumar y redondear | Una métrica que necesite más de seis decimales | EN-012 |
| Trait `Metrica` o un catálogo de métricas | Nadie lo entrega todavía | US-143, que las publica | EN-012 |
| Impedir con el linter que una sección promedie por su cuenta | Bloquearía usos válidos, como reducir los puntos de una gráfica | Que aparezca un segundo cálculo de cifras | EN-012 |
| Una tabla por señal o columnas por cifra de actividad | Una sola regla y una sola escritura para todas | Una consulta que no llegue a los 300 ms | EN-003 |
| Reintentar un guardado que falla | Repetirlo es seguro: lo decide quien llama | — | EN-003 |
| Guardar el valor reemplazado | El original lo conserva EN-002; el historial es de EN-014 | — | EN-003 |

## Cómo se aplica el nivel 1 en este proyecto
- **Configuración:** solo por variables de entorno, con una función pura de búsqueda (`Configuracion::desde`). Un error nombra la variable y nunca guarda la causa ni el valor. Se lee antes de iniciar los registros, para que nada de una configuración inválida llegue a ellos. Una opción de `DATABASE_URL` que el cliente ignoraría impide arrancar; una prueba compara la lista de opciones con el aviso del propio cliente y falla si cambia al actualizar `sqlx`.
- **Secretos:** ningún tipo que contenga la clave deriva `Debug`.
- **Causa de un error:** su `Display` la incluye y va al registro; el cuerpo de la respuesta es fijo.
- **Datos de salud en un error:** los motivos son `&'static str`, así que un valor leído del archivo no cabe en ellos. `ArchivoOriginal` escribe su `Debug` a mano, con la vía y el tamaño. `Lote`, `Lectura`, los tipos del modelo y los de `dominio::metricas` sí muestran sus valores con `Debug`: no se registran (EN-007).
- **Mensajes de error de `dominio`:** en español, empiezan en minúscula y no terminan en punto.
- **Dos `Periodo`:** `dominio::fechas::Periodo` son días completos de Costa Rica; `dominio::fuentes::Periodo`, dos instantes de una medida del reloj. Quien use los dos los nombra con su módulo.
- **Comparar momentos:** `==` entre dos `DateTime` compara solo el instante. La diferencia horaria se compara con `.offset()`.
- **Tiempo:** los plazos llegan por el constructor, y ninguna prueba espera tiempo real, salvo la de la sesión abandonada, que depende del límite de PostgreSQL (500 ms).
- **Pruebas de concurrencia:** toda espera lleva un límite en tiempo real (`con_limite`), para que una rotura falle y no se cuelgue. Con el reloj en pausa, un límite de Tokio saltaría antes de tiempo.
- **Pruebas con base real:** `ci/postgres.sh` levanta el contenedor compartido y es el único que conoce su imagen y puerto. En Rust, `#[sqlx::test]` crea la base de cada prueba; en aceptación, `support/base-de-datos.ts`.
- **Consultas `query!`:** con `sqlx-cli` de la misma versión que `sqlx`. Tras cambiar una: base temporal con las migraciones, `cargo sqlx prepare --workspace` y `.sqlx/` a git. `SQLX_OFFLINE` ya está puesto.
- **Precisión del tiempo:** el microsegundo, que es la de PostgreSQL. Se trunca con `trunc_subsecs(6)`, una vez, antes de comparar. El cliente trunca hacia el año 2000, así que las fechas anteriores se notan: una prueba de límites usa una.
- **Errores de la base en datos de salud:** `ErrorLecturas::Base` tiene un `Display` fijo y la causa en `source()`, porque un mensaje de PostgreSQL puede citar un valor. Nunca se registra con `Debug`.
- **Pruebas en archivo aparte:** `#[cfg(test)] mod pruebas;` va al final del archivo. Al principio, el guard cuenta todo el código que sigue como pruebas (EN-003).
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
