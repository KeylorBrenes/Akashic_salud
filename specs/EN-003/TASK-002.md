# TASK-002 — Guardar un archivo entero o nada, y volver a leerlo

- **Historia:** EN-003
- **Track:** T3
- **Estado:** Ready
- **Agente:** programmer
- **Nivel de modelo:** estándar
- **Datos que ve el rol:** solo código
- **Depende de:** TASK-001
- **Prueba exigida:** data
- **Riesgo:** Alto
- **Ciclos FAIL acumulados:** 0 / 3

## Objetivo y resultado esperado
`servidor::lecturas` cumple el contrato de `plan.md`, y AC-01 a AC-06 quedan en verde.

## Alcance
La primera migración, `guardar`, `guardadas` y la conexión de la prueba de QA.

## Fuera de alcance
- Rutas de la API, `rutas.rs` y `main.rs`: nadie lo llama hasta US-134.
- Cambiar la regla de `dominio::lecturas` o algo de `servidor::base`.
- Sueño (EN-004), original y reproceso (EN-002), prioridad entre relojes (US-089).

## Criterios que pone en verde
Todos: es la última tarea del ítem.

## Contexto técnico
`plan.md`, la nota de TASK-001 y `docs/design-catalog.md` (`conexiones()` es la única puerta a los datos; consultas `query!`).

## Superficie de cambio
`specs/EN-003/TASK-002.scope`.

## Restricciones y permisos
- `servidor/Cargo.toml`: `chrono.workspace = true` en `[dependencies]` y el `[[test]]`. `Cargo.lock` cambia solo por eso. Ninguna versión nueva.
- `cargo sqlx` 0.9.1 ya está instalado. Tras escribir las consultas: `bash ci/postgres.sh`, se crea una base temporal con la migración aplicada, y con su `DATABASE_URL` y `SQLX_OFFLINE=false`, `cargo sqlx prepare --workspace`. Al terminar, la base temporal se borra. `.sqlx/` va a git.

## Nota de diseño

### Piezas
| Pieza | Nueva | Responsabilidad |
|---|---|---|
| `migrations/<fecha y hora>_lecturas_tabla.sql` | sí | La tabla `lecturas`, sus reglas y su índice |
| `servidor/src/lib.rs` | existe | Una línea: `pub mod lecturas;` |
| `servidor/src/lecturas/mod.rs` | sí | `Guardada`, `Origen`, `ErrorLecturas` y lo que se reexporta |
| `servidor/src/lecturas/fila.rs` | sí | Pasa un `Registro` a columnas y de vuelta |
| `servidor/src/lecturas/guardar.rs` | sí | La transacción que guarda un lote |
| `servidor/src/lecturas/leer.rs` | sí | `guardadas` |
| `servidor/Cargo.toml` | existe | `chrono` y `[[test]] name = "lecturas"`, `path = "../tests/acceptance/lecturas/lecturas.rs"` |

### La tabla
Columnas y valores de `campo`, los de `plan.md`. Instantes en `timestamptz`, desfases en `integer`, `valor` en `double precision` y el resto en `text`.
- `PRIMARY KEY (dispositivo, campo, momento)` e índice `(campo, momento)` para leer.
- `CHECK` de los valores de `campo` y de `tipo` (`caminata`, `carrera`, `ciclismo`, `otra`), y de `fin > momento`.
- `CHECK` de la forma: `pasos` lleva fin y valor; `actividad`, fin y tipo; el resto, solo valor. `fin` y `fin_desfase_s` van juntos.
- Un comentario SQL dice qué es `campo` y por qué cada cifra de una actividad tiene su fila.

### Patrón (nivel 2)
**Un turno para guardar**, con `pg_advisory_xact_lock` y una constante propia. Razón presente: la carga automática y la manual pueden coincidir (US-081, US-134), y la regla lee, decide y escribe. Con el turno, la regla vive solo en `dominio` y no hay bloqueos cruzados.

### Nivel 1 donde no es obvio
- **`guardar`, en este orden:** `registros(...)` (un `Rechazo` sale antes de tocar la base, como la variante del mismo nombre de `ErrorLecturas`) → lote vacío: ceros → `base.conexiones()` → `begin` → `SET LOCAL lock_timeout = '10s'` → turno → leer los previos con esas claves → `fusionar` → escribir → `commit`.
- **Quién espera:** otro `guardar`, hasta 10 s, y recibe `ErrorLecturas::Base`. El límite es una constante que `guardar` pasa a una función privada `guardar_con_espera(…, espera: Duration)`: así la prueba usa 100 ms. Si quien tiene el turno se cancela o pierde la conexión, la transacción se deshace y el turno se libera. `guardadas` nunca espera el turno.
- **Leer los previos** se hace **después** de tener el turno. Con un solo `SELECT` que cruza la tabla con `UNNEST` de las tres columnas de la clave.
- **Escribir** es un solo `INSERT … SELECT FROM UNNEST(…) ON CONFLICT (dispositivo, campo, momento) DO UPDATE`, sin condición: ya decidió `fusionar`. Sin registros que escribir, no se ejecuta.
- **Vía y archivo** salen del lote; `fecha_archivo`, del registro.
- **`fila.rs`** es el único que conoce los textos de `campo` y `tipo`. Un `match` sin `_` en cada sentido de ida; de vuelta, un texto desconocido, un desfase imposible, unos pasos que no son un entero de 32 bits, una forma imposible o un `DatoInvalido` son `Corrupta(<motivo fijo>)`.
- **`guardadas`:** pide las filas de los campos de la señal con `momento >= desde AND momento < hasta`, ordenadas por `momento`, `dispositivo COLLATE "C"` y `campo`. Una actividad se arma agrupando las filas de igual dispositivo y momento; una cifra sin su fila `actividad` es `Corrupta`. `desde` y `hasta` se comparan al microsegundo, truncados hacia el pasado.
- **La fecha del origen** se devuelve en UTC: la diferencia horaria de la fecha de un archivo no se guarda.
- **Errores:** `From<sqlx::Error>` pasa por `ErrorBase::Conexion`. El `Display` de `ErrorLecturas::Base` es un texto fijo, sin la causa: un mensaje de PostgreSQL puede citar un valor. La causa queda en `source()`. Ningún error se registra con `Debug`: el de PostgreSQL trae la fila que falló.
- El futuro de `guardar` y el de `guardadas` son `Send`: una ruta los va a llamar.

### Lo que no se hace
- No hay trait de repositorio ni tipos genéricos por señal (catálogo).
- No se escribe fila por fila ni se parte el lote: todo o nada.
- No se reintenta: repite quien llama.
- No hay `DELETE` en ninguna consulta.
- No se crea una tabla de archivos ni de dispositivos: es de EN-002.
- La prueba de QA no se copia ni se edita. Si no compila contra el contrato, es un BLOCKED.

### Pruebas que la tarea obliga a cambiar
Ninguna. Las de `base` que miran tablas comprueban que haya alguna, o que no cambien, y siguen valiendo con la primera migración.

### ¿Cambia el catálogo?
Sí, al cierre.

## Comandos exactos de validación
```
bash ci/postgres.sh
cargo test -p servidor lecturas
cargo test -p servidor --test lecturas
bash ci/run-verify.sh green origin/dev specs/EN-003/*.verify
bash ci/validate.sh
```

## Pruebas de regresión afectadas
| Archivo | ¿Cambia? | Por qué |
|---|---|---|
| `servidor/src/base/base_de_datos.rs` | No | Sus pruebas aplican las migraciones que haya |
| `tests/acceptance/base/*.spec.ts` | No | Comparan las tablas de antes y de después, sin nombrarlas |

## Pruebas técnicas que pide la nota
Lo que la prueba de QA no ve. Con `#[sqlx::test(migrations = false)]`.

| Pieza | Casos |
|---|---|
| `fila` | Ida y vuelta de cada campo y cada tipo (propiedad: un registro sale igual que entró, con desfases distintos en inicio y fin); cada motivo de `Corrupta` |
| La tabla | Rechaza cada forma imposible, un campo desconocido y un fin que no es posterior |
| `guardar` | Un disparador que falla en la última fila no deja nada; cancelada mientras escribe, no deja nada y el turno queda libre; dos a la vez con el mismo lote dejan una copia y el segundo cuenta todo repetido; con el turno tomado por otra sesión, espera (se ve en `pg_locks`, sin pausas) y sigue al soltarlo; con una espera de 100 ms y el turno tomado, `Base`, sin cambios, y al repetir con el turno libre se guarda |
| `guardar` | 8.000 lecturas en un lote, dos veces |
| Ambas | `Send`, comprobado al compilar |

## Presupuesto
- **Producción:** 280 (migración 35, `mod.rs` 40, `fila.rs` 95, `guardar.rs` 65, `leer.rs` 45)
- **Pruebas:** 320

## Plan de commits
1. `feat(EN-003): tabla de lecturas y su paso a columnas` — migración, `fila.rs`, `mod.rs`, `chrono` y sus pruebas
2. `feat(EN-003): guardar un lote entero o nada` — con `.sqlx/` y sus pruebas
3. `feat(EN-003): leer lo guardado` — con `.sqlx/` y sus pruebas
4. `test(EN-003): conecta la prueba de aceptación` — `[[test]]`

Cada commit compila y pasa sus pruebas.

## Condición de terminado
Los comandos de validación en verde, sin bases temporales olvidadas, y el informe con su salida.
