# Plan de pruebas de aceptación — EN-006

No hay API (D-07): no hay pruebas de Playwright. Cada criterio se comprueba con `specs/EN-006/EN-006-AC-0N.verify`, que corre las funciones `ac_0N_` de la prueba de Rust.

## Archivos (en `tests/acceptance/fuentes/`)
| Archivo | Qué tiene |
|---|---|
| `reloj_inventado.rs` | Raíz del `[[test]]`: AC-01, AC-02 y AC-03 |
| `rechazos.rs` | AC-04 y AC-05 |
| `propiedades.rs` | Las cuatro propiedades |
| `reloj.rs` | El reloj inventado («Zorb»: filas con barras, pulso en latidos por segundo, oxígeno como fracción, kilómetros, hora con desfase +05:45), los dobles y las ayudas |

El programador solo declara el `[[test]]` `reloj_inventado` sobre `reloj_inventado.rs` (los otros entran por `mod`) y agrega `chrono` y `proptest` como `dev-dependencies` de `fuentes`, con su `Cargo.lock` (los comandos usan `--locked`).

Pruebas de caracterización: ninguna; todo el comportamiento es nuevo, así que tampoco hay una suite aparte de invariantes que ya pasen.

## Casos negativos y de frontera
- AC-01: nombre de dispositivo vacío o en blanco; cambio de desfase entre datos y dentro de una actividad; nanosegundos; `u32::MAX` pasos; tramos desordenados.
- AC-03: cada una de las cinco señales sin declarar (también con valor cero); la primera en aparecer; ausente frente a cero.
- AC-04: límites de pulso, oxígeno y resumen (NaN, infinitos, −0, vecinos); período igual o invertido por instante; sueños cruzados, contenidos o repetidos.
- AC-05: nadie reconoce, reconocen 2, 3 o 4, archivo truncado, solo filas malas, archivo sin filas, mensajes y `Debug` sin datos.

## Propiedades (todas en `propiedades.rs`)
| Fila de la tabla del plan | Prueba |
|---|---|
| AC-04, valores posibles | `ac_04_propiedad_solo_entran_valores_posibles` |
| AC-01, orden de los tramos | `ac_01_propiedad_el_sueno_no_depende_del_orden_de_sus_tramos` |
| AC-04, lecturas + descartes = filas | `ac_04_propiedad_cada_fila_es_lectura_o_descarte` |
| AC-05, orden de los traductores | `ac_05_propiedad_el_orden_de_los_traductores_no_cambia_el_resultado` |

Un contraejemplo queda guardado en `tests/acceptance/fuentes/reloj_inventado.regresiones` y se repite con `bash specs/EN-006/EN-006-AC-0N.verify`.

## Casos de las pasadas independientes
De los 34 casos no se dejó fuera ninguno. Varios comparten función (por ejemplo, los de dos, tres y cuatro reconocedores). Dos precisiones:
- `Cantidad::pasos(periodo, 0)` se comprueba en `ac_03_cualquier_senal_no_declarada_rechaza_el_archivo` y `ac_05_solo_filas_malas_se_rechaza_y_una_buena_basta`, no en la tabla de límites de la actividad.
- «Se puede saber qué mide la fuente» solo puede comprobarse llamando a `senales()` sobre un doble de la prueba: la biblioteca no agrega nada a ese método. Lo que sí tiene efecto es el rechazo de lo no declarado.

## Comprobaciones hechas sobre la prueba
- Compila contra una copia del contrato con cuerpos `todo!()` (carpeta temporal, fuera del repositorio): `cargo clippy --all-targets -- -D warnings -D clippy::unwrap_used` y `rustfmt --check` sin avisos.
- Contra una implementación desechable del contrato (no se entrega), las 33 pruebas pasan y los cinco `.verify` salen con 0; con un prefijo sin pruebas, salen con 1. Esto solo dice que las expectativas son alcanzables.

## RED confirmado
`bash ci/run-verify.sh red . specs/EN-006/*.verify` (no aplica `red-check.mjs`: no hay Playwright). El motivo es el esperado: el `[[test]]` todavía no existe.

```text
── specs/EN-006/EN-006-AC-01.verify (red)
   │ El [[test]] reloj_inventado de fuentes no apunta a la prueba de aceptación.
OK   [verify] specs/EN-006/EN-006-AC-01.verify (code 1)
── specs/EN-006/EN-006-AC-02.verify (red)
   │ El [[test]] reloj_inventado de fuentes no apunta a la prueba de aceptación.
OK   [verify] specs/EN-006/EN-006-AC-02.verify (code 1)
── specs/EN-006/EN-006-AC-03.verify (red)
   │ El [[test]] reloj_inventado de fuentes no apunta a la prueba de aceptación.
OK   [verify] specs/EN-006/EN-006-AC-03.verify (code 1)
── specs/EN-006/EN-006-AC-04.verify (red)
   │ El [[test]] reloj_inventado de fuentes no apunta a la prueba de aceptación.
OK   [verify] specs/EN-006/EN-006-AC-04.verify (code 1)
── specs/EN-006/EN-006-AC-05.verify (red)
   │ El [[test]] reloj_inventado de fuentes no apunta a la prueba de aceptación.
OK   [verify] specs/EN-006/EN-006-AC-05.verify (code 1)
AES verify (red): OK
```

## Supuestos que necesitan decisión
Ninguno es visible: no cambian lo que el usuario ve o hace.

| Supuesto | Tipo | Opción propuesta |
|---|---|---|
| En el reloj inventado, todas las filas `S` de un archivo forman una sola noche; la «primera fila» de D-08 es la primera de esas en el archivo, y la noche queda al final de las lecturas | interna | Dejarlo así: es formato de la prueba |
| «El `Debug` escribe la vía y el tamaño» se comprueba así: contiene la vía y el número de bytes, y no cambia al cambiar nombre, contenido (del mismo tamaño) o fecha; no se fija el texto | interna | Dejarlo así |
| De «el motivo es claro, en español» se comprueba que no esté vacío, que sea distinto en cada caso y sin datos; la claridad y el idioma no | interna | Que el verificador lea los mensajes |
| Distancia y calorías `-0.0` se aceptan, por el «>= 0» del contrato | interna | Aceptarlo |
