# Visión de arquitectura — Akashic Salud

Resume la propuesta del dueño (`context/akashic-salud-arquitectura.md`, local) y añade cómo se reparte el código para trabajar varias historias a la vez. Las decisiones están en `docs/adr/ADR-001-stack.md`.

## Contexto y límites

- **Akashic** son tres servicios independientes (Finanzas, Salud y Notas), cada uno con su repositorio, su contenedor y su propia base. Ninguno depende de otro (R11).
- **Este repositorio** es solo el backend de Salud: API, importación, recordatorios y base. Las pantallas y la IA viven en la aplicación Akashic, en otro repositorio.
- **Sistemas externos:** Google Drive, donde Health Sync deja los archivos del reloj.
- **Límite de confianza:** la API no se expone a internet. Se alcanza por red privada (Tailscale o WireGuard) y con un token por aplicación (EN-013).

## La idea central

**Cambiar de reloj o de teléfono solo toca la entrada de los datos.** La entrada son dos piezas, porque cambian por motivos distintos:

- **Recolector:** cómo llega el archivo (Drive, subida a mano).
- **Traductor:** qué dice el archivo (CSV de Health Sync, FIT).

```mermaid
flowchart TB
  drive[(Google Drive)] --> rec
  mano[Subida a mano] --> rec
  subgraph F["fuentes: aquí sí se habla de marcas"]
    rec[Recolectores] --> orig[Archivo original, sin tocar] --> tra[Traductores]
  end
  tra --> dom
  subgraph N["De aquí hacia abajo nadie sabe de marcas"]
    dom["dominio: modelo, reglas y métricas"] --> srv["servidor: importación, API y avisos"]
    srv --> db[(PostgreSQL propio)]
  end
  app["Aplicación Akashic: pantallas, IA y mensajes"] -- HTTP y token --> srv
```

## Componentes

| Paquete | Qué contiene | De qué depende |
|---|---|---|
| `dominio/` | Modelo, reglas, métricas y las interfaces `Recolector` y `Traductor`. Sin red, base, archivos ni reloj: la hora actual llega como parámetro | De nada del proyecto |
| `fuentes/` | `recolectores/` (Drive, subida a mano) y `traductores/` (CSV de Health Sync, FIT) | `dominio` |
| `servidor/` | API, base de datos, importación, avisos y arranque. Solo el arranque conoce las fuentes concretas | `dominio`, `fuentes` |
| `migrations/` | SQLx, con versión de fecha y hora | — |
| `tests/acceptance/` | Pruebas de aceptación de la API. Solo QA | — |

La dirección la hace cumplir el compilador. Además, `stack_validate` falla si aparece el nombre de una marca dentro de `dominio/`.

## Carriles: cómo se trabajan varias historias a la vez

Un **carril** es una sección con sus propios archivos. Una historia escribe solo en las carpetas de su carril:

```
dominio/src/<carril>/                         reglas y métricas de la sección
servidor/src/<carril>/                        rutas, consultas y tipos de la API
migrations/<fecha y hora>_<carril>_<qué>.sql  sus tablas
tests/acceptance/<carril>/                    sus pruebas (QA)
```

Las historias del reloj añaden además su traductor, uno por señal: `fuentes/src/traductores/health_sync_csv/<señal>.rs`.

**Reglas:**

1. **Dos ítems del mismo carril no se trabajan a la vez.** De carriles distintos, sí. El carril de cada ítem está en las notas de `docs/backlog.md`.
2. **Un carril no edita las carpetas de otro.** Si necesita algo suyo, lo usa por su interfaz pública, y eso ya aparece en "Requiere".
3. **Los índices solo crecen, una línea por sección.** `lib.rs` declara módulos y `rutas.rs` suma las rutas de cada sección, sin lógica. Si dos historias agregan su línea a la vez, `aes-sync.sh` y el tren conservan ambas (`AES_UNION_RE`). Por eso `rustfmt.toml` lleva `reorder_modules = false`.
4. **Lo que varias secciones comparten se hace primero, como motor, y cada sección aporta su archivo:**

| Motor | Ítem | Qué aporta cada sección |
|---|---|---|
| Fechas en hora de Costa Rica | EN-005 | Nada: lo usa |
| Historial y borrado recuperable | EN-014 | Nada: lo usa al corregir y borrar |
| Métricas y series | EN-012, US-143, US-135 | `metricas.rs` con las suyas |
| Entrada de datos | EN-006, EN-002, EN-003 | El traductor de su señal |
| Avisos | EN-010, US-104 | `avisos.rs` con sus motivos |
| Documentos | EN-009 | Nada: lo usa |
| Borradores | US-019 a US-022 | `borrador.rs`: cómo se convierte en registro |

5. **Las dependencias comunes entran en EN-001.** Una biblioteca nueva cambia `Cargo.lock`, que es compartido: va en la historia que la necesita, y esa historia avisa a las que están en curso. Si `Cargo.lock` choca, no se une a mano: se toma el de `dev` y `cargo check` agrega lo que falte.
6. **El contrato OpenAPI se genera** desde cada sección; no se guarda en git, donde sería un punto de choque.

### Los carriles

| Grupo | Carriles |
|---|---|
| Cimientos | `base`, `fechas`, `historial`, `metricas`, `acceso`, `registros`, `respaldo`, `despliegue` |
| Entrada del reloj | `fuentes`, `originales`, `lecturas`, `importacion`, `drive`, `ejemplos` |
| Lo que mide el reloj | `sueno`, `corazon`, `oxigeno`, `pasos`, `actividades` |
| Lo que se anota | `presion`, `peso`, `glucosa`, `variabilidad`, `habitos`, `gimnasio`, `hechos` |
| Papeles y agenda médica | `documentos`, `examenes`, `citas`, `vacunas`, `medicamentos` |
| Avisos | `avisos`, `resumenes`, `preocupantes` |
| Asistente y aplicación | `fotos`, `borradores`, `dictado`, `consultas`, `catalogo` |
| Análisis y gráficas | `asociaciones`, `recuperacion`, `tendencias`, `hoy`, `tratamientos`, `detalle` |
| Datos del dueño | `migracion`, `exportar` |

## Datos

El modelo es propio y no copia el de ninguna marca:

| Tipo | Qué guarda |
|---|---|
| Medición | señal (pulso, oxígeno, variabilidad…), instante y valor |
| Cantidad | señal (pasos), inicio, fin y valor |
| Sueño | inicio, fin y tramos: profundo, ligero, REM, despierto o sin clasificar |
| Actividad | tipo, inicio, fin, resumen y, si hay, puntos del recorrido |

Está en `dominio/src/fuentes/modelo.rs` (EN-006). La variabilidad se suma cuando una fuente la traiga, y los puntos del recorrido llegan con US-041 a US-044.

Todos llevan dispositivo, vía y archivo original. Reglas:

- **Unidades fijas:** pulso en lpm, oxígeno en %, distancia en metros.
- **Hora completa:** instante en UTC más la diferencia horaria del lugar. El CSV actual no trae zona: se asume Costa Rica.
- **Nada es obligatorio:** lo que una fuente no mide aparece como "no disponible", nunca como cero.
- **"Sin clasificar" existe:** no se inventan fases.
- **Los puntajes de cada marca no se mezclan** con los de Akashic.

**Al guardar:**

| Caso | Regla |
|---|---|
| El mismo dato llega en el archivo diario, semanal y mensual | Se reconoce por dispositivo, señal e instante, y se guarda una vez. Si el valor cambia, gana el archivo más reciente (EN-003) |
| El semanal corrige la noche del diario | El sueño se compara por horas que se cruzan. Gana el archivo más reciente |
| Un archivo nuevo no trae un dato que ya estaba | No se borra |
| Un archivo desaparece de Drive | No se borra nada: Health Sync reemplaza cada archivo por otro con el mismo nombre (ADR-002) |
| El mismo dato llega por dos vías | Se guarda una vez: la vía se anota, pero no distingue un dato (EN-003, D-01) |
| La misma actividad llega en dos formatos | Es una sola, y cada cifra vale la del archivo más reciente que la trae (EN-003) |
| Dos relojes traen la misma señal | Se guardan ambas, porque el dispositivo es distinto, y una tabla de prioridad decide cuál se usa (US-089). Nunca se suman |
| El traductor tenía un error | Se corrige y se reprocesan los originales en una sola transacción |
| El usuario corrigió algo a mano | La corrección se guarda aparte y sobrevive al reproceso |
| Un archivo trae varias noches, o su nombre no coincide con la hora de la noche | Cada noche se reconoce por sus tramos, nunca por el nombre del archivo |
| Un período solo existe en el archivo mensual | Se importa igual: ningún tipo de archivo sobra |
| Un archivo no se entiende | Queda marcado con su error; los demás siguen |

**Documentos:** en disco, nombrados por su SHA-256, en la carpeta propia del módulo. El original no se modifica.

## Contrato del formato de Health Sync

Medido en las 119 muestras reales (EN-008). Los nombres de los archivos están en `docs/spikes/SP-001.md`.

**Común a los CSV:** UTF-8 sin BOM, fin de línea LF, sin comillas ni líneas vacías. `Date` es `AAAA.MM.DD HH:MM:SS`, sin zona horaria, y `Time` repite su hora. Las filas van en orden de `Date`, sin repetirse dentro del archivo.

| Señal | Encabezado | Cada fila |
|---|---|---|
| Pulso | `Date,Time,Heart rate,Source` | Segundos `00`; entero; `Source` siempre vacío |
| Pasos | `Date,Time,Steps` | Segundos `00`; entero mayor que cero: un minuto sin pasos no tiene fila |
| Oxígeno | `Date,Time,Oxygen saturation` | Segundos `00`; **siempre termina en `.0`** (`97.0`) |
| Sueño | `Date,Time,Duration in seconds,Sleep stage` | Segundos `00`; duración múltiplo de 60; `light`, `deep`, `rem` o `awake` |
| Actividad, 8 columnas | `Source app,Activity type,Activity name,Date,Time,Elapsed time,Active time,Distance (km)` | Una sola; `Source app` y `Activity name` son el texto `null`; tiempos en segundos; segundos de la hora distintos de `00` |
| Actividad, 17 columnas | Las 8, más `Calories (kcal),Steps,Average heart rate,Max heart rate,Average speed,Max speed,Main Stroke,Number of strokes,Number of laps` | Una sola; `Main Stroke` vacío; **las dos velocidades dicen `0.0` aunque haya distancia: es un dato ausente** |

- **Sueño:** cada tramo empieza donde termina el anterior, y un hueco separa una noche de otra o de una siesta. El semanal puede llegar hasta el lunes siguiente.
- **El mismo día es idéntico** en el diario, el semanal y el mensual de pulso, pasos y oxígeno. En sueño, el semanal puede traer un tramo más al principio de la noche, o no traer una noche.

## Interfaces

- API REST con JSON, bajo `/v1`, y OpenAPI generado. Vivo y listo: `/api/health` y `/api/ready`, como en Finanzas.
- Errores en Problem Details (RFC 9457). Fechas ISO 8601 con su diferencia horaria.
- **Series:** `GET /v1/metricas` dice qué métricas hay y qué filtros acepta cada una. `GET /v1/series/<métrica>` acepta los filtros comunes `desde`, `hasta` y `agrupar`, y responde siempre con la misma forma: puntos, resumen, período anterior, rango normal y marcas. Los huecos viajan como `null` con su estado, y no lleva colores ni textos de pantalla.
- Cada métrica se define una sola vez, en `dominio` (EN-012).

## Seguridad y privacidad

- Un token por aplicación, comparado en tiempo constante. Los permisos llegan con US-096.
- Los registros del sistema nunca llevan valores de salud, ubicaciones, nombres de archivos médicos ni tokens (EN-007).
- Secretos solo por variables de entorno o archivos fuera de git: la URL de la base, los tokens y la clave de la cuenta de servicio.
- El repositorio es público: los datos de ejemplo son inventados, con fechas de 2019 (EN-008).

## Despliegue y operación

- **Docker se hace al final (EN-015), por decisión del dueño.** Hasta entonces Salud corre como programa (`servidor`) y solo su PostgreSQL usa un contenedor, en desarrollo y en las pruebas. Nada del código depende de Docker: la configuración llega por variables de entorno.
- API, importación y recordatorios corren en el mismo programa. Un bloqueo en la base evita dos importaciones a la vez.
- La importación corre cada hora y a pedido (US-083).
- Los recordatorios se calculan desde la base: sobreviven a un reinicio y, si la hora ya pasó, no se mandan.
- Ajustes de PostgreSQL medidos por el dueño: `shared_buffers=32MB`, `max_connections=15`, `max_wal_size=256MB`, `jit=off` y un proceso de limpieza.
- Una copia diaria con `pg_dump` en una carpeta, que recoge el respaldo general (EN-011).
- Apagado limpio con SIGTERM y registros a la salida estándar, desde EN-001. Imagen sin root, en EN-015.

## Calidad no funcional

- Menos de 300 ms por gráfica. Se mide en la PC con los mismos ajustes de PostgreSQL y se confirma en la laptop con EN-015. Si una no cumple, solo esa se precalcula.
- Pocos puntos por respuesta: por minuto, hora, día o semana, según el período, conservando mínimo y máximo.

## Cómo se comprueba la promesa

1. **El reloj inventado:** en las pruebas hay una marca ficticia, con otro formato, unidades y zona horaria. Se conecta sin tocar `dominio` ni la API (EN-006).
2. **Las mismas pruebas para todo traductor:** unidades y horas correctas, repetir no duplica, lo ausente no se inventa.
3. **Los casos raros reales**, como archivos de ejemplo inventados: `fuentes/tests/ejemplos/`, y `catalogo.json` dice qué archivo muestra cada uno (EN-008).

## ADR relacionados
| ID | Decisión | Estado |
|---|---|---|
| ADR-001 | Stack, tres paquetes y carriles | Aceptado |
| ADR-002 | Conexión con Google Drive y cómo se detecta lo nuevo | Aceptado |
