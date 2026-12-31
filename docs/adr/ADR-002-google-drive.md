# ADR-002: Cómo se conecta Salud a Google Drive y detecta lo nuevo

- **Estado:** Aceptado (dueño, con el PR del cierre de SP-001)
- **Fecha:** 2026-12-30
- **Responsable:** orquestador
- **Aprobador:** dueño del producto

## Contexto
Health Sync deja los archivos del reloj en cinco carpetas de Drive. ADR-001 previó leerlos con una cuenta de servicio, `gcp_auth` y `reqwest`, y dejó a SP-001 comprobarlo. El Spike confirmó el acceso y mostró algo que cambia el diseño: Health Sync no actualiza los archivos, los borra y crea otros con el mismo nombre ([informe](../spikes/SP-001.md)).

## Decisión
1. **Acceso:** una cuenta de servicio sin roles, lectora de las cinco carpetas, con el permiso `drive.readonly`. La clave vive en un archivo fuera de git, y su ruta llega por una variable de entorno.
2. **Bibliotecas:** `gcp_auth` para el acceso y `reqwest` para la API v3 de Drive. Sin un cliente de Drive generado.
3. **Novedades:** el historial de cambios de Drive. La `Marca` del recolector es la marca de esa API. En la primera carga, la marca se pide **antes** de listar: así nada se pierde entre las dos cosas.
4. **La marca avanza solo cuando lo traído ya está guardado.** Repetir es seguro; saltarse algo, no.
5. **Una baja en Drive nunca borra datos de Salud.**
6. **Un archivo se reconoce por la huella de su contenido,** no por su identificador ni por su nombre. Un 404 al descargar no es un fallo: el reemplazo llega con el siguiente cambio.
7. **Si Google rechaza la marca,** se vuelve a listar todo.

## Alternativas consideradas
| Alternativa | Ventajas | Costes y riesgos |
|---|---|---|
| **Historial de cambios (elegida)** | Una petición cuando no hay nada nuevo; exacta en las pruebas | Hay que guardar la marca y saber recuperarse si la rechazan |
| Listar todo cada hora y comparar | No guarda estado | Unos 11 s y más de 3.000 archivos cada vez, y crece con el tiempo |
| Buscar por fecha de modificación | Sencilla | Depende de relojes y puede saltarse un archivo que tardó en aparecer |
| Avisos de Google (*webhooks*) | Inmediatos | Exigen una dirección pública; Salud no se expone a internet |
| Montar Drive como carpeta (`rclone`) | Sin código de Drive | Otro programa que instalar, vigilar y configurar en el servidor |

## Consecuencias
- US-081 escribe el recolector con estas reglas y declara las dos bibliotecas. El prototipo se borró: no se reutiliza.
- EN-002 guarda los originales por huella. EN-003 sigue siendo necesario: el mismo dato llega también en archivos semanales y mensuales.
- El contenedor de EN-015 incluye `ca-certificates`.
- La clave da acceso a datos de salud. Si se filtra, se borra en Google Cloud y se crea otra; nada más cambia.

## Reversibilidad y riesgos
- Fácil de cambiar: todo queda detrás de `Recolector`. La subida a mano (US-134) funciona sin Drive.
- No se sabe cuánto dura una marca guardada. La regla 7 lo cubre.

## Referencias
- [Informe de SP-001](../spikes/SP-001.md), [ADR-001](ADR-001-stack.md), `docs/architecture.md`.
