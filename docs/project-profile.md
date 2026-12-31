# Perfil del proyecto — Akashic Salud

- **Versión de AES:** 2.25.0
- **Idioma del proyecto (`AES_LANG`):** es
- **Dueño del producto / aprobador humano:** el dueño (GitHub `KeylorBrenes`)
- **Repositorio:** https://github.com/KeylorBrenes/Akashic_salud (público)
- **Ramas (07 §7):** `main` (publicado) y `dev` (integrado), ambas protegidas; ramas cortas desde `dev`, hotfixes desde `main`
- **Release:** lo aprueba el dueño; etiqueta `vX.Y.Z` en `main`; notas en `docs/releases/`
- **Copia local del DoR/DoD:** `docs/aes/08-definition-of-ready-and-done.md`

## Roles: harness y modelo
| Rol | Harness | Modelo | Invocación | Identidad con la que publica | Proveedor (06 §12) |
|---|---|---|---|---|---|
| Orquestador | Claude Code | Claude Opus 5.6 | sesión principal | app de los agentes | Anthropic |
| QA | Codex CLI | `gpt-6.2-sol`, esfuerzo low | `aes-codex.sh run qa <rama>` | el orquestador publica | OpenAI, plan ChatGPT del dueño |
| Pruebas adversariales | Claude Code, sin herramientas | Claude Sonnet 5.6 | una sesión nueva por pasada | van en el plan de pruebas | Anthropic |
| Programador | Codex CLI | `gpt-6.2-sol`, esfuerzo low (alto: medium) | `aes-codex.sh run programmer <rama>` | el orquestador publica | OpenAI, plan ChatGPT del dueño |
| Mecánico | Codex CLI | `gpt-6.2-sol`, esfuerzo low | `aes-codex.sh run mechanic <rama>` | el orquestador publica | OpenAI, plan ChatGPT del dueño |
| Verificador | Claude Code | Claude Sonnet 5.6 | subagente `verifier` | app de los agentes | Anthropic |
| Auditor | Claude Code | Claude Sonnet 5.6 | subagente `auditor` | app de los agentes | Anthropic |
| Segunda revisión | OpenCode, en la máquina local | `deepseek/deepseek-flash` | `aes-ocr.sh review` (la corre el verificador) | va en el informe del verificador | DeepSeek |

La vinculación está en `.claude/aes.env` (`AES_BIND_*`). El dueño pidió GPT Sol en bajo el 2026-12-30. Los roles en Codex corren con su sandbox (`workspace-write`): pueden escribir en su worktree, en el directorio git y en las cachés de cargo y npm (`AES_CODEX_ADD_DIRS`).

### Niveles de modelo por tarea (06 §12.1)
| Nivel | Cuándo se usa | Programador | Verificador | Proveedor |
|---|---|---|---|---|
| estándar | Por defecto | `codex:gpt-6.2-sol@low` | `claude:sonnet` | OpenAI / Anthropic |
| alto | Contexto muy grande, razonamiento entre muchas piezas o dos ciclos FAIL por defectos de código | `codex:gpt-6.2-sol@medium` | `claude:sonnet` | OpenAI / Anthropic |

Una tarea puede pedir otro con `**Nivel de modelo:** claude:opus`; el dueño lo aprueba en el PR de la historia.

**Brecha de familias (06 §12):** el verificador, el auditor y las pruebas adversariales (Anthropic) son de otra familia que el programador y QA (OpenAI), y la segunda revisión es de una tercera (DeepSeek). Queda una brecha: el programador y QA son el mismo modelo. La compensan esas revisiones, las pruebas en la CI y la demo del dueño. A OpenAI y a DeepSeek les llega código, nunca datos de salud: en el repositorio no los hay.

## Producto y contexto
- Objetivo: reunir lo que mide el reloj y lo que la persona anota, con cifras confiables (`docs/project-brief.md`).
- Usuarios: el dueño, único usuario; la aplicación Akashic y el asistente, por la API.
- Restricciones: reglas R1 a R16 del brief; servidor con poca memoria; datos sensibles en infraestructura propia.
- Entornos: desarrollo en la máquina del dueño; CI en GitHub Actions (Ubuntu); producción en la laptop servidor, por red privada.

## Stack
- Lenguaje y versión: Rust 1.100.1; TypeScript solo en `tests/acceptance`.
- Framework: Axum + Tokio, utoipa, SQLx.
- Base de datos: PostgreSQL 19, en un contenedor propio.
- Infraestructura: imagen Docker y `compose.yaml`, al final (EN-015). Se construye fuera de la laptop.
- Integraciones: Google Drive (cuenta de servicio).

ADR-001 está aceptado desde el PR de la incepción.

## Arquitectura y convenciones
- Módulos: `dominio/`, `fuentes/`, `servidor/`, `migrations/` y `tests/acceptance/`, con una carpeta por carril.
- Patrones: dominio puro; recolector y traductor separados; motores comunes a los que cada sección aporta su archivo.
- Contratos: OpenAPI generado; Problem Details; una sola forma de respuesta para todas las series.
- ADRs: `docs/adr/`.
- Compatibilidad: migraciones solo hacia adelante. Los archivos originales se conservan para poder reprocesar.

## Backlog
- Ubicación: `docs/backlog.md` (02 §11); tablero en `.aes/board.html`
- Releases: REL-001 (en curso) a REL-006
- Prefijos: `US-`, `EN-`, `BUG-`, `CH-`, `ST-`, `SP-`. Las US y los EN-001 a EN-012 conservan el número del brief
- Prioridad: P0 (bloquea a otros) · P1 · P2 · P3
- Puntos: Fibonacci 1, 2, 3, 5, 8, 13 (8 o más se parte)
- Estados: Draft, Ready, In Progress, In Review, Ready for Acceptance, Done, Blocked
- Criterios propios de T3: tokens y permisos (EN-013, US-096, US-097), migración de datos (US-090) y todo lo que borre o reescriba datos de salud ya guardados.
- **Trabajo en paralelo:** el dueño abre tres o cuatro sesiones, con un ítem cada una y carriles distintos (`docs/architecture.md`, "Carriles").

## Skills y herramientas (06 §6.2)
| Skill / herramienta | Tipo | Origen y versión | Licencia | Revisada por | Roles |
|---|---|---|---|---|---|
| Skills de AES | Técnica | AES 2.25.0 | CC BY 4.0 | dueño | Según `CLAUDE.md` |
| Open Code Review | Herramienta | 1.14.4 (`AES_OCR_VERSION`) | Apache-2.0 | dueño | Programador, verificador |
| Graphify (mapa del código) | Herramienta | 0.9.92 (`AES_GRAPHIFY_VERSION`) | Apache-2.0 | dueño | Todos |

- Sin skills de terceros en `docs/aes/skills.lock`: no hay interfaz (impeccable) y el diagrama es Mermaid.
- Análisis estático de seguridad en CI (05 §7): Semgrep 1.187.0; bloquea severidad ERROR.
- Detector de interfaz en CI: no aplica.
- Llamadas de red que una skill no permite apagar: ninguna.

## Adaptador de stack (05 §14)
- Ecosistemas: `cargo` (`cargo audit`) y `npm` (solo `tests/acceptance`, `npm audit`).
- Lenguajes: `rust` (fmt, clippy `-D warnings`, `cargo test`, comentarios de 100), `typescript` (`prettier --check`, `tsc --noEmit`) y `sql` (las pruebas de integración aplican las migraciones a un PostgreSQL real).
- Herramientas: `cargo cargo-audit node npm`, instaladas en `.github/actions/aes-stack`.
- Regla propia: `no_brands` falla si `dominio/` nombra una marca de reloj.
- Exenciones (`ci/stack.exempt`): ninguna.
- Pruebas basadas en propiedades: `proptest`.
- Reglas de nivel 1 en el linter, que instala EN-001: `clippy.toml` con `disallowed-methods` (`Utc::now`, `Local::now` y `SystemTime::now` en `dominio`) y `clippy::unwrap_used` negado fuera de pruebas.

## Revisión de código (05 §7.1)
- Andamiaje: Open Code Review en modo delegación. Reglas: `.opencodereview/rule.json`.
- Segunda revisión: local, con DeepSeek, a cargo del verificador; en la CI está apagada (`AES_OCR_REVIEW=0`), como en Finanzas.
- Qué bloquea: un hallazgo crítico nuevo; el resto lo confirma el verificador.

## Diseño (10)
- Catálogo de diseño: `docs/design-catalog.md` (lo crea EN-001).
- Contorno estructural: `aes-map.sh` y las firmas públicas por paquete.
- Mapa de funcionalidades: `docs/feature-map.md`.
- Sistema visual: no aplica; es de la aplicación.

## Defectos y compuerta de estabilización (02 §9)
- Severidad: Crítico / Alto / Medio / Menor. Límite de Menores abiertos: 5.
- Compuerta: `ci/defect-gate.sh` en CI.
- Hallazgos tras un PASS: lo que agrega la tarea se corrige antes de integrar; el resto va al backlog con severidad.
- Ejecuciones sin fallo para considerar estable una prueba corregida: 20.

## Autonomía ganada (00 §8)
- **Merge automático de T0: encendido desde la instalación (2026-12-25), por decisión del dueño.** AES recomienda esperar a 20 merges seguidos sin reversiones (`AES_AUTOMERGE_T0_MIN`), y este proyecto empieza en cero.
- Alcance: solo PR `chore/` hacia `dev` sin código, manifiestos, rutas protegidas ni migraciones. La etiqueta `aes:human` reserva uno para el dueño.
- Se apaga ante una reversión o un defecto escapado: `bash .claude/scripts/aes-flow-setup.sh --no-t0`.
- Tren de integración: encendido (`AES_TRAIN=1`), porque hay varios ítems a la vez.
- Enmiendas del plan técnico (`--plan`): apagado; las aprueba el dueño.

## Calidad y pruebas
- Unitarias: `cargo test -p <paquete>`. Integración: `cargo test --workspace` (PostgreSQL en Docker, una base temporal por prueba).
- Aceptación: `bash .claude/scripts/aes-lock.sh servers -- npm --prefix tests/acceptance test -- --grep "@US-001(?![\w-])"`.
- Lint y formato: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`.
- Seguridad y dependencias: Semgrep y `bash ci/audit.sh`, nivel `high`, también semanal (`aes-audit.yml`).
- Presupuesto de producción por tarea: 300 líneas (sin pruebas); tolerancia de CI 25 %. Límite de revisión del PR: 800 líneas.
- Pruebas en línea: `#[cfg(test)]` de Rust.
- Migraciones: `sqlx migrate add`, con fecha y hora; nunca el número siguiente a mano.
- Fuzzing: los traductores de CSV y FIT son los primeros candidatos.
- Aprobación de tareas verificadas: el merge del PR con el informe del verificador publicado.
- Prueba manual: `aes-probe.sh` contra la API. Puerto por defecto 5090 (`AES_PORT_5090`); Finanzas usa el 5080.
- RED: `ci/red-check.mjs` sobre el informe JSON de Playwright.
- Pruebas reservadas (T3): una parte de los casos de las pasadas independientes, en `.aes/items/<ID>/reservadas/` (no versionado). No se nombran a QA ni al programador; las corre el verificador (EN-003, D-08). Brecha: un rol local podría leer esa carpeta.
- Comandos de verificación por ítem: `specs/<ID>/*.verify`.
- Entorno: `bash .claude/scripts/aes-doctor.sh`.

## Feedback speed — velocidad de retroalimentación (05 §13)
- Presupuesto: prueba enfocada < 30 s · aceptación de un ítem < 2 min · CI de una tarea < 5 min.
- Reglas (checklist `aes-harness`):
  1. Medir antes de adivinar: el cierre de EN-001 registra los tiempos por paso como línea base.
  2. Compilar una vez y guardar en caché por `Cargo.lock` (`Swatinem/rust-cache@v2`).
  3. La aceptación arranca el binario ya construido (`target/debug/servidor`), nunca `cargo run`.
  4. Aceptación en paralelo desde la primera prueba: cada worker con su puerto (`AES_PORT_5090` más su índice) y su propia base.
  5. Sin navegadores de Playwright: solo `request`. EN-001 los quita del workflow.
  6. Un `.verify` tarda menos de 60 s y corre solo su módulo: se repite en todos los PR futuros. Una prueba de repetición (correr lo mismo muchas veces para cazar un fallo intermitente) se hace una vez, en el PR que lo arregla, y no queda como `.verify`. En Finanzas, uno así ocupa de 71 a 133 s de una CI de 4 a 6 minutos (medido el 2026-12-25).
  7. Toda regla verificable va al linter o a `stack_validate`.
  8. Formato versionado en EN-001: `rustfmt.toml` (ancho 100, `reorder_modules = false`), `.editorconfig` y Prettier.
  9. Herramientas de cada vinculación: las comprueba `aes-doctor`.
  10. El tiempo es una entrada: el dominio recibe la hora; el servidor acepta un reloj fijo en pruebas.
  11. Cada prueba crea sus datos con un marcador propio; ningún conteo global ni de migraciones.
  12. Ayudantes compartidos desde la primera prueba: `tests/acceptance/support/` (cliente con token, creación de datos). El cliente manda el token desde EN-001, así EN-013 no obliga a cambiar las demás pruebas.
  13. Espera corta en RED: `playwright.config` lee `AES_EXPECT_TIMEOUT`.
  14. Archivos compartidos partidos por carril desde el inicio; los índices se unen solos (`AES_UNION_RE`).
  15. Migraciones con fecha y hora.
  16. Directorio de compilación: uno por worktree, para que varias sesiones compilen a la vez sin esperarse. Si el disco o el tiempo no alcanzan, se pasa a uno compartido.
  17. La imagen Docker no se construye en el PR de una historia: tiene su propio workflow, solo al cambiar el empaquetado o al publicar un release (EN-015).
  18. Flujo configurado antes del primer PR: hecho en la instalación.
  19. Esta sección existe antes del primer ítem.

## Controles por capas (06 §9)
Los de la instalación de AES 2.25.0 sin cambios: hooks de `.claude/hooks/`, guard y compuertas en CI.

## Permisos de los agentes y operación
- El programador edita: la superficie de su tarea (`specs/<ID>/<TASK>.scope`), dentro de las carpetas de su carril, más `migrations/` y los índices. `Cargo.*`, `Dockerfile` y `compose.yaml`, solo si la tarea lo dice.
- Rutas protegidas: las de `CLAUDE.md`.
- Operaciones con aprobación: dependencias nuevas, migraciones, tokens y permisos, migración de datos.
- Secretos: variables de entorno (`.env` fuera de git) y secretos de GitHub. La clave de la cuenta de servicio de Google nunca entra al repositorio.
- Ramas y worktrees: `aes-wt.sh`, un worktree por rol.
- Corte por fallos: 3. Notas del orquestador: `.aes/` (no versionado).

## Riesgo y release
- Clasificación: 02 §8. Controles T3: ADR si hace falta, pruebas holdout y revisión humana del código riesgoso.
- Migraciones y vuelta atrás: hacia adelante, con copia de la base antes de cada release (EN-011).
- Aprobación de despliegue: el dueño.

## Mejora del harness
- Registro de fallos: `docs/agent-failure-log.md`. Hallazgos y métricas: `docs/harness-findings.md`.
- Retrospectiva compuesta: al cierre de cada release.

## Excepciones a AES
| Regla | Razón | Riesgo | Mitigación | Aprobador | Revisión/vencimiento |
|---|---|---|---|---|---|
| Umbral de 20 merges antes del merge automático de T0 (00 §8) | El dueño lo pidió encendido desde el inicio | Un T0 malo entra sin que nadie lo lea | Solo cambios sin comportamiento y con la CI en verde; `aes:human`; se apaga con el primer fallo | Dueño (2026-12-25) | Al cerrar el REL-001 |
