# Plan técnico — EN-012

- **Historia:** [EN-012](EN-012.md)
- **Contorno usado:** `dominio/src/` en `c6625da`: `fechas` y `fuentes`. No hay código de métricas.

## Contrato de interfaz
Biblioteca de Rust, sin rutas. Todo es público en `dominio::metricas` (módulo plano). `Periodo` es `dominio::fechas::Periodo`.

```rust
/// Un valor medido, guardado exacto. Nunca se redondea.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Valor { /* privado: millonésimas enteras */ }
impl Valor {
    /// Acepta de −1.000.000.000 a 1.000.000.000, incluidos, con seis decimales como máximo.
    /// `-0.0` es 0.
    pub fn nuevo(valor: f64) -> Result<Self, ValorInvalido>;
    /// El mismo número que entró.
    pub fn valor(&self) -> f64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ValorInvalido {
    /// NaN o infinito.
    NoEsNumero,
    /// Pasa de mil millones, en positivo o en negativo.
    FueraDeRango,
    /// Trae más de seis decimales.
    DemasiadosDecimales,
}

/// Una lectura y el día de Costa Rica al que pertenece (`dominio::fechas::dia`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Medida { pub dia: NaiveDate, pub valor: Valor }

/// Promedio sin recortar. No se construye fuera del módulo ni se convierte en `Valor`.
#[derive(Debug, Clone, Copy)]
pub struct Promedio { /* privado: suma exacta y cantidad */ }
impl Promedio {
    /// Con dos decimales; la mitad exacta se aleja de cero. Solo para entregar, nunca para calcular.
    pub fn entregado(&self) -> f64;
}
// PartialEq y Eq a mano: dos promedios son iguales si valen lo mismo (1/2 == 2/4).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cifras { pub promedio: Promedio, pub minimo: Valor, pub maximo: Valor, pub cantidad: usize }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    /// Ninguna lectura en el período.
    SinDatos,
    /// Hay lecturas, todas de días parciales.
    SoloParciales,
    /// Hay lecturas que cuentan, pero menos de las que pide la métrica.
    Pocas,
}
/// Por qué no hay cifras. `hay`: lecturas que cuentan (0 en los dos primeros motivos).
/// `faltan`: cuántas más hacen falta (`minimo − hay`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Faltante { pub motivo: Motivo, pub hay: usize, pub faltan: usize }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoDia { Completo, Parcial, SinDatos }

/// `cifras` es `None` si y solo si `estado` es `SinDatos`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiaResumido { pub dia: NaiveDate, pub estado: EstadoDia, pub cifras: Option<Cifras> }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConteoDias { pub completos: usize, pub parciales: usize, pub sin_datos: usize }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resumen {
    pub cifras: Result<Cifras, Faltante>,
    pub conteo: ConteoDias,
    /// Un elemento por día del período hasta `hoy`, en orden.
    pub dias: Vec<DiaResumido>,
}

/// Único cálculo de promedio, mínimo, máximo y cantidad de Salud.
/// `parciales`: los días que la sección marca como parciales.
/// `minimo`: lecturas que pide la métrica para dar cifras.
pub fn resumir(
    periodo: &Periodo,
    hoy: NaiveDate,
    medidas: &[Medida],
    parciales: &BTreeSet<NaiveDate>,
    minimo: NonZeroUsize,
) -> Resumen;
```

Reglas:
1. Los días van de `periodo.desde()` al menor entre `periodo.hasta()` y `hoy`, incluidos. Si `hoy` es anterior a `desde`, no hay días y el resultado es `SinDatos`.
2. Una medida de un día que no está en esa lista se ignora. Un día en `parciales` que no está en la lista, también.
3. Un día sin medidas es `SinDatos`, aunque esté en `parciales`.
4. `Resumen::cifras` usa solo las medidas de los días completos. Cada medida pesa igual.
5. `DiaResumido::cifras` usa las medidas de ese día, también si es parcial, y no aplica `minimo`.
6. El resultado no depende del orden de `medidas`. Medidas repetidas cuentan cada una: reconocer duplicados es de EN-003.
7. `NoEsNumero` va antes que `FueraDeRango`, y este antes que `DemasiadosDecimales`.
8. Nada entra en pánico con ninguna entrada construible. El costo crece con los días del período: quien reciba la consulta limita su largo (US-143).
9. Los mensajes (`Display`) están en español y no llevan el valor (EN-007).

### Cómo se comprueba
Igual que EN-006:
- La prueba de QA es `tests/acceptance/metricas/resumen.rs`, una prueba de integración de Rust. Usa solo `dominio`, `chrono`, `proptest` y la biblioteca estándar. Cada función empieza con su criterio: `ac_01_…`. Puede repartirse en más archivos de esa carpeta con `mod`.
- El programador la conecta en `dominio/Cargo.toml`, sin copiarla: `[[test]] name = "metricas"`, `path = "../tests/acceptance/metricas/resumen.rs"`.
- Un comando por criterio, `specs/EN-012/EN-012-AC-0N.verify`: corre `cargo test -p dominio --locked --test metricas ac_0N_`. Falla si no corrió ninguna prueba o si el `[[test]]` no apunta a ese archivo.
- Antes del código, RED es "no hay una prueba con ese nombre". Para saber que la prueba compila contra el contrato, QA la compila en su carpeta temporal contra una copia del contrato con cuerpos `todo!()`, que no se entrega.

## Rebanada vertical
`dominio/src/metricas/`, su línea en `lib.rs` y la conexión de la prueba. Sin migración, sin rutas y sin cambios en `servidor` ni `fuentes`.

## Tareas
| ID | Resultado | Criterios que pone en verde | Depende de | Presupuesto de producción | Superficie | Agente |
|---|---|---|---|---|---|---|
| TASK-001 | El cálculo único de cifras por período y por día | Todos | none | 190 | `TASK-001.scope` | programmer |

## Riesgos técnicos y preguntas abiertas
- EN-003 y EN-008 están en curso y pueden tocar `lib.rs`: se une solo. EN-012 no cambia `Cargo.lock`.

## Para consolidar al cierre
- Catálogo: promedio, mínimo, máximo y cantidad solo por `dominio::metricas::resumir`; cálculo con enteros; un promedio no se convierte en `Valor`. Decidido no usar: biblioteca de decimales, trait `Metrica`.

## Riesgo y comprobaciones independientes (05 §3.1)
- **Señales:** `validation` (valores aceptados) y `boundary` (decimales, mitades y extremos). Sin estado, persistencia, reintentos ni concurrencia: son funciones puras.

| Criterio | Invariante, para cualquier entrada generada | Oráculo independiente |
|---|---|---|
| AC-08 | `Valor::nuevo(m / 10^6).valor()` devuelve el mismo `f64` para todo entero `m` del rango; un `f64` cualquiera se acepta solo si vuelve idéntico | Enteros: el generador parte de `m` |
| AC-01, AC-02 | `2 · abs(entregado · 100 · cantidad · 10^4 − suma) <= cantidad · 10^4`, y en el empate se aleja de cero | Aritmética `i128` sobre los `m` generados |
| AC-03 | Cualquier permutación da el mismo `Resumen` | El propio resultado |
| AC-04 a AC-06 | Cambiar las medidas de un día parcial no cambia `cifras` si hay suficientes; los tres conteos suman los días de la lista | Un modelo simple que filtra y cuenta con listas |
| AC-07 | Hay cifras si y solo si las lecturas de días completos llegan a `minimo`; si no, `hay + faltan == minimo` | Conteo directo |
| AC-09 | Añadir medidas fuera de la lista de días no cambia nada | El propio resultado |

- **Contraejemplos mínimos:** 72,34 y 72,35 → 72,35 (con decimales aproximados da 72,34 o 72,35 según el orden y el método); 0,1 repetido diez veces → 0,1.
- **RED:** los nueve criterios, en sus `.verify`. **Propiedades:** en la misma prueba, con `proptest`; no hay comportamiento previo que conservar.
- **Fuzzing (P3):** no aplica. No se lee texto ni bytes; las propiedades generan todo el dominio de `f64` y de fechas. El verificador confirma la decisión.
