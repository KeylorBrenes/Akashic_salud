# TASK-001 — Un solo cálculo de cifras por período y por día

- **Historia:** EN-012
- **Track:** T2
- **Estado:** Ready
- **Agente:** programmer
- **Nivel de modelo:** estándar
- **Datos que ve el rol:** solo código
- **Depende de:** none
- **Proof:** none
- **Riesgo:** Medio
- **Ciclos FAIL acumulados:** 0 / 3

## Objetivo y resultado esperado
`dominio::metricas` cumple el contrato de `plan.md` y AC-01 a AC-09 quedan en verde.

## Alcance
Los valores exactos, las cifras, el resumen de un período y la conexión de la prueba de QA en `dominio/Cargo.toml`.

## Fuera de alcance
- Agrupar por semana o mes, comparar períodos, series, rutas y JSON (US-143).
- Métricas de una sección concreta y la regla de qué día es parcial.
- `servidor/`, `fuentes/`, `migrations/`, `tests/acceptance/`, `specs/` y `ci/`.

## Criterios que pone en verde
Todos: es la única tarea del ítem, así que no lleva `.criteria`.

## Contexto técnico
El contrato y las reglas 1 a 9 de `plan.md`, y `docs/design-catalog.md`. Los días salen de `dominio::fechas`.

## Superficie de cambio
`specs/EN-012/TASK-001.scope`.

## Restricciones y permisos
Sin dependencias nuevas: `chrono`, `thiserror` y `proptest` ya están en `dominio`. `Cargo.lock` no cambia.

## Nota de diseño

### Piezas
| Pieza | Nueva | Responsabilidad |
|---|---|---|
| `dominio/src/lib.rs` | existe | Una línea: `pub mod metricas;` |
| `dominio/src/metricas/mod.rs` | sí | Declara los archivos privados y reexporta su contenido: por fuera se ve un módulo plano |
| `dominio/src/metricas/valor.rs` | sí | Un valor medido, exacto: `Valor` y `ValorInvalido` |
| `dominio/src/metricas/cifras.rs` | sí | Las cifras de un grupo de valores: `Promedio`, `Cifras` y su cálculo |
| `dominio/src/metricas/resumen.rs` | sí | Qué días y qué lecturas cuentan: `Medida`, `Motivo`, `Faltante`, `EstadoDia`, `DiaResumido`, `ConteoDias`, `Resumen` y `resumir` |
| `dominio/Cargo.toml` | existe | Conecta la prueba de QA: `[[test]]` con `name = "metricas"` y `path = "../tests/acceptance/metricas/resumen.rs"` |

### Patrón (nivel 2)
Ninguno. Son funciones puras y un tipo que solo existe si es válido (catálogo, EN-005): `Valor`.

### Nivel 1 donde no es obvio
- **`Valor` guarda millonésimas en un `i64`.** `nuevo` comprueba, en este orden: que sea finito; que su valor absoluto no pase de 1e9; y que tenga seis decimales como máximo. Para lo último calcula `m = (valor * 1e6).round()` y acepta solo si `m / 1e6 == valor`. Con ese límite, `m` cabe exacto en un `f64` y la división devuelve el `f64` más cercano al decimal, el mismo que da leer su texto. `valor()` hace esa división. La conversión de `f64` a `i64` va una sola vez, después de comprobar el rango.
- **Un solo cálculo de cifras.** Una función `pub(super)` en `cifras.rs` recibe un iterador de `Valor` y devuelve `Option<Cifras>`: `None` si está vacío. La usan el período y cada día.
- **`Promedio` guarda la suma (`i128`) y la cantidad (`usize`, nunca 0).** No divide hasta `entregado()`. Con el límite de `Valor`, la suma no se desborda con ninguna cantidad que quepa en memoria.
- **`entregado()`** redondea una sola vez, con enteros: centésimas = suma / (cantidad × 10.000), con la mitad exacta alejándose de cero; después divide entre 100,0. No usa `f64::round` ni pasa por un promedio en decimales.
- **La igualdad de `Promedio`** se escribe a mano con multiplicación cruzada en `i128`: 1/2 es igual a 2/4. Para que no se desborde con ninguna entrada construible, reduce antes cada fracción o compara cociente y resto; no multiplica sin comprobar.
- **`resumir`** agrupa las medidas por día en un `BTreeMap` y recorre los días una sola vez. No vuelve a buscar en toda la lista de medidas por cada día: un año de pulso trae unas 95.000. El recorrido termina bien aunque el último día sea `NaiveDate::MAX`: usa `succ_opt` o `iter_days` con `take_while`, sin sumar un día a ciegas.
- **Las cifras del período salen de las medidas** de los días completos, nunca de las cifras de cada día.
- **`Faltante`:** `SinDatos` si no hay ninguna lectura en los días de la lista; `SoloParciales` si las hay pero ninguna de un día completo; `Pocas` si las de días completos no llegan a `minimo`.
- **Tiempo:** `hoy` llega como parámetro.
- **Mensajes:** `ValorInvalido` usa `thiserror`, en español y sin el valor.

### Lo que no se hace
- No hay trait `Metrica`, ni nombre, unidad o catálogo de métricas: llegan con US-143, que es quien los entrega.
- No se agrega una biblioteca de decimales: los enteros bastan y no tocan `Cargo.lock`.
- No hay `From`, `Default`, `serde` ni operaciones (`Add`, `Sum`) en los tipos: nadie los usa. Tampoco un método que entregue el promedio sin recortar ni la diferencia entre dos: la trae US-143.
- `Promedio` no se construye fuera del módulo ni se convierte en `Valor`: así un promedio no se vuelve a promediar.
- No se limita el largo del período ni se registra nada.
- No se reconocen lecturas duplicadas (EN-003).
- `Valor` no se une con los `f64` de `dominio::fuentes`: la sección que resuma pulso hará el paso (US-032).
- La prueba de QA no se copia ni se edita. Si no compila contra el contrato, es un BLOCKED.

### Pruebas que la tarea obliga a cambiar
Ninguna: no hay código que use este módulo.

### ¿Cambia el catálogo?
Sí, al cierre (lista en `plan.md`).

## Comandos exactos de validación
```
cargo test -p dominio
cargo test -p dominio --test metricas
bash ci/run-verify.sh green origin/dev specs/EN-012/*.verify
bash ci/validate.sh
```

## Pruebas de regresión afectadas
Ninguna. EN-005 y EN-006 no cambian.

## Pruebas técnicas que pide la nota
Las que la prueba de QA no ve o que protegen un límite, en `#[cfg(test)]` de cada archivo. No se repiten los ejemplos de los criterios.

| Pieza | Casos |
|---|---|
| `Valor` | `proptest`: todo entero de millonésimas del rango va y vuelve; cualquier `f64` se acepta solo si vuelve idéntico. El vecino siguiente de ±1e9, `f64::MIN_POSITIVE`, −0.0. Prioridad de los errores: infinito y un valor fuera de rango con decimales |
| `Promedio` | `proptest`: `entregado()` contra la cota con enteros del plan, con negativos. Mitades exactas a cada lado de cero. Igualdad: 1/2 y 2/4, y sumas grandes sin desbordarse |
| `resumir` | Período que termina en el último día que `Periodo` admite; los tres conteos suman los días |

## Presupuesto
- **Producción:** 190 (valor 45, cifras 55, resumen 85, resto 5)
- **Pruebas:** 130, sin contar la de QA

## Plan de commits
1. `feat(EN-012): valores exactos para calcular` — y sus pruebas
2. `feat(EN-012): promedio, mínimo, máximo y cantidad` — y sus pruebas
3. `feat(EN-012): resumen de un período por días` — y sus pruebas; con la conexión de la prueba de QA en `dominio/Cargo.toml`

Cada commit compila sin avisos y pasa sus pruebas por separado (`bash ci/aes-each-commit.sh --now`). Una pieza que todavía no se usa fuera de su archivo entra en el commit que la usa.

## Condición de terminado
Los comandos de validación en verde y el informe con su salida.
