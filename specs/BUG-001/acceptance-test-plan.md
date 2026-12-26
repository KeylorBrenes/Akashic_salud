# Plan de pruebas de aceptación — BUG-001

- **Ítem:** [BUG-001](BUG-001.md)
- **Pruebas:** `tests/acceptance/base/BUG-001.spec.ts` (AC-02 y AC-03) y `specs/BUG-001/BUG-001-AC-01.verify` (AC-01)
- **Cambios en el apoyo:** `support/base-de-datos.ts` suma `limitarConexiones`; `support/etiquetas.ts` es nuevo.
- **Cambio en pruebas de otro ítem:** en `EN-001.spec.ts` solo cambia el helper `etiquetas`, que pasa a importarse de `support/etiquetas.ts` (commit `struct:`). Ninguna aserción cambia y la suite de EN-001 sigue en verde.

## Pruebas de caracterización
Ninguna. Lo que hoy ya pasa no se etiqueta como RED de este ítem; su destino está en "Casos que van a otra parte".

## Casos negativos y de borde
- AC-01: diez llamadas simultáneas (cinco `conexiones` y cinco `comprobar`) y la cancelación de quien empezó a preparar la base.
- AC-02: base vacía al arrancar, segunda ráfaga, base recreada vacía con el servicio en marcha y la mitad de una ráfaga abandonada.
- AC-03: opción mal escrita; antes y después de una conocida con `?` o `=` en su valor; sin valor y con valor vacío; mayúsculas; un nombre conocido con algo de más; nombre codificado; `options[` sin cerrar; `options[nombre]x`; `optionsx`. En todos, la base está muda y el puerto de Salud ocupado.

## Casos que van a otra parte
De `cases.md`, por pasada, criterio e invariante. Los demás están cubiertos por las pruebas de arriba.

| Caso | Destino |
|---|---|
| design AC-01, llegada escalonada (A, B y C), con la corrección de review | prueba técnica del programador (el `.verify` ya mide la fila y la cancelación) |
| design AC-01, la base enmudece después de estar sana | prueba técnica del programador (hoy `comprobar` no hace fila) |
| review AC-01, preguntas simultáneas por HTTP con la base muda y `/api/health` mientras tanto | prueba técnica del programador (ya se cumple hoy; EN-001 solo lo cubre con una pregunta a la vez) |
| review AC-01, recuperación tras vencer en grupo | prueba técnica del programador |
| challenge AC-01, el plazo no se reinicia entre fases (corte a media conversación) | prueba técnica del programador |
| challenge AC-01, conexiones mudas que no ocupan el pool para siempre | prueba técnica del programador |
| challenge AC-02, quien pregunta tras la caída no hereda un "listo" anterior (invariante 2) | prueba técnica del programador (hoy ya se cumple y la comprobación compartida puede romperlo) |
| design y review AC-03, todas las opciones conocidas y sus alias se siguen aceptando | prueba técnica del programador (ya se cumple hoy; invariante 4) |
| design AC-03, control con `%73slmode`, `application_name` y `options[...]`; challenge AC-03, `options%5B...%5D` | prueba técnica del programador (ya se cumple hoy) |
| review AC-03, `%26` dentro del valor de una opción conocida | prueba técnica del programador (ya se cumple hoy) |
| design AC-03, clave `sslmo` | redundante con `sslmode_` |

## RED confirmado
Contra el código actual (`e5e7ba6`). Motivo de cada fallo:
- AC-02, dos primeras pruebas: de 100 preguntas, solo una parte responde 200 y el resto 503 `database-unavailable` (18/82 y 15/85 en la primera corrida).
- AC-02, abandono: entre las preguntas no abandonadas hay `503 Service Unavailable`.
- AC-03, las once: Salud acepta la dirección, llega a abrir el puerto (ocupado a propósito) y sale con código 1 en vez de 2.
- AC-01: las llamadas a `conexiones` contestan a 1, 2, 3, 4 y 5 s; tras cancelar, una a 2 s.

### `node ci/red-check.mjs`
```
Item: @BUG-001 | tests found: 14 | run: 14
  - [failed] AC-02 con solo 5 conexiones libres, 100 preguntas a la vez responden todas que está listo, también con la base vacía  →  Error: expect(received).toEqual(expected) // deep equality
  - [failed] AC-02 si la base se recrea vacía, la ráfaga con 5 conexiones libres responde lista y la deja al día  →  Error: expect(received).toEqual(expected) // deep equality
  - [failed] AC-02 abandonar la mitad de una ráfaga no estropea las preguntas siguientes  →  Error: expect(received).toEqual(expected) // deep equality
  - [failed] AC-03 con un nombre mal escrito, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor  →  Error: expect(received).toEqual(expected) // deep equality
  - [failed] AC-03 con antes de una conocida cuyo valor lleva ?, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor  →  Error: expect(received).toEqual(expected) // deep equality
  - [failed] AC-03 con después de una conocida cuyo valor lleva =, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor  →  Error: expect(received).toEqual(expected) // deep equality
  - [failed] AC-03 con una opción sin valor, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor  →  Error: expect(received).toEqual(expected) // deep equality
  - [failed] AC-03 con una opción con el valor vacío, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor  →  Error: expect(received).toEqual(expected) // deep equality
  - [failed] AC-03 con un nombre conocido en mayúsculas, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor  →  Error: expect(received).toEqual(expected) // deep equality
  - [failed] AC-03 con un nombre conocido con algo de más, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor  →  Error: expect(received).toEqual(expected) // deep equality
  - [failed] AC-03 con un nombre mal escrito y codificado, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor  →  Error: expect(received).toEqual(expected) // deep equality
  - [failed] AC-03 con options[ sin cerrar, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor  →  Error: expect(received).toEqual(expected) // deep equality
  - [failed] AC-03 con options[nombre] con texto tras el corchete, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor  →  Error: expect(received).toEqual(expected) // deep equality
  - [failed] AC-03 con un nombre que empieza como options, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor  →  Error: expect(received).toEqual(expected) // deep equality

| Criterion | Test | Result against the base | First line of the failure |
|---|---|---|---|
| AC-02 | AC-02 con solo 5 conexiones libres, 100 preguntas a la vez responden todas que está listo, también con la base vacía | failed | Error: expect(received).toEqual(expected) // deep equality |
| AC-02 | AC-02 si la base se recrea vacía, la ráfaga con 5 conexiones libres responde lista y la deja al día | failed | Error: expect(received).toEqual(expected) // deep equality |
| AC-02 | AC-02 abandonar la mitad de una ráfaga no estropea las preguntas siguientes | failed | Error: expect(received).toEqual(expected) // deep equality |
| AC-03 | AC-03 con un nombre mal escrito, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor | failed | Error: expect(received).toEqual(expected) // deep equality |
| AC-03 | AC-03 con antes de una conocida cuyo valor lleva ?, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor | failed | Error: expect(received).toEqual(expected) // deep equality |
| AC-03 | AC-03 con después de una conocida cuyo valor lleva =, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor | failed | Error: expect(received).toEqual(expected) // deep equality |
| AC-03 | AC-03 con una opción sin valor, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor | failed | Error: expect(received).toEqual(expected) // deep equality |
| AC-03 | AC-03 con una opción con el valor vacío, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor | failed | Error: expect(received).toEqual(expected) // deep equality |
| AC-03 | AC-03 con un nombre conocido en mayúsculas, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor | failed | Error: expect(received).toEqual(expected) // deep equality |
| AC-03 | AC-03 con un nombre conocido con algo de más, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor | failed | Error: expect(received).toEqual(expected) // deep equality |
| AC-03 | AC-03 con un nombre mal escrito y codificado, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor | failed | Error: expect(received).toEqual(expected) // deep equality |
| AC-03 | AC-03 con options[ sin cerrar, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor | failed | Error: expect(received).toEqual(expected) // deep equality |
| AC-03 | AC-03 con options[nombre] con texto tras el corchete, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor | failed | Error: expect(received).toEqual(expected) // deep equality |
| AC-03 | AC-03 con un nombre que empieza como options, no arranca y dice que DATABASE_URL no es válida sin mostrar su valor | failed | Error: expect(received).toEqual(expected) // deep equality |

Traceability OK: 14 tests, all with a criterion from specs/BUG-001/BUG-001.md.
RED confirmed: the 14 tests of @BUG-001 ran and failed. Check above that each one fails for the expected reason.
```

### `bash ci/run-verify.sh red . specs/BUG-001/*.verify`
```
── specs/BUG-001/BUG-001-AC-01.verify (red)
   │ bien a la vez 0: 1001 ms (tope 1500), Some("Plazo(1s)")
   │ MAL  a la vez 1: 2003 ms (tope 1500), Some("Plazo(1s)")
   │ MAL  a la vez 2: 3004 ms (tope 1500), Some("Plazo(1s)")
   │ MAL  a la vez 3: 4004 ms (tope 1500), Some("Plazo(1s)")
   │ MAL  a la vez 4: 5006 ms (tope 1500), Some("Plazo(1s)")
   │ bien a la vez 5: 1001 ms (tope 1500), Some("Plazo(1s)")
   │ bien a la vez 6: 1001 ms (tope 1500), Some("Plazo(1s)")
   │ bien a la vez 7: 1001 ms (tope 1500), Some("Plazo(1s)")
   │ bien a la vez 8: 1001 ms (tope 1500), Some("Plazo(1s)")
   │ bien a la vez 9: 1001 ms (tope 1500), Some("Plazo(1s)")
   │ bien tras cancelar 0: 1001 ms (tope 1500), Some("Plazo(1s)")
   │ MAL  tras cancelar 1: 2003 ms (tope 1500), Some("Plazo(1s)")
   │ bien tras cancelar 2: 1000 ms (tope 1500), Some("Plazo(1s)")
   │ DEFECTO: 5 llamadas no recibieron ErrorBase::Plazo en su propio plazo
OK   [verify] specs/BUG-001/BUG-001-AC-01.verify (code 1)
AES verify (red): OK
```

### Regresión de EN-001 (`--grep "@EN-001(?![\w-])"`)
```
  30 passed (9.2s)
```

## Supuestos que necesitan decisión
Ninguno es visible.

| # | Clase | Supuesto | Opción propuesta |
|---|---|---|---|
| 1 | interna | El `.verify` exige `ErrorBase::Plazo` (por su texto `Debug`, `Plazo(..)`). El contrato nombra `ErrorBase` sin sus variantes | Fijar la variante en el contrato |
| 2 | interna | "En su plazo" se mide con 1 s de plazo y un tope de 1,5 s | Mantener el margen |
| 3 | interna | `options[x` sin cerrar y `options[nombre]x` son desconocidas. El cliente las descarta **sin escribir ningún aviso**, así que el oráculo de la invariante 4 del plan (el aviso en el registro) no las detecta | Aplicar D-02 como está y corregir la redacción del oráculo en `plan.md` |
| 4 | interna | Los casos ya cumplidos (opciones conocidas, "listo" no heredado) quedan solo en pruebas técnicas, fuera de la regresión de aceptación | Dejarlos al programador y que el verificador confirme que existen; si se prefieren en aceptación, serían caracterización en `EN-001.spec.ts` |
