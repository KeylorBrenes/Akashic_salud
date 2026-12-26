# TASK-001 — El servicio corre, responde y se recupera de una caída de su base

- **Historia:** EN-001
- **Track:** T2
- **Estado:** Ready
- **Agente:** programmer
- **Nivel de modelo:** estándar
- **Datos que ve el rol:** solo código
- **Depende de:** none
- **Riesgo:** Medio
- **Ciclos FAIL acumulados:** 0 / 3

## Objetivo y resultado esperado
El binario `servidor` cumple el contrato de `plan.md` y AC-01 a AC-08 quedan en verde.

## Alcance
El workspace de Cargo con sus tres paquetes, la configuración del formato y del linter, el arranque del servicio, la conexión con PostgreSQL y las tres consultas.

## Fuera de alcance
- Tablas, migraciones con contenido, token, CORS, límites de peticiones y rutas bajo `/v1`.
- Módulos vacíos para otros carriles, interfaces `Recolector` y `Traductor`, fechas, métricas e historial.
- `Dockerfile` y `compose.yaml`.
- `tests/acceptance/`, `ci/` y `.github/`.

## Criterios que pone en verde
Todos: es la única tarea del ítem, así que no lleva `.criteria`.

## Contexto técnico
ADR-001, `docs/architecture.md` ("Carriles", "Interfaces") y el contrato de `plan.md`.

## Superficie de cambio
`specs/EN-001/TASK-001.scope`.

## Restricciones y permisos
Dependencias autorizadas, declaradas en `[workspace.dependencies]`:
- **Se usan:** `axum` 0.8, `tokio` 1, `serde` 1, `serde_json` 1, `utoipa` 6, `utoipa-axum` 0.3, `sqlx` 0.9 (sin las features por defecto; PostgreSQL, Tokio, `macros`, `migrate` y `chrono`; sin TLS, porque la base está en la misma máquina), `thiserror` 2, `tracing` 0.1 y `tracing-subscriber` 0.3 (`json`, `env-filter`). Para pruebas: `tower` 0.5 (`util`) y `proptest` 1.
- **Solo se declaran, sin que ningún paquete las use (D-06):** `chrono` 0.4, `chrono-tz` 0.10 y `csv` 1.

El PR necesita la etiqueta `aes:deps-approved`; el guard mostrará `PENDING`, y eso no es un BLOCKED.

## Nota de diseño

### Piezas (todas nuevas)
| Pieza | Responsabilidad |
|---|---|
| `Cargo.toml`, `rust-toolchain.toml` (1.100.1 con clippy y rustfmt) | Workspace, edición 2024, versiones comunes y lints: `clippy::unwrap_used = "deny"` en `[workspace.lints]`, que cada paquete hereda |
| `clippy.toml` | `allow-unwrap-in-tests = true` |
| `dominio/clippy.toml` | `allow-unwrap-in-tests = true` y `disallowed-methods`: `std::time::SystemTime::now`, `std::time::Instant::now`, `chrono::Utc::now` y `chrono::Local::now`. Las de `chrono` llevan `allow-invalid = true` mientras `dominio` no use esa biblioteca |
| `rustfmt.toml` (`max_width = 100`, `newline_style = "Unix"`, `reorder_modules = false`), `.editorconfig` | Formato |
| `.gitignore` | Añade `/target/`; conserva lo que hay |
| `.cargo/config.toml` | `[env]` para compilar y probar con cargo: `SQLX_OFFLINE = "true"` y `DATABASE_URL = "postgres://salud:salud@127.0.0.1:55433/postgres"`, la base de pruebas de `ci/postgres.sh` |
| `migrations/README.md` | Cómo se crea una migración: `sqlx migrate add <carril>_<qué>`, con fecha y hora |
| `dominio/src/lib.rs`, `fuentes/src/lib.rs` | Solo el comentario `//!` que dice qué contiene el paquete. `fuentes` depende de `dominio`; `servidor`, de los dos |
| `servidor/build.rs` | `cargo:rerun-if-changed=../migrations` |
| `servidor/src/lib.rs` | Declara los módulos, una línea por sección |
| `servidor/src/rutas.rs` · `rutas() -> OpenApiRouter<Arc<Estado>>` | Suma las rutas de cada carril, una línea `.merge(<carril>::rutas())` por carril |
| `servidor/src/base/mod.rs` · `Estado`, `rutas()` | Lo que comparten las rutas (la base y la versión) y las rutas del carril `base` |
| `servidor/src/base/aplicacion.rs` · `aplicacion(estado) -> Router` | Convierte `rutas()` en el `Router` final: publica `/api/openapi.json`, y pone el 404 y el 405 |
| `servidor/src/base/configuracion.rs` · `Configuracion::desde(buscar: impl Fn(&str) -> Option<String>)` | Leer y validar la configuración, sin tocar `std::env` |
| `servidor/src/base/problema.rs` · `Problema` | El error de la API: tipo serializable, `IntoResponse` y `ToSchema`, con un constructor por error de este contrato |
| `servidor/src/base/base_de_datos.rs` · `BaseDeDatos`, `ErrorBase` | Conexión, migraciones y comprobación de la base |
| `servidor/src/base/salud.rs` | Las consultas de vivo y listo |
| `servidor/src/main.rs` | Entrada y salida: registros, variables de entorno, señales, puerto y código de salida |

### Patrón (nivel 2)
- **`OpenApiRouter` de `utoipa-axum`.** Razón presente: unos 45 carriles suman rutas, y así la ruta y su descripción entran juntas, sin una lista central que choque entre historias.
- Para el resto, ninguno: funciones y tipos directos.

### Nivel 1 donde no es obvio
- **`BaseDeDatos`** guarda las opciones de conexión, el plazo, un `PgPool` creado con `connect_lazy_with` (nunca falla al crearse) y un `tokio::sync::OnceCell<()>` para el pool.
  - `comprobar(&self) -> Result<(), ErrorBase>`: abre **una conexión propia, nunca del pool**, corre `sqlx::migrate!` sobre ella y la cierra, todo dentro del plazo. No recuerda nada entre llamadas. Correr las migraciones ya aplicadas es barato, y así una base recreada vacía se pone al día. Con conexión propia, una red colgada no agota el pool, y vencido el plazo se suelta el socket.
  - `conexiones(&self) -> Result<&PgPool, ErrorBase>`: la única puerta a los datos para todos los carriles. La primera vez llama a `comprobar` (`get_or_try_init`) y después entrega el pool; si falla, la siguiente llamada lo intenta otra vez. Existe desde ahora porque varias historias de la segunda ola la usan a la vez (`docs/architecture.md`, regla 4).
  - El plazo es de 4 s y llega por el constructor, para que las pruebas usen milisegundos. El `acquire_timeout` del pool usa el mismo.
  - Límite conocido: una migración que tarde más de 4 s no termina. La historia que traiga una así cambia este diseño.
  - El pool admite 10 conexiones como máximo: el PostgreSQL del servidor tendrá 15.
- **Causa del error:** va al registro (`tracing::warn!(%error, …)`), nunca al cuerpo. `Display` de `ErrorBase` incluye la causa. La clave no aparece en ninguno de los dos.
- **Configuración:** `ErrorConfiguracion` nombra la variable y no guarda la causa ni el valor. El esquema de `DATABASE_URL` se comprueba aparte, porque `PgConnectOptions` no lo rechaza. `main` lee con `var_os` y `to_string_lossy`, para que una variable que no es UTF-8 resulte inválida y no "ausente".
- **Arranque:** se registran las señales antes de abrir el puerto; se abre el puerto; se lanza una primera `comprobar` en segundo plano, que solo registra si falla; y se atiende. Una base colgada no retrasa el puerto.
- **Cierre:** `with_graceful_shutdown`. Una conexión abierta que no pide nada no puede impedir el cierre: si al probarlo lo impide, el servicio espera 10 s como máximo desde la señal y sale con 0.
- **Versión:** `env!("CARGO_PKG_VERSION")` de `servidor`, puesta por `main` en `Estado`.
- **Registros:** nivel `info` si `RUST_LOG` no dice otra cosa.

### Lo que no se hace
- No hay trait sobre la base ni repositorio genérico: una sola base.
- No hay temporizador que vigile la base: se comprueba en cada pregunta.
- No hay caché de "listo", por corta que sea, ni consultas `query!` todavía: `.sqlx/` llega con la primera.
- No hay extractor de JSON ni errores de validación: ninguna ruta recibe un cuerpo todavía.
- `Problema` no lleva campos opcionales.
- No hay banderas de línea de comandos ni archivo de configuración.
- No se escriben ayudantes de prueba para levantar PostgreSQL: lo hace `ci/postgres.sh`, y `#[sqlx::test]` crea la base de cada prueba.

### Bordes de la API
| Ruta o prefijo | Método no permitido | Ruta desconocida y barra final | Cuerpo | Qué lo cubre |
|---|---|---|---|---|
| `/api/health`, `/api/ready`, `/api/openapi.json` | 405 con `Allow` | — | Problem Details | `method_not_allowed_fallback`, puesto después de sumar todas las rutas |
| Todo lo demás (`/`, `/api`, `/api/health/`, `/v1/x`) | 404 | 404 | Problem Details | `fallback` |

### Seguridad
La tarea toca configuración con una clave: el informe lleva la sección "Revisión de seguridad" (`aes-security-review`).

## Estados que introduce
| Estado | Lo crea | Lo limpia |
|---|---|---|
| No listo | La base no responde o sus migraciones fallan | La siguiente pregunta en la que responde |
| Pool entregado | El primer éxito de `conexiones` | Nada, hasta reiniciar |

## Comandos exactos de validación
```
bash ci/postgres.sh
cargo test -p servidor
bash .claude/scripts/aes-lock.sh servers -- npm --prefix tests/acceptance test -- --grep "@EN-001(?![\w-])"
bash ci/validate.sh
```

## Pruebas de regresión afectadas
Ninguna: no hay pruebas anteriores.

## Pruebas técnicas que pide la nota
| Pieza | Casos |
|---|---|
| `Configuracion` | Valores por defecto; URL ausente, vacía, con otro esquema y mal formada; dirección vacía, sin puerto y con un nombre en vez de IP. Propiedades con `proptest`: la dirección se acepta exactamente cuando `SocketAddr` la acepta; ningún mensaje de error contiene el valor (para valores de 8 caracteres o más) |
| `BaseDeDatos` | `#[sqlx::test(migrations = false)]`: comprueba, y aplica las migraciones una vez con dos llamadas a la vez; secuencias de caída y vuelta de la base propia comparadas con un booleano; la base recreada vacía vuelve a tener sus migraciones; un servidor TCP que acepta y nunca contesta vence el plazo, también tras más llamadas que conexiones tiene el pool; `conexiones` falla sin base y funciona cuando aparece; la causa se muestra sin la clave |
| `aplicacion` | 404, 405 y `Allow` en las tres rutas; el documento OpenAPI contiene exactamente las rutas que se sirven, salvo la propia; la versión es la del paquete |
| `main` | Puerto ocupado: código 1; una conexión abierta sin petición no impide el cierre |

## Presupuesto
- **Producción:** 290 (configuración 45, base de datos 60, problema 40, consultas 40, aplicación y rutas 40, `main` 60)
- **Pruebas:** 280

## Plan de commits
1. `chore(EN-001): workspace, formato y reglas del linter` — los tres paquetes compilan
2. `feat(EN-001): configuración validada al arrancar` — y sus pruebas
3. `feat(EN-001): vivo, descripción de la API y errores uniformes` — y sus pruebas
4. `feat(EN-001): listo, con migraciones y recuperación de la base` — y sus pruebas
5. `feat(EN-001): cierre limpio y puerto ocupado` — y sus pruebas

Cada commit compila y pasa sus pruebas.

## Condición de terminado
Los comandos de validación en verde, y el informe con su salida y la revisión de seguridad.
