# TASK-001 — Salud decide qué dato es nuevo, cuál corrige y cuál se repite

- **Historia:** EN-003
- **Track:** T3
- **Estado:** Ready
- **Agente:** programmer
- **Nivel de modelo:** estándar
- **Datos que ve el rol:** solo código
- **Depende de:** none
- **Prueba exigida:** none
- **Riesgo:** Alto
- **Ciclos FAIL acumulados:** 0 / 3

## Objetivo y resultado esperado
`dominio::lecturas` recibe las lecturas de un archivo y lo que ya estaba guardado, y responde qué hay que escribir y cuántas fueron nuevas, corregidas o repetidas. Cumple las reglas 1 a 7 y 9 de `plan.md`.

## Alcance
El módulo puro y sus pruebas.

## Fuera de alcance
- La base de datos, la transacción, el turno y leer lo guardado (TASK-002).
- El sueño: se rechaza (EN-004).
- Cambiar `dominio::fuentes`.

## Criterios que pone en verde
`none`: pone en verde las pruebas técnicas de la nota. Los criterios los cierra TASK-002.

## Contexto técnico
`plan.md` ("Reglas"), `docs/architecture.md` ("Al guardar") y `docs/design-catalog.md`.

## Superficie de cambio
`specs/EN-003/TASK-001.scope`.

## Restricciones y permisos
Sin dependencias nuevas. `dominio/` no nombra marcas ni lee el reloj.

## Nota de diseño

### Piezas
| Pieza | Nueva | Responsabilidad |
|---|---|---|
| `dominio/src/lib.rs` | existe | Una línea: `pub mod lecturas;` |
| `dominio/src/lecturas/mod.rs` | sí | Declara los dos archivos privados y reexporta su contenido |
| `dominio/src/lecturas/registro.rs` | sí | Convierte una `Lectura` en los registros con que se guarda |
| `dominio/src/lecturas/fusion.rs` | sí | Decide qué registros se escriben y cuenta el resultado |

### Contrato entre las dos tareas
```rust
/// Cada cosa que se guarda con su propia fecha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Campo {
    Pulso, Oxigeno, Pasos, Actividad,
    ActividadDistancia, ActividadCalorias, ActividadPasos,
    ActividadPulsoPromedio, ActividadPulsoMaximo,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Clave {
    pub dispositivo: Dispositivo,
    pub campo: Campo,
    pub instante: chrono::DateTime<chrono::Utc>, // truncado al microsegundo
}

#[derive(Debug, Clone, Copy)]
pub enum Contenido {
    Valor(f64),                                 // pulso, oxígeno y cada cifra
    Pasos { fin: Momento, pasos: u32 },
    Actividad { fin: Momento, tipo: TipoActividad },
}

#[derive(Debug, Clone)]
pub struct Registro {
    pub clave: Clave,
    pub desfase: chrono::FixedOffset,           // la del inicio
    pub contenido: Contenido,
    pub fecha: Momento,                         // la del archivo, truncada
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Rechazo { SenalNoAdmitida(Senal), DatoInvalido(DatoInvalido) }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Guardado { pub nuevas: usize, pub corregidas: usize, pub repetidas: usize }

#[derive(Debug, Clone, Default)]
pub struct Fusion { pub escribir: Vec<Registro>, pub resultado: Guardado }

/// Los registros de cada lectura; el primero es el principal: el que dice si el dato ya estaba.
pub fn registros(lecturas: &[Lectura], fecha: Momento) -> Result<Vec<Vec<Registro>>, Rechazo>;

/// `previos`: lo guardado con esas claves.
pub fn fusionar(previos: &HashMap<Clave, Registro>, entrantes: Vec<Vec<Registro>>) -> Fusion;
```

### Patrón (nivel 2)
Ninguno. **Un registro por cifra de actividad** es una decisión de datos: cada cifra necesita su fecha para que el orden de llegada no cambie el resultado, y así pulso, pasos y cifras siguen una sola regla.

### Nivel 1 donde no es obvio
- **Truncar** (`SubsecRound::trunc_subsecs(6)`) se hace una vez, en `registros`: inicio, fin y fecha. Nadie más trunca. Si el fin truncado no es posterior al inicio truncado, `Rechazo::DatoInvalido(PeriodoInvertido)`. Se devuelve el primer rechazo del lote.
- **Comparar contenido:** `==` entre dos `Momento` ignora la diferencia horaria. Hay una función propia, `mismo_contenido(a, b)`, que compara el desfase del inicio, y del fin tanto el instante como el desfase. Por eso `Contenido` y `Registro` no derivan `PartialEq`. En las cifras de una actividad no se compara el desfase: el que cuenta es el del registro principal.
- **La regla vive en un solo lugar:** `gana(entrante, guardado) = entrante.fecha >= guardado.fecha`.
- **`fusionar`:**
  1. Se parte de `previos` y se aplica cada registro entrante en orden. Si no había, entra; si gana y cambia el contenido o la fecha, reemplaza; si no, se queda el que estaba.
  2. `escribir` lleva, una sola vez por clave, el estado final de cada registro que entró o reemplazó a otro. Su orden es el de la primera aparición de la clave.
  3. El conteo se hace por **dato** (la clave del registro principal), comparando `previos` con el estado final de **todos** sus registros, también los que solo aparecen en una repetición dentro del lote: principal ausente antes → nueva; algún contenido cambió o se agregó una cifra → corregida; nada cambió → repetida. Las demás apariciones del mismo dato en el lote suman repetidas.
- Si el lote cambia un valor y luego lo devuelve al de antes, con la misma fecha, el contenido no cambió: es repetida.
- Una cifra `None` no produce registro.
- `Rechazo::SenalNoAdmitida` se escribe "todavía no se guarda: sueño", con el nombre de la señal.

### Lo que no se hace
- No hay trait de almacén ni genéricos sobre la señal.
- No se detectan períodos que se cruzan.
- No se guarda el valor reemplazado: el historial es EN-014 y el original, EN-002.
- `Registro` no lleva la vía ni el archivo: son del lote y los pone TASK-002.
- `dominio::fuentes` no cambia ni se le agrega `Hash` a ningún tipo.

### Pruebas que la tarea obliga a cambiar
Ninguna.

### ¿Cambia el catálogo?
Sí, al cierre.

## Comandos exactos de validación
```
cargo test -p dominio lecturas
bash ci/validate.sh
```

## Pruebas de regresión afectadas
Ninguna: es un módulo nuevo.

## Pruebas técnicas que pide la nota
En `#[cfg(test)]` de cada archivo.

| Pieza | Casos |
|---|---|
| `registros` | Cada señal con su campo; actividad con todas, algunas y ninguna cifra, y con una cifra en 0; sueño entre lecturas buenas → error; período de pasos y de actividad que queda vacío al truncarlo → error; instantes con nanosegundos, también antes de 1970, truncados hacia el pasado; dos diferencias horarias del mismo instante dan la misma clave |
| `fusionar` | Fecha anterior, igual y posterior, con igual y con otro contenido; el contraejemplo A(1), A(3), B(2) → A; cambio solo de diferencia horaria, del inicio y del fin; repetidos dentro del lote, iguales y distintos; archivo viejo que completa una cifra; cifra ausente que no borra |
| Propiedades (`proptest`) | Con fechas distintas, el orden de los lotes no cambia el estado final, comparado con un modelo que toma la mayor fecha por clave; aplicar dos veces el mismo lote deja `escribir` vacío y todo repetido; el conteo suma las lecturas; ninguna clave se pierde |

## Presupuesto
- **Producción:** 200 (registro 110, fusión 85, resto 5)
- **Pruebas:** 300

## Plan de commits
1. `feat(EN-003): registros con que se guarda una lectura` — y sus pruebas
2. `feat(EN-003): decidir qué dato gana y contar el resultado` — y sus pruebas

Cada commit compila y pasa sus pruebas.

## Condición de terminado
Los comandos de validación en verde y el informe con su salida.
