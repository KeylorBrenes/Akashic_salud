# Plan de pruebas de aceptación — EN-005

- **Historia:** [EN-005](EN-005.md) · **Contrato:** [plan.md](plan.md)
- AC-01 a AC-06 se comprueban con `specs/EN-005/EN-005.verify` y AC-07 con `specs/EN-005/EN-005-AC-07.verify`. No hay pruebas de Playwright: `red-check.mjs` no aplica.
- No hay pruebas de caracterización: `dominio` no tenía código de fechas, así que tampoco hay comportamiento previo que conservar.

## Qué hace el comando
- Arma en una carpeta temporal un paquete que depende de `dominio` por ruta y de `chrono`, con copia de `Cargo.lock`. Corre `cargo fetch --locked` y después compila y prueba con `--offline` en `target/verify`.
- Una prueba de Rust por criterio. Exige que corran y pasen exactamente las 6.
- Salida `0`: cumple. `1` con `FALLO:`: no compila contra el contrato, `Cargo.lock` no está al día o una comprobación no se cumple. `127` con `INFRAESTRUCTURA:`: falta cargo, no hay red o falló el entorno; `run-verify.sh` no lo cuenta como RED.

## Qué hace el comando de AC-07
- Arma en una carpeta temporal un paquete que depende solo de `chrono` y corre `cargo clippy --offline -- -D warnings` en `target/verify`, con `CLIPPY_CONF_DIR` en `dominio`, `fuentes` y `servidor`: cada sección con la configuración que la rige.
- Con cada configuración llama por separado a `date_naive()`, `naive_utc()` y `naive_local()` (D-08): 9 llamadas, más un control por sección.
- Control: el mismo paquete sin la llamada tiene que pasar. Con cada llamada, clippy tiene que rechazarla por método prohibido y nombrar `dominio::fechas::dia`.
- Salida `1` con `FALLO:`: se acepta alguna llamada (una línea por método, con las secciones que lo aceptan), un aviso no nombra el módulo o la configuración de clippy está rota. `127` con `INFRAESTRUCTURA:`: falta cargo o clippy, no hay red, o clippy falla por una causa ajena (incluido el control).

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

AC-07: `bash ci/run-verify.sh red . specs/EN-005/EN-005-AC-07.verify`

```
── specs/EN-005/EN-005-AC-07.verify (red)
   │ FALLO: clippy acepta date_naive() con la configuración de: dominio fuentes servidor
OK   [verify] specs/EN-005/EN-005-AC-07.verify (code 1)
AES verify (red): OK
```

## Corrección: el resultado ya no depende del color de cargo
**Causa.** CI define `CARGO_TERM_COLOR=always`. Cargo y clippy escriben entonces códigos de color ANSI antes de `error:`, y el patrón anclado `^error: use of a disallowed method …` de `EN-005-AC-07.verify` no encontraba el rechazo: daba `INFRAESTRUCTURA: clippy falla con dominio por una causa que no es la llamada`, y `run-verify.sh` lo invalidaba como evidencia GREEN. `EN-005.verify` tiene patrones anclados del mismo tipo en sus ramas de fallo y en los resultados de las pruebas.

**Arreglo.** Los dos comandos hacen `export CARGO_TERM_COLOR=never` al empezar. No cambian las comprobaciones ni lo que cuenta como verde.

**Comprobación.** Con `CARGO_TERM_COLOR=always` y sin definirla, la salida es la misma (salvo el orden en que terminan las 6 pruebas), sin códigos de color.

`bash ci/run-verify.sh red . specs/EN-005/EN-005.verify specs/EN-005/EN-005-AC-07.verify` (sobre `dev`, sin la implementación; salida 0 en los dos casos, sin la línea del cerrojo `AES lock`):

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
── specs/EN-005/EN-005-AC-07.verify (red)
   │ FALLO: clippy acepta date_naive() con la configuración de: dominio fuentes servidor
OK   [verify] specs/EN-005/EN-005-AC-07.verify (code 1)
AES verify (red): OK
```

`bash ci/run-verify.sh green . …` (los mismos dos comandos, en una copia temporal de `task/EN-005/TASK-001` en `50f7090`, ya borrada; salida 0 en los dos casos):

```
── specs/EN-005/EN-005.verify (green)
   │ running 6 tests
   │ test ac_02_cuenta_el_instante_y_no_la_zona_en_que_llega ... ok
   │ test ac_03_una_hora_sin_zona_es_hora_de_costa_rica ... ok
   │ test ac_04_un_periodo_incluye_dias_completos ... ok
   │ test ac_06_un_periodo_imposible_se_rechaza_y_dice_por_que ... ok
   │ test ac_05_los_ultimos_dias_terminan_hoy_en_costa_rica ... ok
   │ test ac_01_el_dia_cambia_a_la_medianoche_de_costa_rica ... ok
   │ test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
   │ OK: AC-01 a AC-06 (6 pruebas)
OK   [verify] specs/EN-005/EN-005.verify (code 0)
── specs/EN-005/EN-005-AC-07.verify (green)
   │ rechazada en dominio
   │ rechazada en fuentes
   │ rechazada en servidor
   │ OK: AC-07
OK   [verify] specs/EN-005/EN-005-AC-07.verify (code 0)
AES verify (green): OK
```

## Cambio: AC-07 cubre todo camino que quita la zona (D-08)
**Causa.** El verificador mostró que `t.naive_utc().date()` y `t.naive_local().date()` pasaban el comando, que solo probaba `date_naive()`.

**Cambio.** Solo en `EN-005-AC-07.verify`: cada sección prueba los tres métodos por separado. `EN-005.verify` no cambia. Las salidas de AC-07 de las secciones anteriores son las de la versión que solo probaba `date_naive()`; las vigentes son estas.

RED sobre `dev`, sin la implementación: `bash ci/run-verify.sh red . specs/EN-005/EN-005-AC-07.verify`

```
── specs/EN-005/EN-005-AC-07.verify (red)
   │ FALLO: clippy acepta date_naive() con la configuración de: dominio fuentes servidor
   │ FALLO: clippy acepta naive_utc() con la configuración de: dominio fuentes servidor
   │ FALLO: clippy acepta naive_local() con la configuración de: dominio fuentes servidor
OK   [verify] specs/EN-005/EN-005-AC-07.verify (code 1)
AES verify (red): OK
```

Contra la implementación de `task/EN-005/TASK-001` en `1f79321`, que solo prohíbe `date_naive` (copia temporal, ya borrada): `bash ci/run-verify.sh green . specs/EN-005/EN-005-AC-07.verify`, salida 1.

```
── specs/EN-005/EN-005-AC-07.verify (green)
   │ rechazado date_naive() en dominio
   │ rechazado date_naive() en fuentes
   │ rechazado date_naive() en servidor
   │ FALLO: clippy acepta naive_utc() con la configuración de: dominio fuentes servidor
   │ FALLO: clippy acepta naive_local() con la configuración de: dominio fuentes servidor
FAIL [verify] specs/EN-005/EN-005-AC-07.verify had to pass and exited with code 1.
```

En otra copia igual, con los tres métodos en los dos `clippy.toml` y `CARGO_TERM_COLOR=always` (ya borrada), salida 0:

```
── specs/EN-005/EN-005-AC-07.verify (green)
   │ rechazado date_naive() en dominio
   │ rechazado naive_utc() en dominio
   │ rechazado naive_local() en dominio
   │ rechazado date_naive() en fuentes
   │ rechazado naive_utc() en fuentes
   │ rechazado naive_local() en fuentes
   │ rechazado date_naive() en servidor
   │ rechazado naive_utc() en servidor
   │ rechazado naive_local() en servidor
   │ OK: AC-07
OK   [verify] specs/EN-005/EN-005-AC-07.verify (code 0)
AES verify (green): OK
```

Con la caché caliente tarda menos de 1 s.

## Comprobación del propio programa de pruebas
Contra un sustituto desechable de `dominio::fechas`, escrito solo desde el contrato, en una copia fuera del repositorio (ya borrada):
- Con el sustituto: `test result: ok. 6 passed; 0 failed`, `OK: AC-01 a AC-06 (6 pruebas)`, salida 0 en 1,2 s con la caché caliente.
- Con el desplazamiento cambiado a 0 horas: las 6 fallan y da `FALLO`.
- Sin dependencias en caché y sin red: `INFRAESTRUCTURA: cargo no pudo traer las dependencias (¿sin red?)`, salida 127.
- Sin cargo: `INFRAESTRUCTURA: no está cargo`, salida 127.

AC-07 en su primera versión (solo `date_naive()`), sobre una copia del repositorio fuera de él (ya borrada), cambiando sus dos `clippy.toml`:
- Con la regla en los dos: rechazada en las tres secciones, `OK: AC-07`, salida 0.
- Con la regla solo en `dominio`, o con la ruta mal escrita en el de la raíz: `FALLO`, `fuentes` y `servidor` aceptan la llamada.
- Con un aviso que no nombra el módulo, o con el `clippy.toml` de la raíz roto: `FALLO`.

## Suposiciones que requieren decisión
Ninguna pendiente. Las tres están resueltas:

| # | Tipo | Suposición | Resolución |
|---|---|---|---|
| S-01 | Interna | El contrato no fija el texto de los errores. | Resuelta (D-05): basta que cada mensaje nombre su problema y que los tres sean distintos. |
| S-02 | Interna | El paso 3 del plan de la historia no tenía criterio de aceptación. | Resuelta (D-06): se añadió AC-07, comprobado por `EN-005-AC-07.verify`. |
| S-03 | Interna | El contrato no dice qué da `ultimos_dias` si `ahora` es anterior a la primera hora local representable. | Resuelta (D-07): solo se exige que no se caiga. |
