# Ejemplos de Health Sync

Estos CSV reproducen la forma de las exportaciones de pulso, pasos, oxígeno, sueño y
resúmenes de actividades. Todos los valores son inventados y las fechas son de 2019.

Busca el `id` del caso en [el catálogo](catalogo.json). Lee `que_mirar` y abre las
rutas de `casos[].archivos` desde esta carpeta. El listado `archivos` indica en
`nombre` cómo se llamaría cada CSV en Drive. En el disco, los dos puntos de la hora
se guardan como guiones para que el nombre funcione en sistemas que no admiten `:`.

Para agregar un caso, inventa los datos según el contrato del formato. Si necesitas
un CSV nuevo, guárdalo en la carpeta de su señal y registra su ruta y nombre de
Drive en `archivos`. Agrega en `casos` un número, un `id` único, un título, las
rutas que muestran el caso y una frase en `que_mirar` que explique dónde verlo.
Agrega también la comprobación de aceptación del caso.
