# Plan técnico — SP-001

- **Spike:** [SP-001](SP-001.md)
- **Prototipo:** `spikes/SP-001/`, fuera del workspace. Se borra al cerrar.

## Observado antes de diseñar (2026-12-30, solo lectura)
- La clave sirve y la API responde. Con las carpetas recién compartidas, abrirlas por identificador funcionó antes que encontrarlas por búsqueda, que tardó unos dos minutos.
- La cuenta ve cinco carpetas y no puede editar ninguna.
- En todos los archivos, `createdTime` y `modifiedTime` coinciden al segundo. Hipótesis: Health Sync reemplaza el archivo en vez de actualizarlo (P-05).
- El tipo que declara Drive es `text/troff` para todos, también FIT y KML: no sirve para reconocer el formato.
- Rechazos vistos: token malo, 401 `authError`; sin token, 403 `forbidden`; identificador inexistente, 404 `notFound`; marca o página inválida, 400 `invalid`.

## Tareas
| ID | Resultado | Criterios | Depende de | Presupuesto de producción | Superficie | Agente |
|---|---|---|---|---|---|---|
| TASK-001 | El prototipo `sonda` | `none` | none | 290 | `TASK-001.scope` | programmer |

## La prueba real (orquestador)
1. `sonda foto`, `novedades`, `muestras` y `rechazos`, compilada con `--release`, en un contenedor con 128 MB, la clave montada solo para leer y sin otros permisos.
2. Una segunda foto pasadas unas horas, dentro de la sesión, para P-05.
3. El informe y el ADR.

## Riesgo y comprobaciones independientes
- Datos: ninguno se escribe en Drive (permiso de solo lectura y carpetas compartidas como lector).
- Propiedad principal: foto más cambios es igual a un listado nuevo. El listado es el oráculo independiente.
- Sin campaña de fuzzing ni pasadas adversariales: es código desechable y no lee los formatos.

## Para consolidar al cierre
- ADR de novedades y acceso a Drive; notas de US-081, US-083 y EN-008 en el backlog.
