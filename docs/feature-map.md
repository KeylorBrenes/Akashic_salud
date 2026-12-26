# Mapa de funcionalidades — Akashic Salud

Lo que el usuario puede hacer en el producto, **con sus palabras** (AES 03 §6). El orquestador lo actualiza en cada cierre. Una fila sin "Regresión" todavía no está hecha.

| Funcionalidad (palabras del usuario) | Dónde (ruta, comando) | Entregada por | Regresión (etiquetas o comprobaciones) | Notas |
|---|---|---|---|---|
| Saber si Salud está disponible | `GET /api/health` (vivo) y `GET /api/ready` (listo) | EN-001, BUG-001, US-105 | `@EN-001`, `@BUG-001`, `BUG-001-AC-01.verify` | US-105 falta |
| Anotar mi presión | | US-001 | | |
| Ver mi presión de un período, con promedio, mínimo y máximo | | US-002, US-003 | | |
| Ver mi presión en una gráfica | | US-004 | | |
| Corregir o borrar una lectura de presión | | US-006, US-007 | | |
| Anotar mi peso | | US-008 | | |
| Ver la tendencia de mi peso | | US-009 | | |
| Corregir o borrar un peso | | US-010, US-011 | | |
| Subir a mano un archivo del reloj | | US-134 | | |
| Que los datos del reloj entren solos | | US-081 | | |
| Ver cuándo llegaron los últimos datos | | US-084 | | |
| Saber qué archivo no se pudo leer y por qué | | US-088 | | |
| Ver cuánto dormí anoche | | US-023 | | |
| Ver las fases de una noche | | US-024 | | |

## Reglas
- Una fila por cosa que el usuario puede hacer, no por componente ni por ruta.
- Si un ítem cambia una funcionalidad, se conserva su fila: se actualiza "Dónde", se suma el ítem y se mantiene su regresión.
- Una funcionalidad retirada se borra del mapa en el mismo cierre que la quita.
