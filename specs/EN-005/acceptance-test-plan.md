# Plan de pruebas de aceptación — EN-005

- **Historia:** [EN-005](EN-005.md) · **Contrato:** [plan.md](plan.md)
- Los seis criterios se comprueban con `specs/EN-005/EN-005.verify`. No hay pruebas de Playwright: `red-check.mjs` no aplica.
- No hay pruebas de caracterización: `dominio` no tenía código de fechas, así que tampoco hay comportamiento previo que conservar.

## Qué hace el comando
- Arma en una carpeta temporal un paquete que depende de `dominio` por ruta y de `chrono`, con copia de `Cargo.lock`. Corre `cargo fetch --locked` y después compila y prueba con `--offline` en `target/verify`.
- Una prueba de Rust por criterio. Exige que corran y pasen exactamente las 6.
- Salida `0`: cumple. `1` con `FALLO:`: no compila contra el contrato, `Cargo.lock` no está al día o una comprobación no se cumple. `127` con `INFRAESTRUCTURA:`: falta cargo, no hay red o falló el entorno; `run-verify.sh` no lo cuenta como RED.

## Casos independientes integrados (17 de `merged.json`, en su orden)
| # | Criterio | Caso | Prueba |
|---|---|---|---|
| 1 | AC-01 | Corte a las 06:00 UTC, con nanosegundos | `ac_01_el_dia_cambia_a_la_medianoche_de_costa_rica` |
| 2 | AC-02 | Madrid (+01:00) y -08:00 | `ac_02_cuenta_el_instante_y_no_la_zona_en_que_llega` |
| 3 | AC-03 | 00:41 y 23:41 sin zona | `ac_03_una_hora_sin_zona_es_hora_de_costa_rica` |
| 4 | AC-03 | Límites de `desde_hora_local` | `ac_03_…` |
| 5 | AC-03 | Límites de `hora_local` | `ac_03_…` |
| 6 | AC-04 | Noviembre y sus vecinos | `ac_04_un_periodo_incluye_dias_completos` |
| 7 | AC-04 | Período de un día | `ac_04_…` |
| 8 | AC-05 | Últimos 7 y 1 un sábado a las 20:00 | `ac_05_los_ultimos_dias_terminan_hoy_en_costa_rica` |
| 9 | AC-05 | Avance a la medianoche de Costa Rica | `ac_05_…` |
| 10 | AC-06 | Invertido, 0 días, invertido y fuera de rango | `ac_06_un_periodo_imposible_se_rechaza_y_dice_por_que` |
| 11 | AC-06 | Último y primer día de `entre` | `ac_06_…` |
| 12 | AC-06 | `u32::MAX` días y límite inferior | `ac_06_…` |
| 13 | AC-01 | 1992, seis horas fijas (D-03) | `ac_01_…` |
| 14 | AC-02 | Extremos con +14:00 y -12:00 | `ac_02_…` |
| 15 | AC-06 | Mensaje de fuera de rango y `std::error::Error` | `ac_06_…` |
| 16 | AC-05 | `ahora` con -08:00 y +09:00 | `ac_05_…` |
| 17 | AC-06 | `ultimos_dias` en la última medianoche | `ac_06_…` |

Además, AC-01 usa los ejemplos de la historia (lunes y martes) y un barrido contra el oráculo entero `floor((segundos − 21600) / 86400)`, antes y después de 1970.

Casos negativos y límite: 4, 5, 10, 11, 12, 14, 15 y 17. Las propiedades generadas del plan técnico (invariantes 1 a 5) no están aquí: van en las pruebas del módulo (programador) y las revisa el verificador.

## RED confirmado
`bash ci/run-verify.sh red . specs/EN-005/EN-005.verify`

```
── specs/EN-005/EN-005.verify (red)
   │ error[E0432]: unresolved import `dominio::fechas`
   │  --> tests/criterios.rs:2:14
   │   |
   │ 2 | use dominio::fechas::{Periodo, PeriodoInvalido, desde_hora_local, dia, hora_local};
   │   |              ^^^^^^ could not find `fechas` in `dominio`
   │ 
   │ For more information about this error, try `rustc --explain E0432`.
   │ error: could not compile `verifica-en005` (test "criterios") due to 1 previous error
   │ FALLO: no compila contra el contrato de dominio::fechas
OK   [verify] specs/EN-005/EN-005.verify (code 1)
AES verify (red): OK
```

## Comprobación del propio programa de pruebas
Contra un sustituto desechable de `dominio::fechas`, escrito solo desde el contrato, en una copia fuera del repositorio (ya borrada):
- Con el sustituto: `test result: ok. 6 passed; 0 failed`, `OK: AC-01 a AC-06 (6 pruebas)`, salida 0 en 1,2 s con la caché caliente.
- Con el desplazamiento cambiado a 0 horas: las 6 fallan y da `FALLO`.
- Sin dependencias en caché y sin red: `INFRAESTRUCTURA: cargo no pudo traer las dependencias (¿sin red?)`, salida 127.
- Sin cargo: `INFRAESTRUCTURA: no está cargo`, salida 127.

## Suposiciones que requieren decisión
| # | Tipo | Suposición | Opción propuesta |
|---|---|---|---|
| S-01 | Interna | El contrato no fija el texto de los errores. La prueba pide mensajes distintos que contengan: invertido, "antes", "anterior", "invertid" o "termina"; sin días, "día" o "dia"; fuera de rango, "rango" o "representa". | Dejar el texto libre con esas palabras. |
| S-02 | Interna | El paso 3 del plan de la historia (impedir que una sección corte los días con la hora universal) no tiene criterio de aceptación, así que ninguna prueba mira la regla del linter. | Proponer AC-07: "dado código que usa `date_naive`, el linter lo rechaza", con su comprobación; o dejar que el verificador revise la regla en TASK-001. |
| S-03 | Interna | El contrato no dice qué da `ultimos_dias` cuando `ahora` es anterior a la primera hora local representable (`MIN_UTC`), donde `hora_local` se queda en el límite. | No probarlo; solo se exige que no haya pánico según el contrato, y lo cubren las propiedades del módulo. |
