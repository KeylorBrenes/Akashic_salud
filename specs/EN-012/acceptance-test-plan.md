# Plan de pruebas de EN-012

La prueba de integración en `tests/acceptance/metricas/resumen.rs` cubre ejemplos del resumen de un período, con promedio, mínimo y máximo. `propiedades.rs` contiene las propiedades generadas. Cada comando `EN-012-AC-NN.verify` selecciona su prefijo `ac_NN_`, exige al menos una prueba pasada y comprueba la ruta del target de Cargo. Las 26 pruebas verifican comportamiento nuevo.

## Riesgo y oráculos

- **Validación y límites.** Se generan millonésimas enteras con ambos signos y patrones de bits arbitrarios de `f64`, incluidos vecinos de valores válidos. La rejilla decimal decide si existe un valor representable y la clasificación distingue valores no finitos, fuera de rango o con demasiados decimales.
- **Conservación y redondeo.** Sobre enteros `i128` se compara la suma exacta con los centavos entregados multiplicados por cantidad y escala. La distancia máxima es media unidad de entrega y los empates se alejan de cero. También se comparan cantidad y extremos con las entradas. Casos mínimos de control: 72,34 y 72,35 entregan 72,35, y tres lecturas 0,005, 0,005 y 0,004999 entregan 0.
- **Orden, cancelación y umbral.** Se reordenan lecturas con claves generadas. Un modelo de listas clasifica días y reúne lecturas completas. Se comparan las cifras, las fechas ordenadas, el conteo por estado, los motivos de faltante y el umbral. Se cambian valores parciales y se agregan datos y marcas fuera del tramo visible. Los casos fijos verifican cancelación de magnitudes opuestas y los extremos construibles del calendario.
- **Persistencia, cancelación de operaciones, reintentos y concurrencia.** El contrato es de funciones puras, así que estos escenarios quedan fuera de alcance. Las entradas sintéticas son lecturas locales en memoria y las genera `proptest`.
- **Repetición con la implementación.** `cargo test -p dominio --locked --test metricas`. Para repetir un criterio, usar su `.verify`. La ejecución aislada completó las propiedades sin contraejemplos.

## Alcanzabilidad y linters

En un entorno temporal fuera del repositorio, con el target `metricas` conectado y Rust 1.100.1, se ejecutaron las 26 pruebas de AC-01 a AC-09, incluidas las 10 de propiedades. Se corrigieron siete llamadas a `unwrap()` señaladas por Clippy mediante mensajes explícitos en `expect()`. Las expectativas de los criterios se conservaron.

| Comprobación | Resultado |
|---|---|
| `cargo test --offline --locked --test metricas` | 26 pasaron, 0 fallaron, 0 omitidas y 0 filtradas |
| `cargo clippy --offline --locked --all-targets -- -D warnings` | Pasó con `unwrap_used = "deny"` y el `clippy.toml` de dominio |
| `rustfmt --check --edition 2024 --config-path rustfmt.toml tests/acceptance/metricas/resumen.rs tests/acceptance/metricas/propiedades.rs` | Pasó con la configuración del repositorio |

La ejecución contra la implementación final queda pendiente de que se conecte el target en el repositorio.

## Inventario y resultado RED

Todas las filas tienen el mismo motivo esperado de RED. Cargo aún no tiene el target `metricas`. Las funciones compilaron y se enumeraron contra una copia temporal del contrato con cuerpos `todo!()`.

| Criterio | Prueba | Resultado | ¿Esperado? |
|---|---|---|---|
| AC-01 | `ac_01_presion_del_periodo_cada_lectura_pesa_igual` | Target ausente | Sí |
| AC-02 | `ac_02_promedio_entregado_y_extremos_exactos` | Target ausente | Sí |
| AC-03 | `ac_03_cancelacion_exacta_en_todas_las_permutaciones` | Target ausente | Sí |
| AC-03 | `ac_03_igualdad_del_promedio_conserva_fracciones_y_millonesimas` | Target ausente | Sí |
| AC-03 | `ac_03_muchas_lecturas_en_los_limites` | Target ausente | Sí |
| AC-03 | `ac_03_presion_de_dos_meses_con_lecturas_repetidas` | Target ausente | Sí |
| AC-04 | `ac_04_el_dia_parcial_resume_todas_sus_lecturas` | Target ausente | Sí |
| AC-04 | `ac_04_el_dia_parcial_se_ve_y_no_entra_en_las_cifras` | Target ausente | Sí |
| AC-05 | `ac_05_el_dia_malo_pero_completo_cuenta` | Target ausente | Sí |
| AC-06 | `ac_06_dias_en_orden_con_cero_y_sin_datos` | Target ausente | Sí |
| AC-06 | `ac_06_las_cifras_del_dia_no_exigen_el_minimo_del_periodo` | Target ausente | Sí |
| AC-07 | `ac_07_motivos_y_limite_inclusivo_del_minimo` | Target ausente | Sí |
| AC-08 | `ac_08_rechaza_valores_inexactos_con_el_motivo` | Target ausente | Sí |
| AC-09 | `ac_09_el_periodo_solo_muestra_dias_hasta_hoy` | Target ausente | Sí |
| AC-09 | `ac_09_lecturas_y_marcas_fuera_del_tramo_no_influyen` | Target ausente | Sí |
| AC-09 | `ac_09_periodos_cortos_en_los_extremos_del_calendario` | Target ausente | Sí |
| AC-01 | `propiedades::ac_01_extremos_y_promedio_de_lecturas_generadas` | Target ausente | Sí |
| AC-02 | `propiedades::ac_02_mitades_y_vecinos_generados` | Target ausente | Sí |
| AC-03 | `propiedades::ac_03_permutar_lecturas_preserva_el_resumen` | Target ausente | Sí |
| AC-04 | `propiedades::ac_04_cambiar_parciales_preserva_las_cifras` | Target ausente | Sí |
| AC-05 | `propiedades::ac_05_toda_lectura_completa_cuenta` | Target ausente | Sí |
| AC-06 | `propiedades::ac_06_los_estados_particionan_el_periodo` | Target ausente | Sí |
| AC-07 | `propiedades::ac_07_el_umbral_depende_de_lecturas_completas` | Target ausente | Sí |
| AC-08 | `propiedades::ac_08_las_millonesimas_generadas_se_recuperan_exactas` | Target ausente | Sí |
| AC-08 | `propiedades::ac_08_un_flotante_solo_se_acepta_si_es_exacto` | Target ausente | Sí |
| AC-09 | `propiedades::ac_09_agregar_lecturas_fuera_de_la_lista_preserva_el_resumen` | Target ausente | Sí |

## Casos de las tres revisiones independientes

| Caso en el orden del archivo recibido | Prueba que lo incorpora |
|---|---|
| 1. Cancelación de magnitudes en seis órdenes | `ac_03_cancelacion_exacta_en_todas_las_permutaciones` |
| 2. Mitades en ambos signos y justo por debajo | `ac_02_promedio_entregado_y_extremos_exactos` |
| 3. Límites de valor, prioridad y mensajes | `ac_08_rechaza_valores_inexactos_con_el_motivo` |
| 4. Cuatro resultados frente al mínimo de tres | `ac_07_motivos_y_limite_inclusivo_del_minimo` |
| 5. Cero, marca parcial sin lecturas y mínimo del día | `ac_06_las_cifras_del_dia_no_exigen_el_minimo_del_periodo` |
| 6. Cuatro posiciones de hoy respecto al período | `ac_09_lecturas_y_marcas_fuera_del_tramo_no_influyen` |
| 7. Duplicados a través del cambio de mes | `ac_03_presion_de_dos_meses_con_lecturas_repetidas` |
| 8. Extremos del calendario | `ac_09_periodos_cortos_en_los_extremos_del_calendario`, con final superior `NaiveDate::MAX.pred_opt()` |
| 9. Igualdad exacta y redondeo cercano | `ac_03_igualdad_del_promedio_conserva_fracciones_y_millonesimas` y `ac_02_promedio_entregado_y_extremos_exactos` |
| 10. Veinte mil lecturas en ambos límites | `ac_03_muchas_lecturas_en_los_limites` |
| 11. Precisión en magnitudes grandes y flotantes calculados | `ac_08_rechaza_valores_inexactos_con_el_motivo` |
| 12. Varias lecturas del mismo día parcial | `ac_04_el_dia_parcial_resume_todas_sus_lecturas` |
| 13. Media apenas por debajo de la mitad | `ac_02_promedio_entregado_y_extremos_exactos` |
| 14. Cancelación que conserva la millonésima | `ac_03_igualdad_del_promedio_conserva_fracciones_y_millonesimas` |
| 15. Medias exactas distintas con igual entrega grande | `ac_03_igualdad_del_promedio_conserva_fracciones_y_millonesimas` |
| 16. Lecturas parciales fuera del tramo y motivo SinDatos | `ac_09_lecturas_y_marcas_fuera_del_tramo_no_influyen` |

## Supuestos que requieren decisión

- **Visible.** D-05 y D-06 siguen pendientes de confirmación del dueño en el PR según la historia. Las pruebas aplican las opciones registradas de excluir fechas futuras y rechazar valores fuera de los límites.
- **Interno.** El contrato pide mensajes en español sin fijar su texto. La prueba comprueba la variante, que Display tenga contenido y que Display y Debug omitan la representación original de los valores finitos rechazados. Se propone verificar el idioma al revisar la implementación.

## RED confirmado

`CI=1 bash ci/run-verify.sh red . specs/EN-012/*.verify` usa el modo de CI del ejecutor. Los nueve comandos son locales y no arrancan servidores.

```text
── specs/EN-012/EN-012-AC-01.verify (red)
   │ warning: unused workspace dependency `chrono-tz`
   │   --> Cargo.toml:39:1
   │    |
   │ 39 | chrono-tz = "0.10"
   │    | ^^^^^^^^^
   │    |
   │    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
   │ help: consider removing the workspace dependency `chrono-tz`
   │ warning: unused workspace dependency `csv`
   │   --> Cargo.toml:40:1
   │    |
   │ 40 | csv = "1"
   │    | ^^^
   │    |
   │ help: consider removing the workspace dependency `csv`
   │ warning: workspace (manifest) generated 2 warnings
   │ error: no test target named `metricas` in `dominio` package
OK   [verify] specs/EN-012/EN-012-AC-01.verify (code 1)
── specs/EN-012/EN-012-AC-02.verify (red)
   │ warning: unused workspace dependency `chrono-tz`
   │   --> Cargo.toml:39:1
   │    |
   │ 39 | chrono-tz = "0.10"
   │    | ^^^^^^^^^
   │    |
   │    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
   │ help: consider removing the workspace dependency `chrono-tz`
   │ warning: unused workspace dependency `csv`
   │   --> Cargo.toml:40:1
   │    |
   │ 40 | csv = "1"
   │    | ^^^
   │    |
   │ help: consider removing the workspace dependency `csv`
   │ warning: workspace (manifest) generated 2 warnings
   │ error: no test target named `metricas` in `dominio` package
OK   [verify] specs/EN-012/EN-012-AC-02.verify (code 1)
── specs/EN-012/EN-012-AC-03.verify (red)
   │ warning: unused workspace dependency `chrono-tz`
   │   --> Cargo.toml:39:1
   │    |
   │ 39 | chrono-tz = "0.10"
   │    | ^^^^^^^^^
   │    |
   │    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
   │ help: consider removing the workspace dependency `chrono-tz`
   │ warning: unused workspace dependency `csv`
   │   --> Cargo.toml:40:1
   │    |
   │ 40 | csv = "1"
   │    | ^^^
   │    |
   │ help: consider removing the workspace dependency `csv`
   │ warning: workspace (manifest) generated 2 warnings
   │ error: no test target named `metricas` in `dominio` package
OK   [verify] specs/EN-012/EN-012-AC-03.verify (code 1)
── specs/EN-012/EN-012-AC-04.verify (red)
   │ warning: unused workspace dependency `chrono-tz`
   │   --> Cargo.toml:39:1
   │    |
   │ 39 | chrono-tz = "0.10"
   │    | ^^^^^^^^^
   │    |
   │    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
   │ help: consider removing the workspace dependency `chrono-tz`
   │ warning: unused workspace dependency `csv`
   │   --> Cargo.toml:40:1
   │    |
   │ 40 | csv = "1"
   │    | ^^^
   │    |
   │ help: consider removing the workspace dependency `csv`
   │ warning: workspace (manifest) generated 2 warnings
   │ error: no test target named `metricas` in `dominio` package
OK   [verify] specs/EN-012/EN-012-AC-04.verify (code 1)
── specs/EN-012/EN-012-AC-05.verify (red)
   │ warning: unused workspace dependency `chrono-tz`
   │   --> Cargo.toml:39:1
   │    |
   │ 39 | chrono-tz = "0.10"
   │    | ^^^^^^^^^
   │    |
   │    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
   │ help: consider removing the workspace dependency `chrono-tz`
   │ warning: unused workspace dependency `csv`
   │   --> Cargo.toml:40:1
   │    |
   │ 40 | csv = "1"
   │    | ^^^
   │    |
   │ help: consider removing the workspace dependency `csv`
   │ warning: workspace (manifest) generated 2 warnings
   │ error: no test target named `metricas` in `dominio` package
OK   [verify] specs/EN-012/EN-012-AC-05.verify (code 1)
── specs/EN-012/EN-012-AC-06.verify (red)
   │ warning: unused workspace dependency `chrono-tz`
   │   --> Cargo.toml:39:1
   │    |
   │ 39 | chrono-tz = "0.10"
   │    | ^^^^^^^^^
   │    |
   │    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
   │ help: consider removing the workspace dependency `chrono-tz`
   │ warning: unused workspace dependency `csv`
   │   --> Cargo.toml:40:1
   │    |
   │ 40 | csv = "1"
   │    | ^^^
   │    |
   │ help: consider removing the workspace dependency `csv`
   │ warning: workspace (manifest) generated 2 warnings
   │ error: no test target named `metricas` in `dominio` package
OK   [verify] specs/EN-012/EN-012-AC-06.verify (code 1)
── specs/EN-012/EN-012-AC-07.verify (red)
   │ warning: unused workspace dependency `chrono-tz`
   │   --> Cargo.toml:39:1
   │    |
   │ 39 | chrono-tz = "0.10"
   │    | ^^^^^^^^^
   │    |
   │    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
   │ help: consider removing the workspace dependency `chrono-tz`
   │ warning: unused workspace dependency `csv`
   │   --> Cargo.toml:40:1
   │    |
   │ 40 | csv = "1"
   │    | ^^^
   │    |
   │ help: consider removing the workspace dependency `csv`
   │ warning: workspace (manifest) generated 2 warnings
   │ error: no test target named `metricas` in `dominio` package
OK   [verify] specs/EN-012/EN-012-AC-07.verify (code 1)
── specs/EN-012/EN-012-AC-08.verify (red)
   │ warning: unused workspace dependency `chrono-tz`
   │   --> Cargo.toml:39:1
   │    |
   │ 39 | chrono-tz = "0.10"
   │    | ^^^^^^^^^
   │    |
   │    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
   │ help: consider removing the workspace dependency `chrono-tz`
   │ warning: unused workspace dependency `csv`
   │   --> Cargo.toml:40:1
   │    |
   │ 40 | csv = "1"
   │    | ^^^
   │    |
   │ help: consider removing the workspace dependency `csv`
   │ warning: workspace (manifest) generated 2 warnings
   │ error: no test target named `metricas` in `dominio` package
OK   [verify] specs/EN-012/EN-012-AC-08.verify (code 1)
── specs/EN-012/EN-012-AC-09.verify (red)
   │ warning: unused workspace dependency `chrono-tz`
   │   --> Cargo.toml:39:1
   │    |
   │ 39 | chrono-tz = "0.10"
   │    | ^^^^^^^^^
   │    |
   │    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
   │ help: consider removing the workspace dependency `chrono-tz`
   │ warning: unused workspace dependency `csv`
   │   --> Cargo.toml:40:1
   │    |
   │ 40 | csv = "1"
   │    | ^^^
   │    |
   │ help: consider removing the workspace dependency `csv`
   │ warning: workspace (manifest) generated 2 warnings
   │ error: no test target named `metricas` in `dominio` package
OK   [verify] specs/EN-012/EN-012-AC-09.verify (code 1)
AES verify (red): OK
```

`BASE_REF=origin/dev bash ci/aes-guard.sh --helpers`

```text
AES guard (tests): including uncommitted work.
AES guard (tests): OK
```
