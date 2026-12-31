# Plan técnico — EN-003

- **Historia:** [EN-003](EN-003.md)
- **Contorno estructural:** `dominio::fuentes` y `servidor::base` en `c6625da`. `migrations/` no tiene ninguna migración: esta trae la primera.

## Contrato de interfaz
Biblioteca de Rust, sin API. Todo lo que usa la prueba de aceptación es público en `servidor::lecturas`; los datos son los de `dominio::fuentes`.

```rust
// servidor::lecturas

/// Guarda las lecturas de un archivo: todas o ninguna. `fecha` es la del archivo original.
pub async fn guardar(base: &BaseDeDatos, lote: &Lote, fecha: Momento)
    -> Result<Guardado, ErrorLecturas>;

/// Lo guardado de una señal que empieza en [desde, hasta), por momento y luego por dispositivo.
pub async fn guardadas(base: &BaseDeDatos, senal: Senal, desde: Momento, hasta: Momento)
    -> Result<Vec<Guardada>, ErrorLecturas>;

#[derive(Debug, Clone, PartialEq)]
pub struct Guardada { pub lectura: Lectura, pub origen: Origen }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origen { pub via: String, pub archivo: String, pub fecha: Momento }

#[derive(Debug, thiserror::Error)]
pub enum ErrorLecturas {
    /// Hoy, solo Senal::Sueno (llega con EN-004). También al leer.
    SenalNoAdmitida(Senal),
    /// Un período que queda vacío al truncarlo (regla 2).
    DatoInvalido(DatoInvalido),
    Base(ErrorBase),
    /// La base tiene algo que Salud no pudo escribir.
    Corrupta(&'static str),
}

// dominio::lecturas (reexportado por servidor::lecturas)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Guardado { pub nuevas: usize, pub corregidas: usize, pub repetidas: usize }
```

Ya existe en `servidor::base::base_de_datos`, y aplica las migraciones sola en el primer uso:
`pub fn nueva(opciones: PgConnectOptions, plazo: Duration) -> BaseDeDatos` (no es `async` ni devuelve `Result`).

### Reglas
1. **Identidad:** dispositivo (nombre exacto), señal e instante de inicio. La diferencia horaria no cuenta: `08:00-06:00` y `14:00Z` son el mismo instante. El fin de un período no cuenta.
2. **Precisión:** el microsegundo. Los instantes se truncan hacia el pasado antes de comparar y de guardar. Un período que así queda vacío rechaza el archivo entero con `DatoInvalido(PeriodoInvertido)`, aunque el archivo sea más viejo que lo guardado.
3. **Quién gana:** el dato entrante reemplaza al guardado si su `fecha` es igual o posterior. Si es anterior, no cambia nada.
4. **Un dato repetido en un archivo más reciente** toma la fecha y el origen de ese archivo, aunque el valor sea igual. Con la misma fecha y el mismo contenido, no se escribe nada.
5. **Actividad:** tipo y fin van juntos y siguen la regla 3. Cada cifra del resumen la sigue **por separado**, con su propia fecha. Una cifra ausente nunca reemplaza a una presente; un archivo más viejo sí completa una que falta. El origen que se devuelve es el del tipo y el fin. La fecha de un origen se devuelve en UTC.
6. **Repetidos dentro de un lote:** se aplican en orden; con la misma fecha, vale el último.
7. **Conteo:** `nuevas + corregidas + repetidas == lote.lecturas.len()`. Por cada dato distinto se compara lo guardado antes y después del archivo: no estaba → nueva; cambió lo que se lee (valor, fin, tipo, una cifra o la diferencia horaria) → corregida; si no → repetida. Las demás apariciones del mismo dato en el lote son repetidas.
8. **Todo o nada:** una transacción por archivo. Si falla, o se cancela, no queda nada. Una señal no admitida o un período vacío se detectan antes de tocar la base; si hay varios, se informa el primero del lote.
9. **Lote vacío:** `Ok` con ceros.
10. **A la vez:** los guardados se hacen de uno en uno, también entre procesos. Quien espera más de 10 segundos recibe `ErrorLecturas::Base` y puede repetir.
11. Ningún `Display` lleva valores, nombres de archivo ni de dispositivo, tampoco si los trae el mensaje de la base: la causa queda en `source()`.
12. `hasta <= desde` → lista vacía.

### Tabla `lecturas`
Es contrato solo para provocar fallos en las pruebas (por ejemplo, con un disparador que falle en una fila). Columnas: `dispositivo`, `campo`, `momento`, `desfase_s`, `fin`, `fin_desfase_s`, `valor`, `tipo`, `via`, `archivo`, `fecha_archivo`. Clave primaria: `(dispositivo, campo, momento)`. `campo` vale `pulso`, `oxigeno`, `pasos`, `actividad`, `actividad_distancia`, `actividad_calorias`, `actividad_pasos`, `actividad_pulso_promedio` o `actividad_pulso_maximo`. Los resultados se comprueban con `guardadas`, no leyendo la tabla.

### Cómo se comprueba (D-07)
- La prueba de QA es `tests/acceptance/lecturas/lecturas.rs`, con los módulos que necesite en la misma carpeta. Usa lo público de `servidor` y `dominio`, más `chrono`, `proptest`, `sqlx` y `tokio`. Cada función empieza con su criterio: `ac_01_…`.
- Cada prueba tiene su base: `#[sqlx::test(migrations = false)]` recibe `(_: PgPoolOptions, opciones: PgConnectOptions)` y con ellas se crea `BaseDeDatos`. La base la levanta `bash ci/postgres.sh`.
- El programador la conecta en `servidor/Cargo.toml`, sin copiarla: `[[test]] name = "lecturas"`, `path = "../tests/acceptance/lecturas/lecturas.rs"`.
- Un comando por criterio, `specs/EN-003/EN-003-AC-0N.verify`, con la forma de los de EN-006: llama a `bash ci/postgres.sh`, corre `cargo test -p servidor --locked --test lecturas ac_0N_` y falla si no corrió ninguna prueba o si el `[[test]]` no apunta a ese archivo.
- Antes del código, RED es "el `[[test]]` todavía no existe". QA compila su prueba en una carpeta temporal contra una copia del contrato con cuerpos `todo!()`.

## Corte vertical
La regla en `dominio/src/lecturas/`, la primera migración y `servidor/src/lecturas/`. Sin rutas.

## Tareas
| ID | Resultado | Criterios que pone en verde | Depende de | Presupuesto de producción | Superficie | Agente |
|---|---|---|---|---|---|---|
| TASK-001 | La regla que decide qué es nuevo, qué corrige y qué se repite | `none` | ninguna | 200 | `TASK-001.scope` | programmer |
| TASK-002 | Guardar y volver a leer, en una transacción | Todos | TASK-001 | 280 | `TASK-002.scope` | programmer |

## Riesgos técnicos
- Es la primera consulta `query!`: la tarea genera `.sqlx/` con `sqlx-cli` 0.9.1, ya instalado en la máquina. La CI compila con `SQLX_OFFLINE`.
- `dominio/src/lib.rs` también lo toca EN-012: se une solo (`AES_UNION_RE`).
- Un mes de pulso son unas 8.000 filas. Se escriben por arreglos (`UNNEST`), no una por una.

## Para consolidar al cierre
- Catálogo: la primera consulta `query!`, el turno con `pg_advisory_xact_lock`, la regla de fusión en `dominio` y una fila por cifra de actividad.
- Notas del backlog: US-041 (la fusión ya está), EN-004 (agrega el sueño a `guardar`), US-089 (dos relojes se distinguen por dispositivo).

## Riesgo y comprobaciones independientes (05 §3.1)
- **Dominios:** estado y validación. `boundary` no aplica: no se lee ningún formato.
- **Propiedades:**

| Criterio | Invariante | Dominio generado | Oráculo independiente |
|---|---|---|---|
| AC-01, AC-03 | Con fechas distintas, el estado final no depende del orden de los archivos | Listas de archivos con pocos instantes, para que choquen, permutadas | Modelo simple: por cada dato, el valor del archivo con mayor fecha |
| AC-04 | Igual, cifra por cifra | Actividades con cifras presentes o ausentes, permutadas | Por cada cifra, la presente con mayor fecha |
| AC-01 | Guardar dos veces seguidas lo mismo no cambia nada, y la segunda vez todo es repetido | Cualquier lote | El estado de la primera vez |
| AC-05 | Ningún guardado reduce los datos guardados | Secuencias de lotes | El conjunto de claves ya vistas |
| AC-01 | nuevas + corregidas + repetidas = lecturas del lote | Lotes con repetidos dentro | La longitud del lote |
| AC-06 | Un guardado que falla no cambia lo que se lee | Lote y fila en que falla | La lectura de antes |

- **Contraejemplo que debe fallar:** guardar valor A con fecha 1, A con fecha 3 y B con fecha 2. Si no se anota la fecha 3, queda B.
- **P3 (fuzzing):** no aplica: no hay lector de archivos.
- **Mutación tras GREEN:** `>=` por `>` y por `<=` en la regla 3; no anotar la fecha de un repetido; una sola fecha por actividad; quitar la transacción; quitar el turno.
- **Pruebas reservadas (T3, D-08):** variantes de AC-03, AC-04 y AC-06 con otros datos. Las corre el verificador en una copia desechable; no están en el repositorio.
- **Pasadas independientes:** 8, 6 y 7 casos (Claude Sonnet 5.6, esfuerzo medio), sin contradicciones: 16 van a la prueba de QA y 5 quedan reservados. El caso del período vacío en un archivo más viejo precisó las reglas 2 y 8.
