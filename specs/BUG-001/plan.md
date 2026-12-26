# Plan técnico — BUG-001

- **Ítem:** [BUG-001](BUG-001.md)
- **Contorno usado:** `servidor/src/base/` en f5a0c37

## Contrato de interfaz
| Tipo | Definición |
|---|---|
| Biblioteca | `servidor::base::base_de_datos::BaseDeDatos::nueva(PgConnectOptions, Duration) -> BaseDeDatos`, `conexiones(&self) -> Result<&PgPool, ErrorBase>`, `comprobar(&self) -> Result<(), ErrorBase>`. Firmas sin cambios. Cada llamada contesta en `plazo` o menos desde que se hizo; vencido, el error es `ErrorBase::Plazo` |
| API | `GET /api/ready` sin cambios: 200 `{"status":"ready"}`, 503 Problem Details, en 5 s o menos |
| Proceso | `DATABASE_URL` con una opción que el cliente ignora: código 2, stderr nombra `DATABASE_URL`, y ni stdout ni stderr muestran trozos del valor |

Opciones conocidas (sqlx-postgres 0.9.1, `options/parse.rs`): `sslmode`, `ssl-mode`, `sslrootcert`, `ssl-root-cert`, `ssl-ca`, `sslcert`, `ssl-cert`, `sslkey`, `ssl-key`, `statement-cache-capacity`, `host`, `hostaddr`, `port`, `dbname`, `user`, `password`, `application_name`, `options` y `options[<nombre>]`. Distinguen mayúsculas. Los nombres se comparan ya decodificados (`options%5Bsearch_path%5D` es conocida).

## Cómo se comprueba AC-01
Ninguna ruta usa `conexiones` todavía, así que no hay borde HTTP. `BUG-001-AC-01.verify` crea en una carpeta temporal un paquete mínimo que depende de `servidor` por ruta, reutiliza `target/` y `Cargo.lock` del repositorio, corre sin red, abre un oyente TCP mudo y mide cinco llamadas simultáneas. Tiene que fallar por el tiempo medido, no por compilar.

## Tareas
| ID | Resultado | Criterios | Depende de | Producción | Superficie | Agente |
|---|---|---|---|---|---|---|
| TASK-001 | Esperas con plazo propio, una comprobación a la vez y opciones desconocidas rechazadas | todos | none | 70 | `TASK-001.scope` | programmer |

## Riesgo y comprobaciones independientes (05 §3.1)
- Señales: `state` (concurrencia, cancelación) y `validation`. Riesgo alto: lleva reto independiente.
- **Invariante 1:** toda llamada contesta en `plazo` o menos desde que se hizo, con cualquier número de llamadas y aunque otra se cancele.
- **Invariante 2:** un "listo" viene de una comprobación que empezó después de la pregunta. Contraejemplo: la base cae mientras una comprobación termina; quien pregunta después no puede heredar ese "listo".
- **Invariante 3:** Salud tiene como mucho una comprobación abierta.
- **Invariante 5:** una pregunta hecha con la base ya sana recibe "listo", aunque otra comprobación siga atascada en una conexión muerta, siempre que comprobar una base sana tarde menos de medio plazo. Vale también con preguntas continuas y aunque quien empezó la comprobación venza o se cancele antes de que termine.
- **Invariante 4:** `DATABASE_URL` se acepta exactamente cuando el cliente no ignora ninguna opción. Oráculo independiente: el aviso que el propio cliente escribe en el registro, salvo los nombres que empiezan por `options[` y no terminan en `]`, que descarta sin avisar y se prueban aparte.
- Fuzzing P3: no aplica. No hay un analizador propio: la URL la descompone la biblioteca `url`, y solo se compara el nombre de cada opción.

## Para consolidar al cierre
- Catálogo: la comprobación compartida y el rechazo de opciones desconocidas.
