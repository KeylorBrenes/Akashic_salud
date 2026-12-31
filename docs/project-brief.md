# Brief del proyecto — Akashic Salud

Resume el brief del dueño (`context/akashic-salud-brief.md`, versión del 25 de diciembre de 2026) y las decisiones de la incepción. `context/` es local y no va a git, así que las reglas y tablas que necesitan los roles están copiadas aquí sin cambios. Si algo cambia, se cambia aquí primero. Las historias, con sus límites, están en `docs/backlog.md`.

## Qué es
Akashic Salud es el módulo de salud de Akashic. Reúne en un solo lugar, bajo el control de su dueño, lo que mide el reloj (sueño, pulso, oxígeno, pasos y actividades) y lo que la persona registra (presión, peso, glucosa, hábitos, gimnasio, exámenes, vacunas, citas y medicamentos). Con eso muestra cómo está, cómo viene cambiando y qué parece influir.

Se usa por dos caminos, con las mismas funciones:

- **Manual:** con pantallas, formularios, fotos y archivos.
- **Con IA:** hablándole o mandándole una foto a Akashic desde la computadora, Telegram, WhatsApp o Discord. Por ejemplo: "dame mi presión de los últimos 20 días".

La IA no forma parte de Salud. Vive en la aplicación Akashic y usa las funciones de Salud como herramientas.

## Problema y oportunidad
- **Los datos están repartidos.** El reloj guarda unos, el tensiómetro muestra otros y los exámenes quedan en papel o PDF.
- **Los datos del reloj están encerrados.** Huawei Health no permite exportarlos día a día.
- **La sincronización falla en silencio.** Pueden pasar días sin datos, y hoy hay que entrar a revisar para enterarse.
- **Los números sueltos no dicen mucho.** Interesa saber si algo cambió respecto a lo normal de esa persona y qué pudo influir.
- **Demasiados mensajes se ignoran.** El Akashic anterior avisaba tanto que su dueño dejó de leerlo.
- **La versión anterior no era confiable.** Lo registrado no se podía corregir bien y la IA no siempre sabía usar sus herramientas.

## Usuarios y actores
| Actor | Quién es |
|---|---|
| **Usuario** | La persona que registra y consulta su salud. Es una sola |
| **Dueño** | La misma persona cuando administra: fuentes, respaldos, permisos y datos |
| **Aplicación Akashic** | El programa que muestra las pantallas, conversa por chat y entrega los avisos. Consume las funciones de Salud |
| **Asistente** | La IA de la aplicación Akashic. Solo puede hacer lo que Salud le permite |

Sistemas externos: el reloj Huawei Watch GT 5, Huawei Health, Health Sync y Google Drive.

## Objetivos y señales de éxito
1. **Los datos se mantienen al día sin revisarlos.** Si algo falla, llega un aviso antes de perder información.
2. **Registrar es rápido.** Anotar una presión o un peso toma segundos.
3. **Las cifras son confiables.** Sin duplicados, y con los días incompletos a la vista.
4. **Todo se puede corregir**, con historial.
5. **Sirve solo.** Funciona aunque la IA o los demás módulos estén apagados.
6. **Cada mensaje vale la pena.** Llegan pocos, y ninguno se ignora por costumbre.
7. **Es tan completo como una aplicación de salud comercial.** Cada dato tiene su sección, sus gráficos y sus filtros, y se consulta solo cuando interesa.

## Reglas del producto
Aplican a todas las historias. Las tablas las citan por su número.

| ID | Regla |
|---|---|
| R1 | Todo tiene un camino manual: nada depende de la IA ni de la carga automática |
| R2 | Los números los calcula Salud. La IA los presenta y los explica, nunca los inventa ni los calcula |
| R3 | Un dato leído por la IA entra como **borrador** y solo cuenta cuando el usuario lo confirma |
| R4 | Un dato que falta se muestra como faltante, nunca como cero |
| R5 | Un día incompleto se marca como parcial y no entra en los promedios |
| R6 | El mismo dato nunca se cuenta dos veces, aunque llegue en varios archivos |
| R7 | Lo registrado se puede corregir y borrar, y cada cambio queda en el historial |
| R8 | Salud compara a la persona con su propio historial antes que con promedios de la población |
| R9 | Las relaciones entre datos se presentan como asociación, no como causa, e indican cuántos días las respaldan |
| R10 | Salud orienta; no diagnostica ni cambia tratamientos. Toda interpretación de la IA lleva la advertencia de que no es un profesional de salud. La aplicación la agrega siempre; no depende de que la IA la recuerde |
| R11 | Salud no depende de otros módulos |
| R12 | Fuera de Akashic se comparte solo lo necesario para responder lo que se pidió. La foto que se le manda a la IA va completa; lo subido a mano no se envía |
| R13 | Solo se mandan mensajes importantes (ver EPIC-012). Lo demás se ve al abrir la aplicación |
| R14 | Un recordatorio nunca llega tarde: si ya pasó la hora, no se manda |
| R15 | Salud hace todos los cálculos y los entrega listos. La interfaz solo los pinta |
| R16 | Todos los datos están en la aplicación para quien quiera entrar a verlos. Los gráficos nunca se mandan por WhatsApp, Telegram ni Discord sin pedirlos |

## Mensajes que manda Salud
**Cuándo manda un mensaje:**

| Motivo | Cuándo |
|---|---|
| Cita médica | Un mes, 15 días, una semana y 3 días antes, y siempre 3 horas antes, sea la hora que sea. Solo los que todavía apliquen según cuándo se registró |
| Vacuna o examen de control | Igual que una cita, con la fecha que puso el usuario |
| Medicamento | Un solo mensaje a la hora de cada toma, mientras dure el tratamiento. No insiste |
| Presión sin medir | Tras una semana sin lecturas |
| Peso sin medir | Tras 15 días sin mediciones |
| Resúmenes | Cada semana, quincena o mes, según lo elegido |
| Reloj sin datos | A las 48 horas y, si sigue igual, a los 4 y 6 días; luego una vez por semana |
| Valor preocupante | Cuando se repite o es muy alto o bajo, no por un solo día distinto |

Si varios coinciden, van juntos en un solo mensaje.

## Qué muestra cada sección
| Sección | Gráficos | Métricas |
|---|---|---|
| **Presión** | Línea de sistólica y diastólica; mañana contra noche; por día de la semana | Promedio, mínimo, máximo, cantidad de lecturas, diferencia entre mañana y noche, porcentaje dentro del rango de referencia |
| **Peso** | Mediciones con su tendencia | Cambio en el período, promedio de 7 días, ritmo por semana |
| **Glucosa** | Línea; por momento del día | Promedio por momento, mínimo, máximo |
| **Sueño** | Fases de una noche; fases por noche en barras; horario de dormir y despertar | Duración, minutos y porcentaje de cada fase, tiempo despierto, eficiencia, puntaje, deuda, regularidad, siestas |
| **Corazón** | Pulso del día; pulso en reposo por día; variabilidad cardíaca | Mínimo, máximo, promedio, pulso en reposo, tiempo en cada zona |
| **Oxígeno** | Curva de la noche; mínimo y promedio por noche | Promedio, mínimo, lecturas por debajo del límite |
| **Pasos** | Por hora; por día; días activos por semana | Total, promedio, días activos, racha, minutos activos |
| **Actividades** | Recorrido; pulso, velocidad y altitud durante la actividad; evolución por tipo | Distancia, duración, ritmo, calorías estimadas, pulso, mejores marcas |
| **Gimnasio** | Progreso por ejercicio; volumen por semana | Peso máximo, series, repeticiones, volumen total, sesiones por semana |
| **Exámenes** | Cada resultado a lo largo del tiempo, con el rango del laboratorio | Último valor, cambio respecto al anterior, dentro o fuera del rango |
| **Medicamentos** | Calendario de tomas; tratamientos en línea de tiempo | Tomas marcadas y sin marcar, días en tratamiento |
| **Hábitos** | Calendario; días con y sin el hábito | Veces por semana, diferencia en sueño, presión y pulso |
| **Citas y vacunas** | Línea de tiempo | Próxima fecha, última vez |
| **Resumen general** | Lo más reciente de cada sección | Puntaje de recuperación, tendencias, días raros, qué tan recientes son los datos |

Una métrica solo aparece si hay datos suficientes. Si no, dice qué falta.

## Releases planificados
| Release | Objetivo | Épicas que toca |
|---|---|---|
| REL-001 | Presión y peso a mano, y las noches de sueño del reloj | Presión arterial, Peso, Datos del reloj, Sueño, Gráficos y métricas |
| REL-002 | Todo lo que mide el reloj, con su historial, más glucosa y hábitos | Corazón y oxígeno, Pasos y actividades, Sueño, Glucosa, Hábitos, Datos del reloj |
| REL-003 | Exámenes, citas, vacunas y medicamentos, con sus recordatorios | Exámenes y documentos médicos, Citas médicas, Vacunas, Medicamentos, Avisos |
| REL-004 | Fotos, dictado y asistente con permisos; gimnasio | Fotos y borradores, Uso desde Akashic, Gimnasio, Control de mis datos |
| REL-005 | Gráficas comparadas, filtradas y cruzadas; registros del Akashic anterior | Gráficos y métricas, Pasos y actividades, Control de mis datos |
| REL-006 | Asociaciones, recuperación, tendencias, resúmenes y avisos por valores; instalación con Docker | Análisis de mi salud, Avisos, Hábitos |

**Cómo se repartieron (pedido del dueño, 2026-12-25):** cada release mezcla secciones que no comparten archivos, para trabajar tres o cuatro historias a la vez. Las olas y la simulación están en `docs/backlog.md`, "Trabajo en paralelo".

## Fuera de alcance
- **Chat, Telegram, WhatsApp, Discord y la IA:** son de la aplicación Akashic.
- **Dibujar las pantallas y los gráficos:** es del módulo de interfaz. Aquí se define qué datos entrega Salud para pintarlos.
- **Cruces con Finanzas, Agenda u otros módulos:** se resuelven fuera de Salud.
- **Diagnóstico, tratamientos y emergencias.**
- **Varios usuarios o compartir datos con otras personas.**
- **Fitbit u otros relojes.** Solo existe el Huawei Watch GT 5.
- **Nutrición y conteo de calorías.** No se han pedido.
- **Agenda general.** Aquí solo van las citas médicas.
- **Respaldos.** Los hace el sistema de respaldo general del dueño.

## Restricciones
- Los datos del reloj llegan por Health Sync a Google Drive. Es la fuente decidida.
- Health Sync a veces se detiene hasta que se abre. Salud no puede evitarlo, solo avisar.
- Tras un corte de más de una semana, pueden faltar noches de sueño en Drive.
- El servidor es una laptop vieja con Ubuntu y poca memoria: el sistema debe ser ligero.
- Si el servidor se apaga, no hay avisos ni consultas hasta que vuelva. El usuario acepta este límite.
- Los datos de salud son sensibles y se guardan en infraestructura propia.
- **Este repositorio es solo backend** (decisión del dueño, 2026-12-25, registrada en Akashic Finanzas, CH-001): todas las pantallas van en el repositorio de la aplicación.
- **El repositorio es público:** ningún dato de salud real entra aquí, tampoco en pruebas, capturas ni informes (EN-008).

## Supuestos e incertidumbres ("por definir")
| Tema | Impacto | Cómo se resuelve |
|---|---|---|
| Confirmar qué cuenta como minuto activo | US-040 | Hay una propuesta en la historia |
| Fórmula de los puntajes de sueño y de recuperación | US-026, US-068 | Propuesta con sus pesos, aprobada por el dueño |
| Cuántos días hacen falta para mostrar una asociación | US-057, US-058, US-069 | Propuesta al refinar |
| Límites de los avisos y rangos de referencia de presión, glucosa y oxígeno | US-076, US-077, EPIC-019 | Decisión del dueño, con referencia médica citada |
| De dónde sale el estrés que mide el reloj | Sin historia por ahora | Hoy no llega a Drive; se agrega si aparece una fuente |
| Hábitos y registros existentes en la base anterior | US-090 | Inventario de los datos antes de migrar |
| Columnas de los archivos de actividades y nombres de los archivos: las notas técnicas no los traen | EN-008, US-041 y US-134 | Resuelto (SP-001, 2026-12-30): están en `docs/spikes/SP-001.md`, y las muestras, en `context/muestras/` (local) |
| Un MCP en el núcleo de Akashic o uno por servicio (Finanzas C14) | Ningún ítem por ahora: Salud solo ofrece su API | Decisión del dueño, en el repositorio de la aplicación |
| Si la cuenta de servicio lee bien las carpetas de Health Sync | US-081, US-083 | Resuelto (SP-001, 2026-12-30): sí, según ADR-002 |
| Dónde vive la IA y qué parte corre en el servidor | US-104 y REL-004 | Decisión del dueño, fuera de este repositorio (arquitectura §10) |
| Memoria real de la laptop servidor (unos 4 GB, por confirmar) | Despliegue y meta de 300 ms por gráfica | El dueño la confirma antes de EN-015 |

## Riesgos iniciales
| Riesgo | Efecto | Mitigación |
|---|---|---|
| Health Sync deja de funcionar o cambia sus archivos | Faltan datos o se leen mal | US-085, US-088, US-089 y EN-002 |
| Contar datos duplicados | Cifras infladas y pérdida de confianza | R6, EN-003 y EN-008 |
| Sacar conclusiones con pocos días | Consejos equivocados | R9 |
| Interpretar un aviso o a la IA como diagnóstico | Daño a la persona | R10 |
| Volver a mandar demasiados mensajes | Se ignoran, incluso los importantes | R13 y US-080 |
| Confiar solo en Akashic para tomar un medicamento | Una toma perdida si el servidor o internet fallan | Tener otra alarma para medicamentos delicados |
| Construir demasiado de una vez | Repetir el problema de la versión anterior | Historias pequeñas y verificadas una por una |

## Aprobaciones
- Dueño del producto: KeylorBrenes
- PR de la incepción: el de la rama `spec/inception`
- Fecha y versión aprobadas: las del merge de ese PR
