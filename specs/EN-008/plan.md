# Plan técnico — EN-008

- **Historia:** [EN-008](EN-008.md)
- **Contorno estructural:** `fuentes/` solo tiene `src/lib.rs` (vacío) y `Cargo.toml` en `c6625da`. No hay código que cambie.

## Contrato de interfaz
Archivos en `fuentes/tests/ejemplos/` (abajo, «la raíz»):

```
catalogo.json
LEEME.md
health_sync/Health Sync Heart rate/*.csv
health_sync/Health Sync Steps/*.csv
health_sync/Health Sync Oxygen saturation/*.csv
health_sync/Health Sync Sleep/*.csv
health_sync/Health Sync Activities/*.csv
```

No hay otros archivos ni carpetas bajo la raíz.

### `catalogo.json`
```json
{
  "archivos": [
    {
      "ruta": "health_sync/Health Sync Sleep/Sleep 2019.11.19 00-26-00 Huawei Health.csv",
      "nombre": "Sleep 2019.11.19 00:26:00 Huawei Health.csv"
    }
  ],
  "casos": [
    {
      "id": "noche-empieza-antes-en-el-semanal",
      "numero": 4,
      "titulo": "La misma noche empieza antes en el semanal que en el diario",
      "archivos": ["health_sync/…", "health_sync/…"],
      "que_mirar": "…"
    }
  ]
}
```
- `ruta`: relativa a la raíz, con `/`. `nombre`: el que tiene en Drive. La última parte de `ruta` es `nombre` con cada `:` cambiado por `-`; si `nombre` no lleva `:`, son iguales.
- `archivos` lista cada CSV exactamente una vez. `casos[].archivos` son rutas que están en `archivos`, sin repetir.
- Solo esos campos. Todos los textos, sin vacíos.

### Casos
| N.º | `id` | Archivos (`nombre`) |
|---|---|---|
| 1 | `mismo-dato-en-tres-archivos` | De cada una de las tres señales: el diario `2019.11.19`, el semanal `47-2019` y el mensual `November 2019` (9) |
| 2 | `mes-solo-mensual` | De cada una de las tres señales, `September 2019` (3) |
| 3 | `diario-de-sueno-con-tres-dias` | `Sleep 2019.10.15 23:52:00` |
| 4 | `noche-empieza-antes-en-el-semanal` | `Sleep 2019.11.19 00:26:00` y `Sleep 47-2019` |
| 5 | `siesta-de-un-tramo-ligero` | `Sleep 2019.11.21 14:10:00` y `Sleep 2019.11.23 13.35` |
| 6 | `actividad-de-8-o-17-columnas` | Las cuatro actividades |
| 7 | `dia-parcial` | De pulso y de pasos: el diario `2019.11.20` y el mensual `November 2019` (4) |
| 8 | `noche-ausente-del-semanal` | `Sleep 2019.11.22 00:31:00` y `Sleep 47-2019` |
| 9 | `semanal-llega-al-lunes` | `Sleep 47-2019` |
| 10 | `velocidad-ausente-escrita-como-cero` | Las dos actividades de 17 columnas |

### Los archivos, y ninguno más (25)
`<señal>` es `Heart rate`, `Steps` y `Oxygen saturation`. Todos los nombres, salvo los de actividad, terminan en ` Huawei Health.csv`.
- **Cinco por señal (15):** `<señal> 2019.11.19`, `<señal> 2019.11.20`, `<señal> 47-2019`, `<señal> November 2019`, `<señal> September 2019`.
- **Seis de sueño (6):** `Sleep 2019.10.15 23:52:00`, `Sleep 2019.11.19 00:26:00`, `Sleep 2019.11.21 14:10:00`, `Sleep 2019.11.22 00:31:00`, `Sleep 2019.11.23 13.35` y `Sleep 47-2019`.
- **Cuatro actividades (4):** `WALKING 2019.08.03 07.12.csv` y `CYCLING 2019.08.05 16.40.csv`, de 8 columnas; `RUNNING 2019.11.19 17.20.csv` y `WALKING 2019.11.23 08.05.csv`, de 17.

### Forma común
UTF-8 sin BOM, fin de línea LF, con salto al final, sin líneas vacías ni comillas. La primera línea es el encabezado exacto. `Date` es `AAAA.MM.DD HH:MM:SS`, una fecha y hora que existe, y `Time` repite su hora. Las filas van en orden creciente de `Date`, sin dos iguales en el mismo archivo.

| Señal | Encabezado | Fila |
|---|---|---|
| Pulso | `Date,Time,Heart rate,Source` | segundos `00`; entero de 40 a 190; `Source` vacío (la fila termina en coma) |
| Pasos | `Date,Time,Steps` | segundos `00`; entero de 1 a 200. No hay filas con cero pasos |
| Oxígeno | `Date,Time,Oxygen saturation` | segundos `00`; un decimal, de `85.0` a `100.0` |
| Sueño | `Date,Time,Duration in seconds,Sleep stage` | segundos `00`; duración entera, mayor que cero y múltiplo de 60; `light`, `deep`, `rem` o `awake` |
| Actividad, 8 | `Source app,Activity type,Activity name,Date,Time,Elapsed time,Active time,Distance (km)` | una sola fila; ver abajo |
| Actividad, 17 | Las 8, más `Calories (kcal),Steps,Average heart rate,Max heart rate,Average speed,Max speed,Main Stroke,Number of strokes,Number of laps` | una sola fila; ver abajo |

**Actividad:** `Source app` y `Activity name` son el texto `null`; `Activity type`, el del nombre del archivo; `Date`, hasta el minuto, la del nombre del archivo, con segundos distintos de `00`. `Elapsed time` y `Active time` son segundos enteros, con 0 < activo ≤ total. Distancia mayor que cero, con uno o dos decimales. En las de 17: calorías con un decimal y mayor que cero; pasos enteros y mayores que cero; pulso promedio ≤ pulso máximo, enteros de 40 a 190; `Average speed` y `Max speed` son `0.0`; `Main Stroke`, vacío; brazadas y vueltas, `0`.

### Pulso, pasos y oxígeno
- El diario trae solo su día; el semanal `47-2019`, los siete días del lunes 18 al domingo 24 de noviembre; el mensual, todos los días de su mes. Ningún día falta.
- Dos archivos de la misma señal que comparten un día traen para ese día exactamente las mismas filas.
- Ninguna fila de septiembre aparece fuera de los tres mensuales de septiembre.
- **Pulso, día normal:** de 12 a 16 filas, la primera antes de las 02:00 y la última a las 21:00 o después.
- **Pasos, día normal:** de 6 a 10 filas, con un total de 600 o más.
- **Oxígeno, todos los días:** de 3 a 6 filas, todas antes de las 08:00.
- **Día parcial, 2019-11-20:** pulso, 3 o 4 filas, todas antes de las 09:00; pasos, 1 o 2 filas con un total menor que 100. Es el único día parcial de los dos meses.

### Sueño
Un **bloque** son filas seguidas donde cada una empieza cuando termina la anterior. Entre bloques hay un hueco de 30 minutos o más. No hay filas que se crucen. Una **noche** es un bloque de 6 tramos o más, con las cuatro fases y de 4 a 10 horas. Una **siesta** es un bloque de un único tramo `light`.

- La primera fila de cada diario empieza a la hora de su nombre (hasta el minuto si el nombre no trae segundos).
- `2019.10.15 23:52:00`: exactamente tres noches, que empiezan el 15, el 16 y el 17 de octubre. Esas fechas no están en ningún otro archivo de sueño.
- `2019.11.19 00:26:00`: una noche. En el semanal, la misma noche empieza a las 00:14 con un tramo `light` de 720 segundos, y después sigue con exactamente las mismas filas del diario.
- `2019.11.21 14:10:00`: una siesta de más de 7.200 segundos. `2019.11.23 13.35`: una siesta de menos de 7.200. Las dos están iguales en el semanal.
- `2019.11.22 00:31:00`: una noche. Todas sus filas son del 22, y el semanal no tiene ninguna fila de ese día.
- `47-2019`: exactamente siete noches y dos siestas. Una noche empieza cada uno de los días 18, 19, 20, 21 y 23, antes de las 03:00, y dos el domingo 24: una antes de las 03:00 y otra entre las 22:00 y las 23:59, que termina el lunes 25. Las únicas filas del 25 son de esa última noche. No hay filas antes del 18 ni después del 25.

### Tamaño
Como mucho 500 filas de datos por archivo y 3.000 en total.

### Cómo se comprueba
Pruebas de Playwright que solo leen archivos, en `tests/acceptance/ejemplos/EN-008.spec.ts`, sin servidor ni base. Leer el catálogo y los CSV va en `tests/acceptance/support/ejemplos.ts`, para que lo usen las historias siguientes. Una falla nombra el archivo y el caso. Antes de los archivos, RED es una aserción que dice que falta el catálogo o el archivo, no un error de lectura.

## Corte vertical
Solo datos de prueba. Sin migración, API ni código de Salud.

## Tareas
| ID | Resultado | Criterios que pone en verde | Depende de | Presupuesto de producción | Superficie | Agente |
|---|---|---|---|---|---|---|
| TASK-001 | Los 25 archivos de ejemplo, el catálogo y su explicación | Todos | ninguna | 10 | `TASK-001.scope` | programmer |

## Riesgos técnicos
- `tests/` de un paquete de Rust solo compila los `.rs` sueltos: una carpeta sin `main.rs` no afecta a Cargo.
- El guard cuenta estos archivos como pruebas, no como producción. El PR pasará el límite de revisión de 800 líneas, que solo avisa: son datos.

## Para consolidar al cierre
- `docs/architecture.md`: dónde viven los ejemplos y cómo se piden.
- Catálogo de diseño: una historia del reloj se prueba con el caso de `catalogo.json`, por su `id`; un caso raro nuevo se agrega ahí con su prueba.
- Notas del backlog: US-041 y US-042 (velocidad 0.0 = ausente; inventar un FIT), US-134, US-023, US-034 y US-037 (los `id` que les tocan).

## Riesgo y comprobaciones independientes (05 §3.1)
- **Señal de `aes-risk.py`:** alto (`boundary`), por los CSV.
- **Propiedades**, sobre todos los archivos y no sobre un ejemplo elegido: dos archivos de una señal que comparten día dicen lo mismo; el catálogo y el disco tienen los mismos archivos; todo bloque de sueño es noche o siesta. El oráculo es este contrato, medido en las muestras.
- **RED:** todos los criterios. No hay comportamiento previo que conservar.
- **Mutación, a cargo del verificador:** en una copia desechable, romper cada caso con un cambio pequeño y ver que falla la prueba de ese caso.
- **P3 (fuzzing):** no aplica: el ítem no trae un lector de Salud. El primero es el del pulso (US-134).
