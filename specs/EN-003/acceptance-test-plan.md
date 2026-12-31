# Plan de pruebas de aceptación — EN-003

Para guardar una sola vez los datos del reloj que llegan en archivos diarios, semanales y mensuales, las pruebas escriben lotes sintéticos y consultan la biblioteca pública. Cada prueba tiene su propia base de PostgreSQL. Las variantes de una misma prueba usan relojes distintos para separar datos o comparar con un guardado de control.

| Criterio | Pruebas nuevas | Casos y oráculo |
|---|---:|---|
| AC-01 | 2 | Pulso, oxígeno y pasos en tres archivos y un reenvío. Una fila por señal, pasos en cero, archivo más reciente y conteo por lote. Reenvío generado de lotes de pulso con claves repetidas. |
| AC-02 | 4 | Dos vías, nombres exactos, diferencia horaria, fin de período, microsegundos vecinos, fecha anterior a 1970 y repetidos submicrosegundo. Se comprueban la fila, el origen y el orden por instante y nombre exacto. |
| AC-03 | 3 | Seis órdenes fijos y secuencias generadas con varios instantes. Empate de fechas, corrección, reemplazo dentro de un lote y reversión dentro del mismo lote. El conteo compara el estado al principio y al final. |
| AC-04 | 3 | Seis órdenes fijos y secuencias generadas con varias actividades y cinco cifras opcionales. Origen del tipo y del fin, cifras de fechas distintas, cero presente y máximo ausente. Un archivo viejo completa una ausencia sin desplazar una cifra reciente. |
| AC-05 | 3 | El mes exclusivo incluye su primer y último microsegundo. Se verifican omisiones, lote vacío, intervalos vacíos o invertidos y límites con diferencias horarias distintas. Las secuencias generadas conservan todas las claves de pulso vistas. |
| AC-06 | 7 | Fallo en una fila fija o generada, cancelación con la segunda bloqueada, primer rechazo de un lote, actividad vieja con período vacío y error `DatoInvalido(PeriodoInvertido)`, repetición simultánea y correcciones simultáneas que completan cifras distintas. El estado anterior y el guardado sin interrupción sirven de oráculos de reversión y reintento. |

Los casos adversariales se incluyen en los comandos de su criterio según el formato Rust de «Cómo se comprueba». No hay caracterizaciones ni cambios en suites de ítems aceptados.

## Riesgo y casos reproducibles

- **Estado y validación.** Cada propiedad usa 16 casos de `proptest` contra PostgreSQL, sin archivo de persistencia y con un reloj distinto por caso. Para pulso y actividades se generan entre dos y cinco archivos con fechas distintas, orden de llegada variable y hasta tres instantes compartidos. En cada prefijo, para pulso se elige la última aparición en el archivo de mayor fecha para cada instante. En actividades se elige el tipo, el fin y el origen por fecha, y se busca la primera cifra presente de cada campo al recorrer los archivos del más reciente al más antiguo.
- **Conservación.** La longitud del lote y sus claves distintas dan los conteos esperados en el primer envío. En el segundo envío todo cuenta como repetido y la consulta devuelve las mismas filas con su origen. Para omisiones se compara cada respuesta con la unión de claves de los lotes ya enviados.
- **Precisión.** Los ejemplos a ambos lados de 1970 y los inicios y fines dentro de un mismo microsegundo fijan el truncamiento hacia el pasado. No hay conversión monetaria ni lectura de formatos.
- **Cancelación y reintentos.** Un disparador y el estado observable del bloqueo sincronizan las pruebas. La propiedad de atomicidad genera los valores y elige si falla la segunda o la tercera escritura. Los resultados proceden de `guardadas`. El guardado de control usa las mismas entradas bajo otro reloj de la base de esa prueba.
- **Contraejemplo.** Guardar pulso 70 con F1, 70 con F3 y 72 con F2 debe dejar solo 70, con origen F3. Después de conectar el destino, el caso se repite con `bash specs/EN-003/EN-003-AC-03.verify`.
- **Verificación después de conectar el destino.** Ejecutar `bash ci/run-verify.sh green . specs/EN-003/*.verify`. El verificador del ítem conserva las pruebas reservadas que indica D-08.

## RED confirmado

Se ejecutó `bash ci/run-verify.sh red . specs/EN-003/*.verify`. Cada comando falló por la ausencia del destino de integración, la razón prevista por el plan técnico.

```text
── specs/EN-003/EN-003-AC-01.verify (red)
   │ El [[test]] lecturas de servidor no apunta a la prueba de aceptación.
OK   [verify] specs/EN-003/EN-003-AC-01.verify (code 1)
── specs/EN-003/EN-003-AC-02.verify (red)
   │ El [[test]] lecturas de servidor no apunta a la prueba de aceptación.
OK   [verify] specs/EN-003/EN-003-AC-02.verify (code 1)
── specs/EN-003/EN-003-AC-03.verify (red)
   │ El [[test]] lecturas de servidor no apunta a la prueba de aceptación.
OK   [verify] specs/EN-003/EN-003-AC-03.verify (code 1)
── specs/EN-003/EN-003-AC-04.verify (red)
   │ El [[test]] lecturas de servidor no apunta a la prueba de aceptación.
OK   [verify] specs/EN-003/EN-003-AC-04.verify (code 1)
── specs/EN-003/EN-003-AC-05.verify (red)
   │ El [[test]] lecturas de servidor no apunta a la prueba de aceptación.
OK   [verify] specs/EN-003/EN-003-AC-05.verify (code 1)
── specs/EN-003/EN-003-AC-06.verify (red)
   │ El [[test]] lecturas de servidor no apunta a la prueba de aceptación.
OK   [verify] specs/EN-003/EN-003-AC-06.verify (code 1)
AES verify (red): OK
```

## Ejecución completa en la copia temporal

Se conectó el destino `lecturas` a una implementación desechable del contrato en una copia del workspace fuera del repositorio. La copia conservó el `BaseDeDatos` real y usó el PostgreSQL de `bash ci/postgres.sh`. Las 22 pruebas pasaron. La ejecución de las pruebas tardó 2,80 s y el comando de Cargo completo, incluida la compilación incremental, 3,93 s.

```text
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.80s
```

La comprobación de Clippy en la copia con `cargo clippy --offline --locked --all-targets -- -D warnings -D clippy::unwrap_used` terminó con código 0. En la rama de QA pasaron `rustfmt --edition 2024 --check tests/acceptance/lecturas/lecturas.rs` con el `rustfmt.toml` del proyecto y `BASE_REF=origin/dev bash ci/aes-guard.sh --helpers`. Se eliminó la copia temporal.

Para repetir la semilla usada en las propiedades una vez conectado el destino, ejecutar `PROPTEST_RNG_SEED=20261231 bash ci/run-verify.sh green . specs/EN-003/*.verify`.

## Supuestos que necesitan una decisión

- **Interno.** El bloqueador de la prueba tiene una clave reservada en su base aislada. Se propone conservar los plazos de tres y cinco segundos como límites de diagnóstico. La comprobación avanza al observar el bloqueo, sin demoras programadas.
- **Interno.** Los `.verify` siguen `ci/postgres.sh` y usan su PostgreSQL compartido, con una base por prueba. El puerto por defecto coincide con el de ese script. Si se configura `AES_PORT_55433`, debe apuntar al PostgreSQL de la suite.
- **Visible.** Ninguno pendiente.

## Sin comprobar

La espera de diez segundos de la regla 10 y el aislamiento entre procesos quedan para el verificador. La simultaneidad en esta suite se prueba con dos instancias de la biblioteca y conexiones independientes dentro de un proceso. El fallo inducido verifica la variante pública y la ausencia de información privada en el mensaje. La inspección de la cadena de causas queda para el verificador. El GREEN de producción requiere que se conecte el destino al código definitivo.
