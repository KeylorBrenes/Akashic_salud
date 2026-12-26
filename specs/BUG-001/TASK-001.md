# TASK-001 — Esperas con plazo propio, una comprobación a la vez y opciones desconocidas rechazadas

- **Defecto:** BUG-001
- **Track:** T1
- **Estado:** Ready
- **Agente:** programmer
- **Nivel de modelo:** estándar
- **Datos que ve el rol:** solo código
- **Depende de:** none
- **Riesgo:** Medio (concurrencia y cancelación)
- **Ciclos FAIL acumulados:** 1 / 3

## Objetivo y resultado esperado
AC-01, AC-02 y AC-03 quedan en verde y la regresión de EN-001 no cambia.

## Alcance
`BaseDeDatos` (`comprobar` y `conexiones`) y la lectura de `DATABASE_URL`.

## Fuera de alcance
- El plazo de 4 s, el tamaño del pool y su `acquire_timeout`.
- `salud.rs`, las rutas, `aplicacion.rs` (salvo su módulo de pruebas), los mensajes de la API y las variables `PG*`.
- `tests/acceptance/`, `specs/`, `ci/`.

## Criterios que pone en verde
Todos: es la única tarea, así que no lleva `.criteria`.

## Restricciones y permisos
Dependencia autorizada: `url` 2, declarada en `[workspace.dependencies]` y usada por `servidor`. Ya está en `Cargo.lock` como dependencia de `sqlx`: no entra código nuevo ni cambia ninguna versión. El PR necesita la etiqueta `aes:deps-approved`; el guard mostrará `PENDING`, y eso no es un BLOCKED.

## Nota de diseño

### Piezas
| Pieza | Nueva | Responsabilidad |
|---|---|---|
| `base_de_datos.rs` · campo `ultima_lista: Arc<tokio::sync::Mutex<Option<Instant>>>` | Sí | El turno para comprobar, y cuándo empezó la última comprobación que salió bien |
| `base_de_datos.rs` · `comprobar` | Cambia | Contestar dentro del plazo: esperar el turno, y comprobar solo si nadie lo hizo después de esta llamada |
| `base_de_datos.rs` · función privada `revisar(&self) -> Result<(), ErrorBase>` | Sí | Lo que hoy hace el bloque `comprobacion`: conectar, poner al día y cerrar. Sin plazo propio |
| `base_de_datos.rs` · `conexiones` | Cambia | Si la base nunca estuvo al día, `comprobar`; después, entregar el pool |
| `configuracion.rs` · función privada que dice si el cliente conoce una opción por su nombre | Sí | La lista de nombres de `plan.md` |
| `configuracion.rs` · `Configuracion::desde` | Cambia | Además del esquema, exige que todas las opciones sean conocidas |

### Patrón (nivel 2)
Ninguno. Un `Mutex` de Tokio (atiende en orden de llegada) basta como turno.

### Cómo funciona `comprobar`
1. Anota `llegada` (`tokio::time::Instant::now()`) **antes** de esperar nada.
2. Todo lo demás va dentro de un `tokio::time::timeout(self.plazo, …)`: la espera del turno y la comprobación. Vencido, `ErrorBase::Plazo`.
3. Con el turno en la mano: si `ultima_lista` es **estrictamente posterior** a `llegada`, contesta `Ok` sin tocar la base. Esa comprobación empezó después de la pregunta, así que describe la base igual que una propia.
4. Si no, empieza una comprobación **independiente de quien la pidió** (D-09): una tarea de Tokio (`tokio::spawn`) que se queda con el turno. Anota `inicio`, corre `revisar` con un límite propio de **la mitad del plazo** (D-08), guarda `inicio` solo si salió bien y suelta el turno al terminar. Vencido su límite, el error es `ErrorBase::Plazo` con ese medio plazo, sin reintentar.
5. Quien la empezó espera el resultado de la tarea dentro de su propio plazo. Si vence o se cancela, la tarea sigue.

Para que la tarea se quede con el turno, el `Mutex` va en un `Arc` y se toma con `lock_owned`; `revisar` recibe las opciones y el límite en vez de `&self`. Si la tarea entra en pánico, su `JoinError` es una variante nueva de `ErrorBase`.

Por qué se cumple la invariante 5: cuando llega una pregunta con la base ya sana, la comprobación en curso acaba en medio plazo como mucho. La siguiente empieza enseguida, después de esa llegada, con medio plazo entero para ella, sea quien sea quien tomó el turno. Su éxito sirve a todos los que esperaban. Si la comprobación dependiera de quien la empezó, el turno caería siempre en quien más lleva esperando, al que casi no le queda plazo, y con preguntas continuas ninguna terminaría.

Consecuencias que hay que conservar:
- **Solo se comparte el éxito.** Quien esperaba detrás de un fallo comprueba por su cuenta con el plazo que le queda.
- **Se guarda el inicio, nunca el final:** con el final, una pregunta hecha a mitad de una comprobación heredaría un "listo" anterior a ella.
- **Cancelar no deja nada roto:** al soltar el futuro (plazo vencido o cliente que cuelga), quien esperaba deja la cola, y una comprobación ya empezada termina por su cuenta y suelta el turno.
- Cien preguntas a la vez cuestan una o dos comprobaciones.

### La conexión que se abandona
Si el plazo vence mientras PostgreSQL espera un bloqueo, el cliente suelta el socket, pero la sesión del servidor sigue abierta hasta que el bloqueo termina, y cada pregunta siguiente dejaría otra. Por eso `revisar` conecta con `statement_timeout` igual al límite del intento (medio plazo), en milisegundos (`PgConnectOptions::options([("statement_timeout", …)])`): el servidor la suelta también. Solo en la conexión de la comprobación, nunca en el pool. Un límite de menos de 1 ms daría 0, que en PostgreSQL significa "sin límite": usa 1 como mínimo.

### `conexiones`
`al_dia` deja de ser un `OnceCell` que hace esperar en fila: pasa a ser una marca sin espera (`std::sync::OnceLock<()>` o `AtomicBool`). Si no está puesta, llama a `comprobar` y la pone si salió bien. El plazo es el de `comprobar`: no se añade otro.

### `DATABASE_URL`
- Se descompone una sola vez con `url::Url` y esa misma `Url` pasa a `PgConnectOptions::from_url` (trait `ConnectOptions`). La comprobación del esquema se mantiene como está.
- Las opciones se leen con `query_pairs()`, que separa y decodifica como el cliente. Se comparan los nombres exactos, con mayúsculas; `options[<nombre>]` exige empezar por `options[` y terminar en `]`.
- Se rechaza **antes** de llamar a `from_url`: así el cliente nunca escribe el valor de la opción en el registro.
- El error es `Invalida("DATABASE_URL", …)`. Su texto pasa a decir que se espera una URL de esquema postgres o postgresql, sin opciones desconocidas (sin escribir `postgres://`, que puede ser un trozo del valor). No nombra la opción (D-04).
- En `main.rs` solo cambia el comentario de `main`, que hoy explica el orden por ese aviso del cliente: el orden se conserva, para que nada de una configuración inválida llegue a los registros.

### Lo que no se hace
- No hay respuesta guardada por un tiempo ("listo hace menos de 1 s"): daría un falso listo.
- No hay semáforo ni número de comprobaciones configurable: es una.
- No hay canal, tarea permanente que vigile la base ni resultado de error compartido. La única tarea es la de cada comprobación, que acaba en medio plazo como mucho.
- No se añade un tipo para la URL ni para las opciones.
- La lista de opciones no se lee del código de `sqlx`: una prueba avisa si cambia.

## Estados que introduce
| Estado | Lo crea | Lo limpia |
|---|---|---|
| Turno ocupado | Una comprobación en curso | Su fin o su medio plazo |
| Última comprobación buena | Un éxito de `revisar` | Nada; solo vale para quien llegó antes de que empezara |

## Pruebas técnicas que pide la nota
Sin esperar tiempo real: el oyente mudo que ya existe, con el reloj en pausa (`start_paused = true`, como en `main.rs`). El oyente mudo pasa a ser un ayudante compartido por las pruebas del archivo.

| Pieza | Casos |
|---|---|
| Plazos | Muchas llamadas a la vez, mezclando `comprobar` y `conexiones`: la que tiene el turno vence a medio plazo y ninguna pasa de su plazo. Otra que llega más tarde tampoco pasa del suyo |
| Conexión muerta | Una comprobación se atasca en una conexión que nunca contesta; la base queda sana para las conexiones nuevas y **justo después** llega otra pregunta: recibe `Ok` dentro de su plazo, con la primera conexión todavía abierta y muda |
| Cancelación | Con la base muda, se cancela quien empezó la comprobación: ninguna de las que esperan pasa de su plazo, y con la base de vuelta la siguiente da `Ok` |
| Recuperación con carga | Varias comprobaciones atascadas seguidas dejan el turno a quien está a punto de vencer. Con la base ya sana, pero más lenta que lo que le queda a esa llamada, esta vence y la comprobación sigue: quien esperaba detrás recibe `Ok` de ella, sin abrir otra conexión |
| Mínimo del límite | Con un plazo menor de 2 ms, el servidor recibe `statement_timeout=1`, no 0 |
| Fases | La base deja pasar los primeros mensajes y luego enmudece, también con la puesta al día ya empezada, y también después de haber estado sana (y al volver, la siguiente da `Ok`): ninguna llamada a la vez pasa de su plazo, que no se reinicia |
| Por HTTP | Con la base muda, varias `GET /api/ready` a la vez dan 503 en su plazo, y `GET /api/health` da 200 mientras tanto |
| Una a la vez | Base real y vacía, 50 `comprobar` simultáneas: todas `Ok` y la base al día; las sesiones que PostgreSQL llegó a abrir son muchas menos que 50 (una secuencia o `pg_stat_database.sessions`, no un muestreo) |
| Sin "listo" heredado | Contra un modelo simple: secuencias generadas de "llega una pregunta", "la base cae", "la base vuelve" y "termina la comprobación en curso"; ninguna pregunta recibe un "listo" de una comprobación que empezó antes que ella. Toda espera de la prueba tiene un límite, para que un "listo" heredado la haga fallar y no colgarse. Caso mínimo como prueba fija: A con la comprobación retenida, cae la base, llega B, se suelta A; B falla |
| Sesión abandonada | Una transacción retiene `_sqlx_migrations` en modo exclusivo; varias `comprobar` con un plazo corto vencen, y las sesiones de la base bajan hasta quedar solo la que retiene, sin soltar el bloqueo |
| `conexiones` | La prueba que ya existe sigue igual |
| Opciones | Propiedad con oráculo independiente: para nombres generados (los conocidos, sus vecinos y texto cualquiera, codificados o no), `desde` acepta exactamente cuando el cliente no escribe su aviso "ignoring unrecognized connect parameter", capturado con un `tracing` de prueba. Aparte, `options[x` sin cerrar y `options[a]b`: el cliente los ignora **sin** aviso, y aquí se rechazan. Una opción desconocida antes, después y entre conocidas; sin valor; `a%26sslmod%3Dx` como valor de una conocida se acepta |
| Mensaje | La propiedad `ningun_mensaje_contiene_el_valor` incluye URLs con opciones |

Si una de estas pruebas no se puede forzar sin esperar tiempo real, dilo en el informe en vez de escribirla floja.

## Pruebas de regresión afectadas
| Prueba | ¿Cambia? | Por qué |
|---|---|---|
| `una_base_muda_vence_el_plazo_sin_agotar_el_pool` | Puede | Pasa a usar el ayudante del oyente mudo; lo que comprueba no cambia |
| `ningun_mensaje_contiene_el_valor` | Sí | Se amplía |
| El resto de `servidor` y `EN-001.spec.ts` | No | El contrato no cambia |

## Seguridad
Toca una configuración con clave: el informe lleva la sección "Revisión de seguridad" (`aes-security-review`).

## Comandos exactos de validación
```
bash ci/postgres.sh
cargo test -p servidor
bash ci/run-verify.sh green . specs/BUG-001/BUG-001-AC-01.verify
bash .claude/scripts/aes-lock.sh servers -- npm --prefix tests/acceptance test -- --grep "@(BUG|EN)-001(?![\w-])"
bash ci/validate.sh
```

## Presupuesto
- **Producción:** 85 (base de datos 50, configuración 33, `Cargo` 2)
- **Pruebas:** 720

## Plan de commits
1. `fix(BUG-001): cada espera por la base tiene su propio plazo y se comprueba una vez` — AC-01 y AC-02, con sus pruebas
2. `fix(BUG-001): una opción desconocida en DATABASE_URL impide arrancar` — AC-03, con sus pruebas

Cada commit compila y pasa sus pruebas.

## Condición de terminado
Los comandos de validación en verde, y el informe con su salida y la revisión de seguridad.
