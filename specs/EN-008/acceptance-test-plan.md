# Plan de pruebas de aceptación de EN-008

Siete pruebas de solo lectura en `tests/acceptance/ejemplos/EN-008.spec.ts`. Cada una tiene las etiquetas del ítem y del criterio y reúne los casos del pase adversarial que le corresponden. No hay pruebas de caracterización, cambios de regresiones de ítems aceptados ni comandos `.verify`. Las pruebas no usan servidor, base ni datos del dueño.

## Casos adversariales y bordes

| Criterio | Comprobación incorporada |
|---|---|
| AC-01 | Las rutas esperadas unen carpeta y nombre. Los 25 CSV se comprueban por bytes, encabezado y fila. Incluye fechas inexistentes, horas sin cero inicial, números con signos, espacios, exponentes o ceros iniciales redundantes, filas duplicadas y límites inclusivos de las señales. Las actividades también pasan por la forma común. |
| AC-02 | Cada período tiene exactamente sus fechas. Todas las filas de cada fecha compartida se cotejan con el mensual, incluidos los días 19 y 20. Septiembre solo aparece en sus mensuales. |
| AC-03 | Se reconstruyen los bloques de los seis archivos. Se comprueban los tres días de octubre, las sesiones únicas de noviembre, los nueve bloques exactos del semanal, la duración de las dos siestas, la igualdad de bloques completos salvo el tramo inicial del 19, la ausencia del 22 en el semanal y la presencia efectiva de filas del lunes. Un solape o un hueco de 29 minutos falla. |
| AC-04 | Se revisan las cuatro actividades, la coincidencia con el nombre, los tiempos, el formato de enteros y decimales sin ceros iniciales redundantes y la relación entre los pulsos. Las dos de 17 columnas conservan distancia positiva con ambas velocidades en `0.0`. |
| AC-05 | Se resumen todos los días de septiembre y noviembre. Se comprueban los límites de conteos, horas y pasos del día parcial y de los normales, más el rango diario de oxígeno. |
| AC-06 | El árbol completo coincide con las rutas esperadas, incluidos los nombres de Drive con su puntuación. Se comprueban las claves, los diez pares número e ID, las referencias exactas y los textos presentes. La precisión de las indicaciones se revisa a mano. |
| AC-07 | Se comprueba el año de las filas y los topes de 500 por archivo y 3.000 en total. En `catalogo.json` y `LEEME.md` se rechazan años de cuatro cifras en los rangos 19xx y 20xx distintos de 2019 y pares de coordenadas decimales. AC-01, AC-04 y AC-06 restringen los campos estructurados y nombres de archivo. El verificador revisa a mano los nombres de personas. |

## Riesgo y propiedades

Dominio aplicable: `boundary`, por el corpus CSV y JSON. El conjunto de entradas de la prueba son todos los archivos sintéticos prescritos. El oráculo independiente es el contrato, con conjuntos de fechas y rutas esperadas, comparación de filas completas, suma por día y reconstrucción de sesiones por inicio más duración. Un contraejemplo para el verificador es agregar al semanal, al final de la noche del 19, un tramo contiguo que el diario no tenga: la comparación del caso 4 debe fallar incluso si el bloque sigue cumpliendo la definición de noche. Otro es copiar una ruta con guiones como nombre de Drive: AC-06 debe fallar aunque disco y catálogo coincidan. Repetir con el filtro de la etiqueta del criterio correspondiente. El ítem no implementa un lector ni modifica estado, persistencia, cancelación, reintentos, redondeo o conservación de dinero. El orden de las filas sí se comprueba. El plan técnico asigna la mutación al verificador y deja P3 fuera de este ítem.

## Supuestos que requieren decisión

- **Interno, resuelto por el orquestador (D-08) — AC-03.** El semanal tiene exactamente nueve bloques, siete noches y dos siestas. Un décimo bloque de dos tramos ligeros contiguos también falla.
- **Interno — AC-06 y AC-07.** La precisión de las indicaciones, los nombres de personas y las ubicaciones expresadas en palabras quedan para la revisión manual. El origen inventado requiere la revisión del orquestador prevista en la historia.

## RED confirmado

Playwright ejecutó las siete pruebas y devolvió código 1. En las siete, la aserción de existencia falló por el primer archivo requerido. Salida literal de `red-check.mjs`:

```text
Item: @EN-008 | tests found: 7 | run: 7
  - [failed] AC-01 Los archivos del reloj respetan la forma de Health Sync  →  Error: Falta el archivo de ejemplo health_sync/Health Sync Heart rate/Heart rate 2019.11.19 Huawei Health.csv
  - [failed] AC-02 El mismo dato del reloj coincide entre períodos y septiembre solo es mensual  →  Error: Falta el archivo de ejemplo health_sync/Health Sync Heart rate/Heart rate 2019.11.19 Huawei Health.csv
  - [failed] AC-03 El sueño conserva las noches y siestas de los diarios y del semanal  →  Error: Falta el archivo de ejemplo health_sync/Health Sync Sleep/Sleep 2019.10.15 23-52-00 Huawei Health.csv
  - [failed] AC-04 Las actividades de 8 y 17 columnas conservan la distancia y la velocidad ausente  →  Error: Falta el archivo de ejemplo health_sync/Health Sync Activities/WALKING 2019.08.03 07.12.csv
  - [failed] AC-05 El día parcial se distingue en los datos del reloj  →  Error: Falta el archivo de ejemplo health_sync/Health Sync Heart rate/Heart rate November 2019 Huawei Health.csv
  - [failed] AC-06 La lista de casos guía a los archivos del reloj con su nombre de Drive  →  Error: Falta el archivo de ejemplo catalogo.json
  - [failed] AC-07 Los ejemplos de datos del reloj son pequeños y sus fechas son de 2019  →  Error: Falta el archivo de ejemplo health_sync/Health Sync Heart rate/Heart rate 2019.11.19 Huawei Health.csv

| Criterion | Test | Result against the base | First line of the failure |
|---|---|---|---|
| AC-01 | AC-01 Los archivos del reloj respetan la forma de Health Sync | failed | Error: Falta el archivo de ejemplo health_sync/Health Sync Heart rate/Heart rate 2019.11.19 Huawei Health.csv |
| AC-02 | AC-02 El mismo dato del reloj coincide entre períodos y septiembre solo es mensual | failed | Error: Falta el archivo de ejemplo health_sync/Health Sync Heart rate/Heart rate 2019.11.19 Huawei Health.csv |
| AC-03 | AC-03 El sueño conserva las noches y siestas de los diarios y del semanal | failed | Error: Falta el archivo de ejemplo health_sync/Health Sync Sleep/Sleep 2019.10.15 23-52-00 Huawei Health.csv |
| AC-04 | AC-04 Las actividades de 8 y 17 columnas conservan la distancia y la velocidad ausente | failed | Error: Falta el archivo de ejemplo health_sync/Health Sync Activities/WALKING 2019.08.03 07.12.csv |
| AC-05 | AC-05 El día parcial se distingue en los datos del reloj | failed | Error: Falta el archivo de ejemplo health_sync/Health Sync Heart rate/Heart rate November 2019 Huawei Health.csv |
| AC-06 | AC-06 La lista de casos guía a los archivos del reloj con su nombre de Drive | failed | Error: Falta el archivo de ejemplo catalogo.json |
| AC-07 | AC-07 Los ejemplos de datos del reloj son pequeños y sus fechas son de 2019 | failed | Error: Falta el archivo de ejemplo health_sync/Health Sync Heart rate/Heart rate 2019.11.19 Huawei Health.csv |

Traceability OK: 7 tests, all with a criterion from specs/EN-008/EN-008.md.
RED confirmed: the 7 tests of @EN-008 ran and failed. Check above that each one fails for the expected reason.
```
