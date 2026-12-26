# Plan técnico — EN-001

- **Historia:** [EN-001](EN-001.md)
- **Contorno estructural usado:** ninguno; el repositorio no tiene código todavía (`9e1cf1f`)

## Contrato de interfaz

### Proceso
| Tema | Definición |
|---|---|
| Binario | `servidor` (`target/debug/servidor`, o `$CARGO_TARGET_DIR/debug/servidor`). Sin argumentos |
| `SALUD_BIND` | Dirección IP y puerto. Opcional; por defecto `127.0.0.1:5090` |
| `DATABASE_URL` | URL de PostgreSQL. Obligatoria |
| Configuración ausente o inválida | Termina con código **2** sin abrir el puerto. En stderr, un mensaje en español que contiene el nombre de la variable y **nunca** su valor ni parte de él. Una variable vacía es inválida. `DATABASE_URL` es válida si es una URL `postgres://` o `postgresql://` que el cliente de PostgreSQL acepta |
| Base inalcanzable al arrancar | No es un error de configuración: arranca igual |
| Puerto ocupado | Termina con código **1** y un mensaje en stderr |
| SIGTERM o Ctrl-C | Deja de aceptar conexiones, termina las peticiones en curso y sale con código **0**, con o sin base |
| Registros | JSON, una línea por evento, en stdout. Nunca la clave de la base |

### API
| Petición | Respuesta |
|---|---|
| `GET /api/health` | 200 `application/json` `{"status":"ok","version":"<semver>"}`. No toca la base |
| `GET /api/ready` | 200 `application/json` `{"status":"ready"}` si, **en ese momento**, la base responde y tiene las migraciones aplicadas; si le faltan (base nueva o recreada vacía), las aplica antes de contestar. Si no puede, 503 Problem Details: `type` `https://akashic.local/problems/database-unavailable`, `title` `Base de datos no disponible`, `status` 503, `detail` `El servicio no puede usar su base de datos.`. Responde en 5 s o menos |
| `GET /api/openapi.json` | 200 `application/json`, OpenAPI 3.x (`openapi` cumple `^3\.\d+\.\d+$`), con `paths["/api/health"].get` y `paths["/api/ready"].get` |
| Ruta inexistente, también con barra final (`/api/health/`) y bajo `/v1/` | 404 Problem Details: `type` `about:blank`, `title` `No encontrado`, `status` 404, `detail` `La ruta no existe.` |
| Método no admitido en una ruta que existe (`POST /api/health`) | 405 Problem Details: `type` `about:blank`, `title` `Método no permitido`, `status` 405, `detail` `La ruta no admite este método.`; cabecera `Allow` que incluye `GET` |

Todo Problem Details lleva `Content-Type: application/problem+json`. Ninguna respuesta incluye la causa interna, la URL de la base ni la clave. No se pide token; uno enviado se ignora (EN-013).

### Base de pruebas
- `bash ci/postgres.sh` (rama `spec/EN-001-ci`) deja corriendo el contenedor `akashic-salud-postgres` en `127.0.0.1:55433`, usuario y clave `salud`, y vuelve cuando acepta conexiones. Se puede llamar a la vez desde varios procesos. Nadie lo detiene al terminar.
- Cada prueba crea su base con un nombre único y la borra. "La base no está disponible" se provoca con una base que no existe todavía (AC-03), o con `ALTER DATABASE … ALLOW_CONNECTIONS false` y `pg_terminate_backend` sobre la base propia (AC-04), nunca deteniendo el contenedor.

### Suite de aceptación (`tests/acceptance/`)
- Playwright Test, solo `request`, sin navegadores; `fullyParallel`; `expect.timeout` lee `AES_EXPECT_TIMEOUT`.
- Dependencias: `@playwright/test`, `@types/node`, `pg`, `@types/pg`, `prettier` y `typescript`, con `package-lock.json`. `npx prettier --check .` y `npx tsc --noEmit` pasan. Ancho 100 y comillas simples.
- Archivos: `tests/acceptance/base/EN-001.spec.ts` (carril `base`) y ayudantes compartidos en `tests/acceptance/support/`: arrancar el binario ya construido, crear y borrar la base, consultar la API y comprobar un Problem Details. Los usarán todas las historias.
- El puerto de cada worker es `AES_PORT_5090` (5090 por defecto) más 1 más su índice paralelo.
- El cliente de la API manda siempre `Authorization: Bearer <token de prueba>`, para que EN-013 no cambie las demás pruebas.
- `globalSetup` llama a `ci/postgres.sh` solo si el binario existe. Sin binario, cada prueba falla con "Compila primero: cargo build --workspace".
- `tests/acceptance/.gitignore`: `node_modules/`, `test-results/` y `playwright-report/`.

## Rebanada vertical
Workspace con los tres paquetes, el arranque del servidor, la conexión con PostgreSQL, el mecanismo de migraciones sin tablas y tres consultas. `dominio` y `fuentes` existen, con su dirección de dependencias, y no tienen contenido hasta EN-005 y EN-006.

## Tareas
| ID | Resultado | Criterios que pone en verde | Depende de | Presupuesto de producción | Superficie | Agente |
|---|---|---|---|---|---|---|
| TASK-001 | El servicio corre, responde y se recupera de una caída de su base | AC-01 a AC-08 | none | 290 | `TASK-001.scope` | programmer |

**Cambios del arnés:** ningún criterio los comprueba. Van en `spec/EN-001-ci`, antes de TASK-001.

| Criterio | Archivos del arnés | PR |
|---|---|---|
| Ninguno | `ci/postgres.sh`, `ci/stack.sh` (levanta la base antes de las pruebas), `ci/manual-server.mjs` y `.claude/aes.env` (demo con su propia base) | `spec/EN-001-ci` |
| Ninguno | `.github/workflows/aes.yml`: sin navegadores, y `Cargo.toml` como señal de que ya hay código | Lo sube el dueño: la app de los agentes no tiene permiso sobre workflows |

## Riesgos técnicos y preguntas abiertas
- Ninguna pregunta abierta.

## Riesgo y comprobaciones independientes (05 §3.1)
- **Señales:** `code`, `state` (listo, no listo, recuperado) y `validation` (configuración). Riesgo alto por `state`.
- **Invariantes:**
  1. "Vivo" no depende de la base, en ningún estado.
  2. "Listo" describe la base en el momento de la pregunta: ninguna respuesta anterior lo cambia. Modelo de referencia: un booleano, "la base acepta conexiones y escrituras ahora".
  3. Una configuración se acepta exactamente cuando la dirección es un `SocketAddr` y la URL la acepta el cliente de PostgreSQL. Oráculo: esos dos analizadores.
  4. Ningún mensaje contiene el valor de la configuración.
- **Dominio generado:** textos arbitrarios para `SALUD_BIND` y `DATABASE_URL`; direcciones válidas arbitrarias; secuencias de caída y vuelta de la base.
- **Contraejemplo mínimo:** guardar "listo" tras el primer éxito pasa AC-02 y AC-03, y falla AC-04. Guardar "migraciones aplicadas" pasa además la caída y vuelta, y falla si la base se recrea vacía (pasada de reto).
- **Frontera de datos (P3):** no aplica. EN-001 no analiza archivos ni cuerpos de petición.
- **Pasadas independientes:** en [cases.md](cases.md), 28 casos sin disputas. QA decide cuáles van a aceptación; la nota de TASK-001 cubre los técnicos.

## Por consolidar al cierre
- Catálogo de diseño: vivo y listo, forma de los errores, cómo suma sus rutas un carril, acceso a la base, pruebas con base real.
- ADR: ADR-001 pasa a Aceptado (lo aprobó el PR de la incepción).
