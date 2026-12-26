# Plan de pruebas de aceptación — EN-001

- **Versión de la historia:** 2026-12-26 (historia refinada)
- **Track:** T2
- **Preparado por:** QA
- **Estado:** Borrador

## Fuente contractual
[EN-001.md](EN-001.md) (AC-01 a AC-08, D-01 a D-06) y el contrato de interfaz de [plan.md](plan.md). No se leyó código de producción (no lo hay).

## Automatización y entorno
- Playwright Test, solo `request`. Suite: `tests/acceptance/base/EN-001.spec.ts` (30 pruebas).
- Ayudantes compartidos en `tests/acceptance/support/`: `servicio.ts` (arranca el binario), `base-de-datos.ts`, `relevo.ts` (relevo TCP que retiene bytes), `api.ts`, `binario.ts`, `setup.ts`.
- Comando: `npm --prefix tests/acceptance test -- --grep "@EN-001(?![\w-])"`. Necesita `cargo build --workspace` y `ci/postgres.sh`, que llega con `spec/EN-001-ci` (no está en `qa/EN-001`).
- Cada prueba usa su propia base y su propio rol (dueño de la base, sin superusuario), cuya clave es un centinela. Los borra al terminar. No usa esperas de reloj.
- No hay archivos `.verify`: los ocho criterios se comprueban con pruebas de aceptación.

## Escenarios
| Criterio | Pruebas | Qué añade cada una |
|---|---|---|
| AC-01 | 1 | Cuerpo exacto de vivo con versión semver; sin token, con el de prueba y con uno cualquiera |
| AC-02 | 2 | Listo y sigue listo tras reiniciar (y sin token); una base nueva de solo lectura no está lista hasta que deja escribir |
| AC-03 | 3 | Base inexistente que aparece (URL `postgresql://`); preguntas simultáneas; base que acepta la conexión y no contesta |
| AC-04 | 4 | Dos caídas y vueltas; caída sin preguntas de por medio; base recreada vacía; conexión viva que deja de contestar |
| AC-05 | 1 | OpenAPI 3 con `get` de vivo y listo, sin exigir token |
| AC-06 | 2 | 404 en rutas vecinas y con otros métodos; 405 con `Allow` en las tres rutas |
| AC-07 | 10 | Una por dato mal puesto; la configuración de base se valida antes de abrir el puerto |
| AC-08 | 7 | SIGTERM y SIGINT, con y sin base; conexión ociosa abierta; pregunta en curso, con la base que vuelve y con la base muda |

## Casos negativos y de borde
Cubiertos arriba. No hay criterios de autorización en EN-001 (EN-013); la seguridad comprobada es que ni la clave ni la URL salen en respuestas ni registros (AC-03, AC-04) y que la configuración mala no se repite (AC-07).

## Casos de las pasadas independientes (cases.md)
De los 28 casos se integran 25, varios compartiendo prueba. Quedan fuera:

| Caso | Motivo |
|---|---|
| AC-07: sin `SALUD_BIND` se usa `127.0.0.1:5090` | Prueba técnica: ocupa el puerto por defecto |
| AC-07: un `SALUD_BIND` válido decide dónde escucha | Redundante: todas las pruebas arrancan con `SALUD_BIND` y consultan ese puerto |
| AC-02: dos procesos que migran a la vez | Ningún criterio habla de dos instancias, y con cero migraciones no hay diferencia estable que observar. Queda para la nota técnica de TASK-001 |

Para las pruebas técnicas quedan además: textos y direcciones arbitrarios (propiedad de AC-07), secuencias arbitrarias de caída y vuelta, puerto ocupado (código 1) y formato JSON de los registros (contrato sin criterio).

## Caracterización y regresión
Ninguna: todo es comportamiento nuevo y no hay pruebas anteriores.

## Comprobación de la mecánica de las pruebas
El RED de abajo falla en el arnés (no hay binario), así que no ejercita las aserciones. Para descartar errores propios se corrió la suite, en una copia fuera del repositorio, contra un modelo de referencia desechable del contrato escrito en Node: 30 de 30, y 150 de 150 con `--repeat-each=5`. No prueba nada sobre Salud.

## Supuestos que necesitan decisión
| # | Supuesto | Visible / interno | Pruebas | Opción propuesta | Decisión (D-NN) |
|---|---|---|---|---|---|
| 1 | Una base nueva que no admite escrituras no está lista (invariante 2 del plan) | Interno | AC-02 (solo lectura) | Mantenerlo: no se puede poner al día | D-07 |
| 2 | El mecanismo de migraciones crea al menos una tabla (su registro) aun sin migraciones | Interno | AC-02, AC-04 (base recreada) | Mantenerlo: sin ella no se ve si se puso al día. No se fija su nombre | D-08 |
| 3 | Un Problem Details lleva exactamente `type`, `title`, `status` y `detail` | Interno | AC-03, AC-04, AC-06, AC-08 | Comparación exacta | D-08 |
| 4 | Salud funciona con un rol dueño de su base que no es superusuario | Interno | Todas las que usan base | Mantenerlo | D-08 |
| 5 | La clave no aparece en stdout ni stderr (lo dice el contrato, no un criterio) | Interno | AC-03, AC-04 | Comprobarlo dentro de esas pruebas | D-08 |
| 6 | Los puertos `5090 + 1 + índice` pueden chocar con los de Finanzas (`5080 + 1 + índice de worker`) si los dos proyectos corren pruebas a la vez | Interno | Todas | La suite falla con "El puerto N ya está ocupado" en vez de consultar a otro servicio. Anotarlo como hallazgo del arnés | D-09 |

## RED confirmado
- Comando: `AES_RED=1 AES_EXPECT_TIMEOUT=3000 PLAYWRIGHT_JSON_OUTPUT_NAME=<tmp>/red.json npm --prefix tests/acceptance test -- --grep "@EN-001(?![\w-])" --reporter=list,json` y `node ci/red-check.mjs <tmp>/red.json EN-001 0 specs/EN-001/EN-001.md`
- Commit base: `2670710` (rama `qa/EN-001`, sin código de producción)
- Razón esperada en las 30: el binario no existe.

```text
Item: @EN-001 | tests found: 30 | run: 30
  - [failed] AC-01 vivo responde que sí e indica la versión, con token o sin él  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-02 con la base al día responde que está listo, con token o sin él, y sigue listo tras reiniciar  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-02 una base nueva que no deja ponerse al día no está lista, y lo está cuando ya deja  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-03 sin base sigue vivo, dice que no está listo y está listo en la pregunta siguiente a que aparezca  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-03 varias preguntas a la vez, recién aparecida la base, responden todas que está listo  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-03 con una base que acepta la conexión y no contesta, dice a tiempo que no está listo  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-04 cada vez que la base falta dice que no está listo, y que sí cuando vuelve, sin reiniciar  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-04 si la base se cayó y volvió sin que nadie preguntara, la primera pregunta ya responde listo  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-04 si la base vuelve vacía, la pone al día antes de responder que está listo  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-04 si una base que funcionaba deja de contestar, dice a tiempo que no está listo y se recupera  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-05 entrega la descripción en OpenAPI 3 con las consultas de vivo y listo  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-06 lo que no existe recibe el error de no encontrado, con cualquier método  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-06 un método que la ruta no admite recibe su error y dice cuál sí admite  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-07 si DATABASE_URL falta, no arranca y dice cuál corregir sin mostrar su valor  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-07 si DATABASE_URL está vacía, no arranca y dice cuál corregir sin mostrar su valor  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-07 si DATABASE_URL es de otra base de datos, no arranca y dice cuál corregir sin mostrar su valor  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-07 si DATABASE_URL no es una URL, no arranca y dice cuál corregir sin mostrar su valor  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-07 si DATABASE_URL tiene un puerto mal escrito, no arranca y dice cuál corregir sin mostrar su valor  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-07 si SALUD_BIND está vacía, no arranca y dice cuál corregir sin mostrar su valor  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-07 si SALUD_BIND no trae puerto, no arranca y dice cuál corregir sin mostrar su valor  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-07 si SALUD_BIND trae un nombre en vez de una dirección IP, no arranca y dice cuál corregir sin mostrar su valor  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-07 si SALUD_BIND trae un puerto fuera de rango, no arranca y dice cuál corregir sin mostrar su valor  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-07 si SALUD_BIND es un texto cualquiera, no arranca y dice cuál corregir sin mostrar su valor  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-08 con SIGTERM se cierra por su cuenta y sin error, con su base  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-08 con SIGTERM se cierra por su cuenta y sin error, sin su base  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-08 con SIGINT se cierra por su cuenta y sin error, con su base  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-08 con SIGINT se cierra por su cuenta y sin error, sin su base  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-08 una conexión abierta y sin uso no le impide cerrarse  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-08 termina de contestar la pregunta en curso antes de cerrarse  →  Error: Compila primero: cargo build --workspace
  - [failed] AC-08 con la base muda, contesta la pregunta en curso y se cierra  →  Error: Compila primero: cargo build --workspace

| Criterion | Test | Result against the base | First line of the failure |
|---|---|---|---|
| AC-01 | AC-01 vivo responde que sí e indica la versión, con token o sin él | failed | Error: Compila primero: cargo build --workspace |
| AC-02 | AC-02 con la base al día responde que está listo, con token o sin él, y sigue listo tras reiniciar | failed | Error: Compila primero: cargo build --workspace |
| AC-02 | AC-02 una base nueva que no deja ponerse al día no está lista, y lo está cuando ya deja | failed | Error: Compila primero: cargo build --workspace |
| AC-03 | AC-03 sin base sigue vivo, dice que no está listo y está listo en la pregunta siguiente a que aparezca | failed | Error: Compila primero: cargo build --workspace |
| AC-03 | AC-03 varias preguntas a la vez, recién aparecida la base, responden todas que está listo | failed | Error: Compila primero: cargo build --workspace |
| AC-03 | AC-03 con una base que acepta la conexión y no contesta, dice a tiempo que no está listo | failed | Error: Compila primero: cargo build --workspace |
| AC-04 | AC-04 cada vez que la base falta dice que no está listo, y que sí cuando vuelve, sin reiniciar | failed | Error: Compila primero: cargo build --workspace |
| AC-04 | AC-04 si la base se cayó y volvió sin que nadie preguntara, la primera pregunta ya responde listo | failed | Error: Compila primero: cargo build --workspace |
| AC-04 | AC-04 si la base vuelve vacía, la pone al día antes de responder que está listo | failed | Error: Compila primero: cargo build --workspace |
| AC-04 | AC-04 si una base que funcionaba deja de contestar, dice a tiempo que no está listo y se recupera | failed | Error: Compila primero: cargo build --workspace |
| AC-05 | AC-05 entrega la descripción en OpenAPI 3 con las consultas de vivo y listo | failed | Error: Compila primero: cargo build --workspace |
| AC-06 | AC-06 lo que no existe recibe el error de no encontrado, con cualquier método | failed | Error: Compila primero: cargo build --workspace |
| AC-06 | AC-06 un método que la ruta no admite recibe su error y dice cuál sí admite | failed | Error: Compila primero: cargo build --workspace |
| AC-07 | AC-07 si DATABASE_URL falta, no arranca y dice cuál corregir sin mostrar su valor | failed | Error: Compila primero: cargo build --workspace |
| AC-07 | AC-07 si DATABASE_URL está vacía, no arranca y dice cuál corregir sin mostrar su valor | failed | Error: Compila primero: cargo build --workspace |
| AC-07 | AC-07 si DATABASE_URL es de otra base de datos, no arranca y dice cuál corregir sin mostrar su valor | failed | Error: Compila primero: cargo build --workspace |
| AC-07 | AC-07 si DATABASE_URL no es una URL, no arranca y dice cuál corregir sin mostrar su valor | failed | Error: Compila primero: cargo build --workspace |
| AC-07 | AC-07 si DATABASE_URL tiene un puerto mal escrito, no arranca y dice cuál corregir sin mostrar su valor | failed | Error: Compila primero: cargo build --workspace |
| AC-07 | AC-07 si SALUD_BIND está vacía, no arranca y dice cuál corregir sin mostrar su valor | failed | Error: Compila primero: cargo build --workspace |
| AC-07 | AC-07 si SALUD_BIND no trae puerto, no arranca y dice cuál corregir sin mostrar su valor | failed | Error: Compila primero: cargo build --workspace |
| AC-07 | AC-07 si SALUD_BIND trae un nombre en vez de una dirección IP, no arranca y dice cuál corregir sin mostrar su valor | failed | Error: Compila primero: cargo build --workspace |
| AC-07 | AC-07 si SALUD_BIND trae un puerto fuera de rango, no arranca y dice cuál corregir sin mostrar su valor | failed | Error: Compila primero: cargo build --workspace |
| AC-07 | AC-07 si SALUD_BIND es un texto cualquiera, no arranca y dice cuál corregir sin mostrar su valor | failed | Error: Compila primero: cargo build --workspace |
| AC-08 | AC-08 con SIGTERM se cierra por su cuenta y sin error, con su base | failed | Error: Compila primero: cargo build --workspace |
| AC-08 | AC-08 con SIGTERM se cierra por su cuenta y sin error, sin su base | failed | Error: Compila primero: cargo build --workspace |
| AC-08 | AC-08 con SIGINT se cierra por su cuenta y sin error, con su base | failed | Error: Compila primero: cargo build --workspace |
| AC-08 | AC-08 con SIGINT se cierra por su cuenta y sin error, sin su base | failed | Error: Compila primero: cargo build --workspace |
| AC-08 | AC-08 una conexión abierta y sin uso no le impide cerrarse | failed | Error: Compila primero: cargo build --workspace |
| AC-08 | AC-08 termina de contestar la pregunta en curso antes de cerrarse | failed | Error: Compila primero: cargo build --workspace |
| AC-08 | AC-08 con la base muda, contesta la pregunta en curso y se cierra | failed | Error: Compila primero: cargo build --workspace |

Traceability OK: 30 tests, all with a criterion from specs/EN-001/EN-001.md.
RED confirmed: the 30 tests of @EN-001 ran and failed. Check above that each one fails for the expected reason.
```

## Protección
- Suite visible: `tests/acceptance/`. No hay suite reservada.
- Cambios: QA, con revisión del orquestador y aprobación del dueño en el PR.

## Aprobación
- QA: preparado, 2026-12-26
- Dueño:
- Línea base (fecha y commit):
