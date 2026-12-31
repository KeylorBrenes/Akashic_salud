# TASK-001 — Los archivos de ejemplo del reloj, con sus diez casos raros

- **Historia:** EN-008
- **Track:** T2
- **Estado:** Ready
- **Agente:** programmer
- **Nivel de modelo:** estándar
- **Datos que ve el rol:** solo código y el contrato. Ningún dato real: `context/` no se lee, aunque se encuentre
- **Depende de:** none
- **Prueba:** none
- **Riesgo:** Medio
- **Ciclos FAIL acumulados:** 0 / 3

## Objetivo y resultado esperado
`fuentes/tests/ejemplos/` cumple el contrato de `plan.md` y AC-01 a AC-07 quedan en verde.

## Alcance
Los 25 CSV, `catalogo.json` y `LEEME.md`.

## Fuera de alcance
- Código de Salud, ayudantes en Rust para leer los ejemplos y traductores.
- El programa con que se generen los archivos: no se entrega.
- FIT, TCX, GPX, KML, archivos dañados y otros casos raros.
- `Cargo.toml`, `Cargo.lock`, `tests/acceptance/`, `specs/`, `ci/` y `docs/`.

## Criterios que pone en verde
Todos: es la única tarea del ítem, así que no lleva `.criteria`.

## Contexto técnico
El contrato de `plan.md`. `tests/acceptance/support/ejemplos.ts` y `tests/acceptance/ejemplos/EN-008.spec.ts` dicen qué se comprueba.

## Superficie de cambio
`specs/EN-008/TASK-001.scope`.

## Restricciones y permisos
- **Todos los valores se inventan.** No se busca ni se abre ninguna muestra real (`context/`, Google Drive u otra carpeta de la máquina).
- Los `:` de un nombre se guardan como `-`: el disco del dueño no los admite. El nombre verdadero va en el catálogo.
- `LEEME.md` y `catalogo.json` no escriben ningún año distinto de 2019 ni coordenadas: la prueba los rechaza.
- Sin dependencias nuevas.

## Nota de diseño

### Piezas
| Pieza | Nueva | Responsabilidad |
|---|---|---|
| `health_sync/<carpeta>/*.csv` | sí | Los datos, con la forma del contrato |
| `catalogo.json` | sí | Qué archivo muestra cada caso y su nombre en Drive |
| `LEEME.md` | sí | Explicar a una persona qué son, que son inventados, cómo se piden por el `id` del caso, por qué hay `-` en vez de `:` y cómo se agrega un caso. No repite la tabla de casos: remite al catálogo |

### Patrón (nivel 2)
**Ninguno.** Son archivos quietos. Quien los usa lee el catálogo y abre la ruta.

### Lo que no se hace
- No se entrega un generador: habría que mantenerlo, y los archivos se leen a ojo. Se puede usar un programa desechable en la carpeta temporal, fuera del repositorio.
- No se crea un paquete ni un módulo de Rust para abrirlos: lo decide la primera historia que los use (US-134).
- No se escriben resultados esperados (totales, duraciones): cada historia trae los suyos.
- No se agregan campos al catálogo ni archivos fuera de la lista.

### Nivel 1 donde no es obvio
- **Una sola verdad por señal:** se inventa el mes y de ahí se copian las filas del semanal y de los diarios. Así no pueden contradecirse. En sueño, se inventan los bloques y de ahí salen el semanal y los diarios.
- **Que parezca de una persona:** el pulso es más bajo de noche y sube de día; los pasos van entre las 06:00 y las 22:00; los valores varían de un día a otro y no siguen una secuencia evidente. Los minutos tampoco se repiten todos los días.
- **Actividad de 17 columnas:** distancia, tiempo, pasos y calorías creíbles entre sí, con las dos velocidades en `0.0`.
- **`que_mirar`** dice en una frase qué se ve y dónde: por ejemplo, la hora de los dos inicios de la noche. Lenguaje sencillo, en español.

### Pruebas que la tarea obliga a cambiar
Ninguna.

### Propiedades
Las del contrato, sobre todos los archivos, en la prueba de QA. No hay código que normalice o lea datos, así que no hay pruebas técnicas aparte.

### ¿Cambia el catálogo de diseño?
Sí, al cierre (lista en `plan.md`).

## Comandos exactos de validación
```
bash .claude/scripts/aes-lock.sh servers -- npm --prefix tests/acceptance test -- --grep "@EN-008(?![\w-])"
bash ci/validate.sh
```

## Pruebas de regresión afectadas
Ninguna: no cambia código.

## Presupuesto
- **Producción:** 10
- **Pruebas:** 2300 (son datos: unas 2.000 filas, el catálogo y su explicación)

## Plan de commits
1. `test(EN-008): ejemplos de pulso, pasos y oxígeno`
2. `test(EN-008): ejemplos de sueño y actividades`
3. `docs(EN-008): catálogo y explicación de los ejemplos`

## Condición de terminado
Los comandos de validación en verde y el informe con su salida.
