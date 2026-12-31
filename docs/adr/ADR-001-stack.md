# ADR-001: Stack y arquitectura de Akashic Salud

- **Estado:** Aceptado (dueño, con el PR de la incepción; probado por EN-001)
- **Fecha:** 2026-12-25
- **Responsable:** orquestador
- **Aprobador:** dueño del producto

## Contexto

Salud es el segundo de los tres servicios de Akashic. El dueño ya escribió la propuesta (`context/akashic-salud-arquitectura.md`, local) y en ella marcó con **[D]** lo que está decidido. Corre en una laptop vieja con Ubuntu y poca memoria (unos 4 GB, por confirmar), sin exponerse a internet. Los datos del reloj llegan por Health Sync a Google Drive, y cambiar de reloj o de teléfono solo debe tocar la entrada de los datos.

## Decisión

| Tema | Elección | Quién la tomó |
|---|---|---|
| Lenguaje | Rust 1.100.1, la misma versión que Finanzas, en un workspace de Cargo | Dueño **[D]**; la versión, por definir aquí |
| Base | PostgreSQL 19 en un contenedor propio del servicio | Dueño **[D]**; la versión es la que él midió |
| Despliegue | Docker Compose, **al final del proyecto (EN-015)**. La imagen se construye en la PC o en GitHub, nunca en la laptop, y nunca en el PR de una historia | Dueño **[D]**; el momento, dueño (2026-12-25) |
| Entrada del reloj | Google Drive con una cuenta de servicio, lectora de cinco carpetas; y subida a mano | Dueño **[D]** |
| Cálculos | Todos en el backend; la interfaz solo pinta | Dueño **[D]** |
| API | Axum + Tokio, con OpenAPI generado por utoipa | Recomendación |
| Acceso a datos | SQLx, con consultas revisadas al compilar. Los metadatos de `.sqlx/` van a git: es un archivo por consulta, así que dos historias no chocan | Recomendación |
| Lectura de archivos | `csv` y `fitparser` | Recomendación |
| Google Drive | `reqwest` y `gcp_auth` | Recomendación; comprobada por SP-001 (ADR-002) |
| Fechas | `chrono`, con seis horas fijas de diferencia. Sin `chrono-tz`: el país no cambia la hora desde 1992 | Recomendación; dueño (EN-005, D-03, 2026-12-26) |
| Documentos | En disco, por huella SHA-256, igual que Finanzas | Recomendación |
| Organización | Tres paquetes: `dominio`, `fuentes` y `servidor`, y dentro de cada uno una carpeta por carril | Tres paquetes, propuesta del dueño; los carriles, recomendación para trabajar en paralelo |
| Pruebas de aceptación | Playwright Test (TypeScript) en `tests/acceptance/`, solo con `request` contra el binario ya construido | Recomendación: es lo que leen las herramientas de AES y lo que usa Finanzas |

**Fuera:** TimescaleDB, Redis, pgvector, colas, tablas de resúmenes precalculadas y adaptadores "por si acaso" (Garmin, Google, Apple).

## Por confirmar al aprobar

1. **Nombres en español.** La propuesta del dueño usa `dominio`, `Recolector` y `Traductor`; Finanzas usa nombres en inglés (`finanzas-domain`). Aquí se sigue la propuesta: los conceptos del dominio van en español, sin tildes ni eñes en el código (`sueno`).
2. **PostgreSQL 19 y no 17.** Finanzas usa la 17. Como cada servicio tiene su base, no hace falta que coincidan.

## Alternativas consideradas

| Alternativa | Ventajas | Costes y riesgos |
|---|---|---|
| **Tres paquetes con carpetas por carril (recomendada)** | El compilador impide que el dominio conozca marcas o la base. Cada historia toca archivos propios | Los índices (`lib.rs`, `rutas.rs`) siguen siendo compartidos; se resuelven solos con `AES_UNION_RE` |
| Un paquete por sección (presión, sueño, citas…) | Aislamiento total entre secciones | Unos 20 paquetes que mantener, y casi todas las historias tocarían `Cargo.toml` y `Cargo.lock` |
| Un solo paquete | Lo más simple para empezar | Nada impide que las reglas dependan de Huawei o de la base, que es lo que el diseño quiere evitar |
| Aceptación en Rust | Un solo lenguaje | AES lee el informe de Playwright: habría que mantener una adaptación propia |

## Consecuencias

- `ci/stack.sh` declara `cargo` y `npm` (solo `tests/acceptance`), y los lenguajes `rust`, `typescript` y `sql`.
- La CI rechaza el nombre de una marca de reloj dentro de `dominio/`.
- Hasta EN-015 no hay instalación en la laptop: el servicio corre en la PC como programa, con su PostgreSQL en un contenedor. Los problemas propios de la laptop (memoria, velocidad) se conocen al final; si hace falta antes, EN-015 se adelanta sin cambiar nada más.
- Agregar una fuente exige compilar. No hay plugins cargados en caliente.

## Reversibilidad y riesgos

- Rust y PostgreSQL son caros de revertir y están decididos. Axum, SQLx y las bibliotecas de lectura se pueden cambiar por partes.
- Si la cuenta de servicio no lee las carpetas (SP-001), la subida a mano (US-134) mantiene el producto útil mientras se busca otra vía.

## Referencias

- `context/akashic-salud-arquitectura.md` (local, fuera de git), `docs/architecture.md`, `docs/project-profile.md`.
