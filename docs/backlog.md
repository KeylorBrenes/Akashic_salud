# Backlog — Akashic Salud

Fuente única del backlog (AES 02 §11). Las vistas (tablero HTML) se generan desde aquí, en un solo sentido. Los cambios pasan por pull request.

**Visión:** que el dueño vea en un solo lugar cómo está, cómo viene cambiando y qué parece influir en su salud, con lo que mide su reloj y lo que él registra, sin revisar si los datos llegaron y con cifras que siempre calcula Salud, nunca la IA.
**Stack:** Rust (workspace de Cargo) · API Axum + Tokio + SQLx + utoipa · PostgreSQL propio · Docker Compose, al final (EN-015). Solo backend: las pantallas viven en el repositorio de la aplicación (ADR-001).

Las historias y los enablers EN-001 a EN-012 conservan el ID y el texto del brief del dueño. US-094 y US-095 se retiraron allí y no se reutilizan. La incepción añadió cinco ítems: EN-013, EN-014, EN-015, SP-001 y SP-002.

## Releases
| Release | Objetivo (lo que el usuario ya puede hacer) | Estado |
|---|---|---|
| REL-001 | Anotar su presión y su peso, corregirlos y ver cómo cambian; y ver sus noches de sueño con sus fases, subiendo los archivos del reloj o dejando que entren solos | In progress |
| REL-002 | Ver todo lo que mide el reloj (pulso, oxígeno, pasos, actividades y sueño a fondo) con su historial desde junio de 2025, y anotar glucosa y hábitos | Planned |
| REL-003 | Tener a mano sus exámenes, citas, vacunas y medicamentos, y recibir a tiempo los recordatorios que importan | Planned |
| REL-004 | Registrar con una foto o por dictado, con el asistente bajo permiso, y llevar el gimnasio | Planned |
| REL-005 | Comparar, filtrar y cruzar cualquier dato en gráficas, con su rango normal y los hechos que lo explican, y con los registros del Akashic anterior | Planned |
| REL-006 | Entender qué influye en su salud: asociaciones, recuperación, tendencias, resúmenes y avisos por valores preocupantes | Planned |

Solo el release en curso es compromiso; los siguientes son una previsión (AES 02 §12). Como la interfaz va en otro repositorio, "ver" significa aquí que la API entrega los datos y las series ya calculados (R15).

## Items
| ID | Tipo | Épica | Título | Requiere | Puntos | Prioridad | Release | Severidad | Estado |
|---|---|---|---|---|---|---|---|---|---|
| EN-001 | Enabler | — | Para probar las historias de punta a punta, necesitamos el servicio funcionando con un caso mínimo y sus comprobaciones automáticas | — | 5 | P0 | REL-001 | — | Draft |
| BUG-001 | Bug | — | La base de datos no pone tope a las esperas ni a las comprobaciones simultáneas, y una opción mal escrita en su dirección se ignora sin aviso | EN-001 | 2 | P0 | REL-001 | Menor | Draft |
| CH-001 | Chore | — | Para que la CI no falle al azar, necesitamos otra fuente de la imagen de PostgreSQL cuando la primera niega la descarga | EN-001 | 1 | P0 | REL-001 | — | Accepted |
| SP-001 | Spike | Datos del reloj | Para programar la carga automática sin sorpresas, necesitamos comprobar que una cuenta de servicio de Google lee las cinco carpetas de Health Sync: listar, detectar novedades y descargar | — | 2 | P0 | REL-001 | — | Draft |
| EN-008 | Enabler | Datos del reloj | Para probar sin exponer datos reales, necesitamos un conjunto de datos de ejemplo con los casos raros conocidos | — | 3 | P0 | REL-001 | — | Draft |
| EN-005 | Enabler | — | Para que los días coincidan con la realidad, necesitamos tratar las fechas en la hora de Costa Rica | EN-001 | 2 | P0 | REL-001 | — | Draft |
| EN-012 | Enabler | Gráficos y métricas | Para que la pantalla, los resúmenes y la IA digan siempre el mismo número, necesitamos que cada métrica se calcule en un solo lugar | EN-001 | 3 | P0 | REL-001 | — | Draft |
| EN-014 | Enabler | Control de mis datos | Para poder corregir y borrar en cualquier sección (R7), necesitamos un único mecanismo de historial de cambios y de borrado recuperable | EN-001, BUG-001 | 3 | P0 | REL-001 | — | Draft |
| EN-006 | Enabler | Datos del reloj | Para cambiar de fuente sin rehacer Salud, necesitamos que cada fuente se conecte de la misma manera | EN-001 | 5 | P0 | REL-001 | — | Draft |
| EN-013 | Enabler | Control de mis datos | Para que nadie más en la red lea mis datos de salud, necesitamos que la API solo responda a aplicaciones con su token | EN-001 | 3 | P0 | REL-001 | — | Draft |
| EN-007 | Enabler | — | Para proteger la privacidad, necesitamos que los registros de actividad del sistema no contengan datos de salud | EN-001 | 2 | P1 | REL-001 | — | Draft |
| EN-011 | Enabler | — | Para que el respaldo general del dueño sirva también para la base, necesitamos dejar cada día una copia completa y consistente en un archivo | EN-001 | 2 | P1 | REL-001 | — | Draft |
| US-105 | Story | Uso desde Akashic | Como aplicación Akashic, quiero saber si Salud está disponible, para informarlo sin afectar a los demás módulos | EN-001 | 1 | P2 | REL-001 | — | Draft |
| US-001 | Story | Presión arterial | Como usuario, quiero registrar una lectura de presión, para llevar el control sin papel | EN-001, BUG-001 | 3 | P1 | REL-001 | — | Draft |
| US-002 | Story | Presión arterial | Como usuario, quiero ver mis lecturas de presión de un período, para saber cómo he estado | US-001, EN-005 | 2 | P1 | REL-001 | — | Draft |
| US-003 | Story | Presión arterial | Como usuario, quiero ver el promedio, el mínimo y el máximo de mi presión en un período, para no sacar la cuenta a mano | US-002, EN-012 | 2 | P1 | REL-001 | — | Draft |
| US-004 | Story | Presión arterial | Como usuario, quiero ver una gráfica de mi presión, para notar si sube o baja | US-002, US-143 | 2 | P2 | REL-001 | — | Draft |
| US-006 | Story | Presión arterial | Como usuario, quiero corregir una lectura de presión, para arreglar un error al escribirla | US-001, EN-014 | 2 | P1 | REL-001 | — | Draft |
| US-007 | Story | Presión arterial | Como usuario, quiero borrar una lectura de presión, para quitar una que no vale | US-001, EN-014 | 1 | P2 | REL-001 | — | Draft |
| US-008 | Story | Peso | Como usuario, quiero registrar mi peso, para seguir su evolución | EN-001, BUG-001 | 2 | P1 | REL-001 | — | Draft |
| US-009 | Story | Peso | Como usuario, quiero ver la tendencia de mi peso en un período, para no guiarme por los cambios de un solo día | US-008, US-143 | 3 | P1 | REL-001 | — | Draft |
| US-010 | Story | Peso | Como usuario, quiero corregir un peso registrado, para arreglar un error | US-008, EN-014 | 2 | P2 | REL-001 | — | Draft |
| US-011 | Story | Peso | Como usuario, quiero borrar un peso registrado, para quitar uno que no vale | US-008, EN-014 | 1 | P2 | REL-001 | — | Draft |
| US-143 | Story | Gráficos y métricas | Como aplicación Akashic, quiero recibir cada gráfica con sus puntos y métricas ya calculados, para solo pintarla | EN-012, EN-005 | 5 | P0 | REL-001 | — | Draft |
| EN-002 | Enabler | Datos del reloj | Para poder corregir una mala lectura de archivos, necesitamos guardar cada archivo original y poder volver a procesarlo | EN-006 | 3 | P0 | REL-001 | — | Draft |
| EN-003 | Enabler | Datos del reloj | Para no contar un dato dos veces, necesitamos reconocerlo aunque llegue en archivos diarios, semanales y mensuales | EN-006 | 3 | P0 | REL-001 | — | Draft |
| US-134 | Story | Datos del reloj | Como usuario, quiero subir a mano un archivo de datos del reloj, para recuperarlos si falla la vía automática | EN-002, EN-003, EN-008 | 5 | P0 | REL-001 | — | Draft |
| US-081 | Story | Datos del reloj | Como usuario, quiero que los datos del reloj entren solos cada día, para no tener que hacer nada | SP-001, US-134 | 5 | P1 | REL-001 | — | Draft |
| US-084 | Story | Datos del reloj | Como usuario, quiero ver cuándo llegaron los últimos datos, para saber si estoy viendo información actual | US-134 | 2 | P1 | REL-001 | — | Draft |
| US-088 | Story | Datos del reloj | Como dueño, quiero saber qué archivo no se pudo leer y por qué, para corregirlo | US-134 | 2 | P1 | REL-001 | — | Draft |
| EN-004 | Enabler | Sueño | Para mostrar noches correctas, necesitamos aceptar que un archivo posterior corrija una noche ya guardada | EN-003, EN-005 | 3 | P0 | REL-001 | — | Draft |
| US-023 | Story | Sueño | Como usuario, quiero ver cuánto dormí anoche, para saber si descansé lo suficiente | US-134, EN-004 | 5 | P1 | REL-001 | — | Draft |
| US-024 | Story | Sueño | Como usuario, quiero ver las fases de una noche (profundo, ligero, REM y despierto), para conocer la calidad de mi sueño | US-023 | 3 | P1 | REL-001 | — | Draft |
| US-012 | Story | Glucosa | Como usuario, quiero registrar una lectura de glucosa con su momento (en ayunas, antes o después de comer), para poder compararla bien | EN-001 | 2 | P2 | REL-002 | — | Draft |
| US-013 | Story | Glucosa | Como usuario, quiero ver mis lecturas de glucosa de un período, para conocer su comportamiento | US-012, EN-005 | 2 | P2 | REL-002 | — | Draft |
| US-014 | Story | Glucosa | Como usuario, quiero corregir una lectura de glucosa, para arreglar un error | US-012, EN-014 | 2 | P2 | REL-002 | — | Draft |
| US-015 | Story | Glucosa | Como usuario, quiero borrar una lectura de glucosa, para quitar una que no vale | US-012, EN-014 | 1 | P2 | REL-002 | — | Draft |
| US-032 | Story | Corazón y oxígeno | Como usuario, quiero ver mi pulso a lo largo de un día, para saber cómo respondió mi cuerpo | US-134, US-143 | 3 | P1 | REL-002 | — | Draft |
| US-033 | Story | Corazón y oxígeno | Como usuario, quiero ver mi pulso en reposo por día, para seguir mi condición general | US-032 | 3 | P1 | REL-002 | — | Draft |
| US-034 | Story | Corazón y oxígeno | Como usuario, quiero ver mi oxígeno en sangre de una noche o un período, para detectar bajas | US-134, US-143 | 3 | P1 | REL-002 | — | Draft |
| US-035 | Story | Corazón y oxígeno | Como usuario, quiero registrar a mano mi variabilidad cardíaca, para seguirla aunque el reloj no la exporte | EN-001 | 2 | P2 | REL-002 | — | Draft |
| US-036 | Story | Corazón y oxígeno | Como usuario, quiero ver la evolución de mi variabilidad cardíaca, para relacionarla con mi descanso | US-035, US-143 | 2 | P2 | REL-002 | — | Draft |
| US-037 | Story | Pasos y actividades | Como usuario, quiero ver mis pasos por día en un período, para saber qué tanto me muevo | US-134, US-143 | 3 | P1 | REL-002 | — | Draft |
| US-038 | Story | Pasos y actividades | Como usuario, quiero cambiar desde cuántos pasos un día cuenta como activo, para subir la meta poco a poco | US-037 | 2 | P2 | REL-002 | — | Draft |
| US-040 | Story | Pasos y actividades | Como usuario, quiero ver mis minutos activos por semana, para saber si hago suficiente ejercicio | US-037, US-041 | 3 | P2 | REL-002 | — | Draft |
| US-041 | Story | Pasos y actividades | Como usuario, quiero ver la lista de mis actividades (caminar, correr, bicicleta), para repasar lo que hice | US-134, EN-005 | 5 | P1 | REL-002 | — | Draft |
| US-042 | Story | Pasos y actividades | Como usuario, quiero ver el detalle de una actividad, para saber cómo me fue | US-041 | 3 | P1 | REL-002 | — | Draft |
| US-044 | Story | Pasos y actividades | Como usuario, quiero ver cuánto tiempo pasé en cada zona de pulso en una actividad, para saber qué tan intensa fue | US-042, US-032 | 3 | P2 | REL-002 | — | Draft |
| US-025 | Story | Sueño | Como usuario, quiero comparar mis noches de una semana, un mes o un año, para ver cómo evoluciona mi sueño | US-023, US-143 | 3 | P1 | REL-002 | — | Draft |
| US-027 | Story | Sueño | Como usuario, quiero definir cuántas horas quiero dormir, para medirme contra mi propia meta | US-023 | 1 | P2 | REL-002 | — | Draft |
| US-028 | Story | Sueño | Como usuario, quiero ver mi deuda de sueño acumulada, para saber cuánto me falta recuperar | US-027 | 3 | P2 | REL-002 | — | Draft |
| US-029 | Story | Sueño | Como usuario, quiero ver qué tan regulares son mis horarios de sueño, para mejorar mi rutina | US-023, US-143 | 3 | P2 | REL-002 | — | Draft |
| US-030 | Story | Sueño | Como usuario, quiero ver mis siestas separadas de la noche, para que no alteren mis promedios | US-023 | 3 | P1 | REL-002 | — | Draft |
| US-054 | Story | Hábitos | Como usuario, quiero registrar un hábito (café, té, suplemento, aromaterapia), para ver después si influye en mi salud | EN-001 | 3 | P1 | REL-002 | — | Draft |
| US-055 | Story | Hábitos | Como usuario, quiero crear mis propios tipos de hábito, para registrar lo que me interese | US-054 | 2 | P2 | REL-002 | — | Draft |
| US-056 | Story | Hábitos | Como usuario, quiero ver los hábitos que registré en un período, para repasarlos | US-054, EN-005 | 2 | P2 | REL-002 | — | Draft |
| US-059 | Story | Hábitos | Como usuario, quiero corregir un hábito registrado, para arreglar un error | US-054, EN-014 | 2 | P2 | REL-002 | — | Draft |
| US-060 | Story | Hábitos | Como usuario, quiero borrar un hábito registrado, para quitar uno que no vale | US-054, EN-014 | 1 | P2 | REL-002 | — | Draft |
| US-082 | Story | Datos del reloj | Como dueño, quiero cargar el historial que ya tengo guardado, para no empezar de cero | US-134 | 5 | P1 | REL-002 | — | Draft |
| US-083 | Story | Datos del reloj | Como usuario, quiero pedir una actualización en el momento, para ver una actividad que acabo de terminar | US-081 | 2 | P2 | REL-002 | — | Draft |
| US-087 | Story | Datos del reloj | Como usuario, quiero ver qué días o noches me faltan, para recuperarlos | US-084, US-023 | 3 | P2 | REL-002 | — | Draft |
| US-135 | Story | Gráficos y métricas | Como usuario, quiero ver cualquiera de mis datos en una gráfica por día, semana, mes, año o fechas a mi gusto, para seguirlo como en una aplicación de salud | US-143 | 5 | P1 | REL-002 | — | Draft |
| EN-009 | Enabler | Exámenes y documentos médicos | Para no perder ni duplicar documentos, necesitamos guardarlos con el mismo estándar que Finanzas | EN-001 | 3 | P0 | REL-003 | — | Draft |
| US-061 | Story | Exámenes y documentos médicos | Como usuario, quiero subir un examen en fotos o PDF con un formulario, para tenerlo siempre a mano | EN-009 | 5 | P1 | REL-003 | — | Draft |
| US-107 | Story | Exámenes y documentos médicos | Como usuario, quiero guardar otros documentos médicos, para tener todo en un solo lugar | US-061 | 2 | P2 | REL-003 | — | Draft |
| US-108 | Story | Exámenes y documentos médicos | Como usuario, quiero buscar mis documentos por tipo, fecha o lugar, para encontrarlos rápido | US-061 | 2 | P2 | REL-003 | — | Draft |
| US-109 | Story | Exámenes y documentos médicos | Como usuario, quiero descargar el documento original, para llevarlo o enviarlo | US-061 | 1 | P2 | REL-003 | — | Draft |
| US-066 | Story | Exámenes y documentos médicos | Como usuario, quiero corregir los datos de un examen o documento, para arreglar un error | US-061, EN-014 | 2 | P2 | REL-003 | — | Draft |
| US-067 | Story | Exámenes y documentos médicos | Como usuario, quiero borrar un examen o documento, para quitar uno que subí por error | US-061, EN-014 | 2 | P2 | REL-003 | — | Draft |
| US-062 | Story | Exámenes y documentos médicos | Como usuario, quiero escribir los resultados de un examen, para poder consultarlos | US-061 | 3 | P1 | REL-003 | — | Draft |
| US-064 | Story | Exámenes y documentos médicos | Como usuario, quiero ver un examen con sus resultados, para prepararme para una consulta | US-062 | 3 | P1 | REL-003 | — | Draft |
| EN-010 | Enabler | Avisos, recordatorios y resúmenes | Para que los recordatorios lleguen a tiempo, necesitamos que sobrevivan a un reinicio del servidor | EN-005 | 5 | P0 | REL-003 | — | Draft |
| US-104 | Story | Uso desde Akashic | Como aplicación Akashic, quiero saber si hay avisos pendientes de Salud, para entregarlos por el canal que use el usuario | EN-010, EN-013 | 3 | P0 | REL-003 | — | Draft |
| US-080 | Story | Avisos, recordatorios y resúmenes | Como usuario, quiero apagar un tipo de aviso, para recibir solo los que me sirven | US-104 | 2 | P2 | REL-003 | — | Draft |
| US-085 | Story | Datos del reloj | Como usuario, quiero un aviso si pasan 48 horas sin datos nuevos, para arreglarlo antes de perder noches de sueño | US-084, US-104 | 3 | P1 | REL-003 | — | Draft |
| US-086 | Story | Datos del reloj | Como usuario, quiero abrir Health Sync desde ese aviso, para resolverlo con un toque | US-085 | 1 | P3 | REL-003 | — | Draft |
| US-112 | Story | Citas médicas | Como usuario, quiero registrar una cita médica, para no olvidarla | EN-001 | 3 | P1 | REL-003 | — | Draft |
| US-113 | Story | Citas médicas | Como usuario, quiero adjuntar la foto del papel de la cita, para tener el comprobante | US-112, EN-009 | 2 | P2 | REL-003 | — | Draft |
| US-115 | Story | Citas médicas | Como usuario, quiero ver mis próximas citas, para organizarme | US-112, EN-005 | 2 | P1 | REL-003 | — | Draft |
| US-116 | Story | Citas médicas | Como usuario, quiero cambiar los datos de una cita, para reflejar una reprogramación | US-112, EN-014 | 2 | P1 | REL-003 | — | Draft |
| US-117 | Story | Citas médicas | Como usuario, quiero cancelar una cita, para dejar de recibir recordatorios | US-112, EN-014 | 2 | P2 | REL-003 | — | Draft |
| US-118 | Story | Citas médicas | Como usuario, quiero recibir recordatorios escalonados de una cita, para llegar preparado | US-112, US-104 | 3 | P1 | REL-003 | — | Draft |
| US-119 | Story | Vacunas | Como usuario, quiero registrar una vacuna que me puse, para llevar mi historial | EN-009 | 3 | P2 | REL-003 | — | Draft |
| US-120 | Story | Vacunas | Como usuario, quiero ver mi historial de vacunas, para saber cuáles tengo y desde cuándo | US-119 | 2 | P2 | REL-003 | — | Draft |
| US-121 | Story | Vacunas | Como usuario, quiero corregir una vacuna registrada, para arreglar un error | US-119, EN-014 | 2 | P3 | REL-003 | — | Draft |
| US-122 | Story | Vacunas | Como usuario, quiero borrar una vacuna registrada, para quitar una que no vale | US-119, EN-014 | 1 | P3 | REL-003 | — | Draft |
| US-123 | Story | Vacunas | Como usuario, quiero poner la fecha de mi próxima vacuna o examen de control, para que me lo recuerden | US-119, US-104 | 3 | P2 | REL-003 | — | Draft |
| US-124 | Story | Medicamentos | Como usuario, quiero registrar un medicamento que tomo, para tener claro mi tratamiento | EN-001 | 3 | P1 | REL-003 | — | Draft |
| US-125 | Story | Medicamentos | Como usuario, quiero ver mis medicamentos actuales y pasados, para mostrarlos en una consulta | US-124 | 2 | P2 | REL-003 | — | Draft |
| US-126 | Story | Medicamentos | Como usuario, quiero que me recuerden cada toma, para no saltármela | US-124, US-104 | 3 | P1 | REL-003 | — | Draft |
| US-127 | Story | Medicamentos | Como usuario, quiero marcar una toma como hecha, para saber si ya la tomé | US-124 | 2 | P2 | REL-003 | — | Draft |
| US-128 | Story | Medicamentos | Como usuario, quiero ver qué tomas marqué y cuáles no, para conocer mi constancia | US-127 | 2 | P2 | REL-003 | — | Draft |
| US-129 | Story | Medicamentos | Como usuario, quiero corregir los datos de un medicamento, para reflejar lo que indicó el médico | US-124, EN-014 | 2 | P2 | REL-003 | — | Draft |
| US-130 | Story | Medicamentos | Como usuario, quiero dar por terminado un tratamiento, para dejar de recibir recordatorios | US-124, EN-014 | 2 | P2 | REL-003 | — | Draft |
| US-079 | Story | Avisos, recordatorios y resúmenes | Como usuario, quiero elegir a qué hora llegan los recordatorios, para que se ajusten a mi rutina | US-078 | 2 | P2 | REL-004 | — | Draft |
| US-016 | Story | Fotos y borradores | Como usuario, quiero adjuntar una foto del aparato a una lectura, para conservar el comprobante | US-001, US-008, US-012, EN-009 | 3 | P1 | REL-004 | — | Draft |
| US-017 | Story | Fotos y borradores | Como usuario, quiero mandar solo la foto y completar los números después, para no perder la lectura si estoy apurado | US-016 | 3 | P1 | REL-004 | — | Draft |
| US-018 | Story | Fotos y borradores | Como usuario, quiero ver la foto original de una lectura, para comprobar un valor dudoso | US-016 | 1 | P2 | REL-004 | — | Draft |
| US-019 | Story | Fotos y borradores | Como asistente, quiero enviar como borrador los valores que leí en una foto, para que el usuario no tenga que escribirlos | US-016 | 5 | P0 | REL-004 | — | Draft |
| US-020 | Story | Fotos y borradores | Como usuario, quiero ver mis borradores pendientes, para saber qué me falta revisar | US-019 | 2 | P1 | REL-004 | — | Draft |
| US-021 | Story | Fotos y borradores | Como usuario, quiero confirmar un borrador, para que cuente como lectura | US-020 | 3 | P0 | REL-004 | — | Draft |
| US-022 | Story | Fotos y borradores | Como usuario, quiero descartar un borrador, para que una lectura equivocada no entre | US-020 | 1 | P1 | REL-004 | — | Draft |
| US-047 | Story | Gimnasio | Como usuario, quiero registrar una sesión de gimnasio con ejercicios, series, repeticiones y peso, para llevar mi progreso | EN-001 | 5 | P1 | REL-004 | — | Draft |
| US-048 | Story | Gimnasio | Como usuario, quiero agregar mis propios ejercicios, para registrar los que no estén en la lista | US-047 | 2 | P2 | REL-004 | — | Draft |
| US-049 | Story | Gimnasio | Como usuario, quiero guardar una rutina, para no escribir los mismos ejercicios cada vez | US-047 | 2 | P2 | REL-004 | — | Draft |
| US-050 | Story | Gimnasio | Como usuario, quiero ver cuánto levanté la última vez en un ejercicio, para decidir el peso de hoy | US-047 | 2 | P1 | REL-004 | — | Draft |
| US-051 | Story | Gimnasio | Como usuario, quiero ver mi progreso en un ejercicio, para saber si estoy avanzando | US-047, US-143 | 3 | P2 | REL-004 | — | Draft |
| US-052 | Story | Gimnasio | Como usuario, quiero corregir una sesión de gimnasio, para arreglar un error | US-047, EN-014 | 2 | P2 | REL-004 | — | Draft |
| US-053 | Story | Gimnasio | Como usuario, quiero borrar una sesión de gimnasio, para quitar una que no vale | US-047, EN-014 | 1 | P2 | REL-004 | — | Draft |
| US-078 | Story | Avisos, recordatorios y resúmenes | Como usuario, quiero que me recuerden medirme la presión si llevo una semana sin hacerlo, para tener al menos una idea de cómo está | US-001, US-104 | 2 | P2 | REL-004 | — | Draft |
| US-133 | Story | Avisos, recordatorios y resúmenes | Como usuario, quiero que me recuerden pesarme si llevo 15 días sin hacerlo, para no perder el seguimiento | US-008, US-104 | 2 | P2 | REL-004 | — | Draft |
| US-091 | Story | Control de mis datos | Como dueño, quiero ver el historial de cambios de un registro, para saber qué cambió, cuándo y quién lo pidió | EN-014 | 2 | P2 | REL-004 | — | Draft |
| US-092 | Story | Control de mis datos | Como dueño, quiero recuperar un registro borrado, para deshacer un error | EN-014 | 3 | P2 | REL-004 | — | Draft |
| US-096 | Story | Control de mis datos | Como dueño, quiero decidir qué puede ver y hacer cada aplicación conectada, para proteger mi información | EN-013 | 5 | P0 | REL-004 | — | Draft |
| US-097 | Story | Control de mis datos | Como dueño, quiero quitarle el acceso a una aplicación, para cortarlo si algo sale mal | US-096 | 2 | P1 | REL-004 | — | Draft |
| US-098 | Story | Uso desde Akashic | Como aplicación Akashic, quiero consultar cualquier dato de Salud por fechas y filtros, para mostrarlo en pantalla o en el chat | US-143 | 5 | P1 | REL-004 | — | Draft |
| US-099 | Story | Uso desde Akashic | Como aplicación Akashic, quiero recibir los resúmenes ya calculados junto con los datos, para que la IA no haga cuentas | US-098, EN-012 | 3 | P1 | REL-004 | — | Draft |
| US-100 | Story | Uso desde Akashic | Como aplicación Akashic, quiero saber si una respuesta tiene días faltantes o parciales, para advertírselo al usuario | US-098 | 2 | P1 | REL-004 | — | Draft |
| US-101 | Story | Uso desde Akashic | Como asistente, quiero conocer qué puede hacer Salud y con qué datos, para usar la función correcta | US-096 | 3 | P1 | REL-004 | — | Draft |
| US-102 | Story | Uso desde Akashic | Como asistente, quiero registrar lo que el usuario me dicta ("presión 120/80"), para que no tenga que llenar un formulario | US-021 | 3 | P1 | REL-004 | — | Draft |
| US-103 | Story | Uso desde Akashic | Como asistente, quiero proponer una corrección o un borrado, para que el usuario lo apruebe antes de aplicarse | US-021, EN-014 | 3 | P1 | REL-004 | — | Draft |
| US-063 | Story | Exámenes y documentos médicos | Como asistente, quiero enviar como borrador los resultados que leí en un examen, para que el usuario solo los revise | US-062, US-021 | 3 | P2 | REL-004 | — | Draft |
| US-106 | Story | Exámenes y documentos médicos | Como asistente, quiero enviar como borrador el tipo, la fecha y el lugar que leí en un documento, para que el usuario solo los confirme | US-061, US-021 | 3 | P2 | REL-004 | — | Draft |
| US-114 | Story | Citas médicas | Como asistente, quiero enviar como borrador la cita que leí en una foto, para que el usuario solo la confirme | US-113, US-021 | 3 | P2 | REL-004 | — | Draft |
| US-110 | Story | Exámenes y documentos médicos | Como usuario, quiero pedirle a Akashic que interprete un examen, para entender qué significa y qué hábitos podría mejorar | US-064 | 3 | P2 | REL-004 | — | Draft |
| US-111 | Story | Exámenes y documentos médicos | Como asistente, quiero guardar mi interpretación junto al examen, para que el usuario pueda releerla | US-110 | 3 | P2 | REL-004 | — | Draft |
| SP-002 | Spike | Control de mis datos | Para planificar la migración, necesitamos conocer qué registros tiene la base del Akashic anterior, con qué calidad, y a qué sección nueva va cada uno | — | 2 | P1 | REL-005 | — | Draft |
| US-090 | Story | Control de mis datos | Como dueño, quiero traer los registros del sistema anterior, para conservar mi historial | SP-002, US-001, US-008, US-054, US-047, EN-014 | 5 | P1 | REL-005 | — | Draft |
| US-005 | Story | Presión arterial | Como usuario, quiero comparar mis lecturas de la mañana con las de la noche, para saber si cambia según la hora | US-004 | 2 | P2 | REL-005 | — | Draft |
| US-026 | Story | Sueño | Como usuario, quiero un puntaje de sueño que muestre de qué se compone, para entender qué lo sube o lo baja | US-024, US-029 | 5 | P1 | REL-005 | — | Draft |
| US-031 | Story | Sueño | Como usuario, quiero ver qué noches se salieron de lo normal, para buscar qué pasó | US-025 | 3 | P2 | REL-005 | — | Draft |
| US-039 | Story | Pasos y actividades | Como usuario, quiero ver cuántos días activos tuve cada semana, para mantener la constancia | US-038, US-041, US-047 | 3 | P2 | REL-005 | — | Draft |
| US-043 | Story | Pasos y actividades | Como usuario, quiero ver el recorrido de una actividad en un mapa, para recordar por dónde fui | US-042 | 3 | P2 | REL-005 | — | Draft |
| US-045 | Story | Pasos y actividades | Como usuario, quiero comparar una actividad con otras mías parecidas, para saber si voy mejorando | US-042 | 3 | P2 | REL-005 | — | Draft |
| US-046 | Story | Pasos y actividades | Como usuario, quiero ver mis mejores marcas, para motivarme | US-042 | 2 | P3 | REL-005 | — | Draft |
| US-075 | Story | Avisos, recordatorios y resúmenes | Como usuario, quiero ver en cada actividad un comentario sobre cómo salió frente a las anteriores, para saber si mejoro | US-045 | 2 | P3 | REL-005 | — | Draft |
| US-065 | Story | Exámenes y documentos médicos | Como usuario, quiero ver cómo cambió un resultado entre exámenes, para notar una tendencia | US-062, US-143 | 3 | P2 | REL-005 | — | Draft |
| US-093 | Story | Control de mis datos | Como dueño, quiero exportar los datos que elija de un período, para llevarlos a una cita médica | US-098 | 3 | P2 | REL-005 | — | Draft |
| US-136 | Story | Gráficos y métricas | Como usuario, quiero filtrar una gráfica, para ver solo lo que me interesa | US-135 | 3 | P1 | REL-005 | — | Draft |
| US-137 | Story | Gráficos y métricas | Como usuario, quiero comparar un período con el anterior, para saber si mejoré o empeoré | US-135 | 3 | P1 | REL-005 | — | Draft |
| US-138 | Story | Gráficos y métricas | Como usuario, quiero poner dos datos en la misma gráfica (por ejemplo, sueño y presión), para verlos juntos | US-135 | 3 | P2 | REL-005 | — | Draft |
| US-139 | Story | Gráficos y métricas | Como usuario, quiero ver en la gráfica cuál es mi rango normal, para notar lo que se sale | US-135 | 3 | P2 | REL-005 | — | Draft |
| US-144 | Story | Gráficos y métricas | Como usuario, quiero anotar un hecho en una fecha (una gripe, un viaje, mucho estrés), para recordar qué pasó al ver mis datos | EN-014 | 2 | P2 | REL-005 | — | Draft |
| US-140 | Story | Gráficos y métricas | Como usuario, quiero ver marcados en la gráfica los hechos importantes, para entender un cambio | US-144, US-135, US-130 | 3 | P2 | REL-005 | — | Draft |
| US-141 | Story | Gráficos y métricas | Como usuario, quiero comparar mis datos de antes y durante un tratamiento, para comentarlo con mi médico | US-135, US-130 | 3 | P2 | REL-005 | — | Draft |
| US-142 | Story | Gráficos y métricas | Como usuario, quiero tocar un punto de la gráfica y ver su detalle, para saber de dónde salió | US-135, US-018 | 3 | P2 | REL-005 | — | Draft |
| US-057 | Story | Hábitos | Como usuario, quiero comparar los días con un hábito y sin él, para saber si se asocia con mi sueño, mi presión o mi pulso | US-056, US-025, US-003, US-033 | 5 | P1 | REL-006 | — | Draft |
| US-058 | Story | Hábitos | Como usuario, quiero ver qué hábitos se asocian más con cambios en mi salud, para saber cuáles probar o evitar | US-057 | 3 | P2 | REL-006 | — | Draft |
| US-068 | Story | Análisis de mi salud | Como usuario, quiero un puntaje diario de recuperación que muestre de qué se compone, para decidir si entreno fuerte o descanso | US-026, US-033, US-036 | 5 | P1 | REL-006 | — | Draft |
| US-069 | Story | Análisis de mi salud | Como usuario, quiero saber si dos de mis datos se mueven juntos (por ejemplo, sueño y presión), para entender qué influye en qué | US-057, US-138 | 3 | P2 | REL-006 | — | Draft |
| US-070 | Story | Análisis de mi salud | Como usuario, quiero ver las tendencias largas de mis datos, para notar cambios que no se ven día a día | US-135, US-139 | 3 | P2 | REL-006 | — | Draft |
| US-071 | Story | Análisis de mi salud | Como usuario, quiero ver los días en que varios datos salieron raros a la vez, para revisar qué pasó | US-031, US-139 | 3 | P2 | REL-006 | — | Draft |
| US-072 | Story | Avisos, recordatorios y resúmenes | Como usuario, quiero ver en una pantalla cómo estoy hoy, para no abrir cada sección | US-024, US-003, US-009, US-037, US-084 | 3 | P1 | REL-006 | — | Draft |
| US-073 | Story | Avisos, recordatorios y resúmenes | Como usuario, quiero ver en la aplicación lo más relevante de mi última noche, para saber cómo descansé | US-031 | 3 | P2 | REL-006 | — | Draft |
| US-074 | Story | Avisos, recordatorios y resúmenes | Como usuario, quiero recibir un resumen periódico de mi sueño con recomendaciones, para ver el panorama sin buscarlo | US-026, US-104 | 3 | P1 | REL-006 | — | Draft |
| US-131 | Story | Avisos, recordatorios y resúmenes | Como usuario, quiero recibir un resumen periódico de mi presión y mi peso, para saber cómo voy | US-003, US-009, US-104 | 3 | P2 | REL-006 | — | Draft |
| US-132 | Story | Avisos, recordatorios y resúmenes | Como usuario, quiero elegir cada cuánto llega cada resumen, para que no se vuelva ruido | US-074, US-131 | 2 | P2 | REL-006 | — | Draft |
| US-076 | Story | Avisos, recordatorios y resúmenes | Como usuario, quiero un aviso cuando un dato sea preocupante, para prestarle atención a tiempo | US-139, US-104 | 5 | P1 | REL-006 | — | Draft |
| US-077 | Story | Avisos, recordatorios y resúmenes | Como usuario, quiero definir desde qué valor me avisa, para no recibir avisos inútiles | US-076 | 2 | P1 | REL-006 | — | Draft |
| US-089 | Story | Datos del reloj | Como dueño, quiero cambiar la fuente de datos del reloj sin perder mi historial, para no depender de una sola app | US-081, EN-002, EN-003 | 5 | P2 | REL-006 | — | Draft |
| EN-015 | Enabler | — | Para instalar Salud en el servidor con un solo comando, necesitamos su imagen Docker y su `compose.yaml` con la base | EN-001, EN-011 | 3 | P1 | REL-006 | — | Draft |

## Trabajo en paralelo

**Carril** = una sección con sus propias carpetas (`docs/architecture.md`, "Carriles"). Dos ítems de carriles distintos se pueden trabajar a la vez, cada uno en su sesión; dos del mismo carril, uno después del otro. El carril de cada ítem está en las notas.

Cada **ola** junta ítems con los requisitos listos y carriles distintos. No hace falta terminar una ola para seguir: en cuanto un ítem se acepta, se toma el siguiente que quede libre. Lo que está libre en cada momento lo dice `node .claude/scripts/aes-items.mjs`; esta tabla es la foto de la incepción.

| Release | Ola | Se pueden trabajar a la vez |
|---|---|---|
| REL-001 | 1 | EN-001 (base) · SP-001 (drive) · EN-008 (ejemplos) |
| REL-001 | 2 | EN-005 (fechas) · EN-012 (metricas) · EN-014 (historial) · EN-006 (fuentes) · EN-013 (acceso) · EN-007 (registros) · EN-011 (respaldo) · US-001 (presion) · US-008 (peso) · US-105 (base) |
| REL-001 | 3 | US-143 (metricas) · EN-002 (originales) · EN-003 (lecturas) · US-002 (presion) · US-010 (peso) |
| REL-001 | 4 | US-134 (importacion) · EN-004 (sueno) · US-003 (presion) · US-009 (peso) |
| REL-001 | 5 | US-006 (presion) · US-081 (drive) · US-084 (importacion) · US-088 (originales) · US-023 (sueno) · US-011 (peso) |
| REL-001 | 6 | US-024 (sueno) · US-004 (presion) |
| REL-001 | 7 | US-007 (presion) |
| REL-002 | 1 | US-032 (corazon) · US-034 (oxigeno) · US-037 (pasos) · US-041 (actividades) · US-025 (sueno) · US-054 (habitos) · US-082 (importacion) · US-135 (metricas) · US-012 (glucosa) · US-035 (variabilidad) · US-083 (drive) |
| REL-002 | 2 | US-033 (corazon) · US-042 (actividades) · US-030 (sueno) · US-013 (glucosa) · US-036 (variabilidad) · US-038 (pasos) · US-055 (habitos) · US-087 (importacion) |
| REL-002 | 3 | US-014 (glucosa) · US-040 (pasos) · US-044 (actividades) · US-027 (sueno) · US-056 (habitos) |
| REL-002 | 4 | US-015 (glucosa) · US-028 (sueno) · US-059 (habitos) |
| REL-002 | 5 | US-029 (sueno) · US-060 (habitos) |
| REL-003 | 1 | EN-009 (documentos) · EN-010 (avisos) · US-112 (citas) · US-124 (medicamentos) |
| REL-003 | 2 | US-104 (avisos) · US-061 (documentos) · US-115 (citas) · US-119 (vacunas) · US-125 (medicamentos) |
| REL-003 | 3 | US-062 (examenes) · US-085 (importacion) · US-116 (citas) · US-126 (medicamentos) · US-107 (documentos) · US-080 (avisos) · US-120 (vacunas) |
| REL-003 | 4 | US-064 (examenes) · US-118 (citas) · US-108 (documentos) · US-123 (vacunas) · US-127 (medicamentos) · US-086 (importacion) |
| REL-003 | 5 | US-109 (documentos) · US-113 (citas) · US-128 (medicamentos) · US-121 (vacunas) |
| REL-003 | 6 | US-066 (documentos) · US-117 (citas) · US-129 (medicamentos) · US-122 (vacunas) |
| REL-003 | 7 | US-067 (documentos) · US-130 (medicamentos) |
| REL-004 | 1 | US-096 (acceso) · US-016 (fotos) · US-047 (gimnasio) · US-098 (consultas) · US-078 (avisos) · US-091 (historial) · US-110 (examenes) |
| REL-004 | 2 | US-019 (borradores) · US-017 (fotos) · US-050 (gimnasio) · US-097 (acceso) · US-099 (consultas) · US-101 (catalogo) · US-079 (avisos) · US-092 (historial) · US-111 (examenes) |
| REL-004 | 3 | US-020 (borradores) · US-100 (consultas) · US-018 (fotos) · US-048 (gimnasio) · US-133 (avisos) |
| REL-004 | 4 | US-021 (borradores) · US-049 (gimnasio) |
| REL-004 | 5 | US-022 (borradores) · US-102 (dictado) · US-051 (gimnasio) · US-063 (examenes) · US-106 (documentos) · US-114 (citas) |
| REL-004 | 6 | US-103 (dictado) · US-052 (gimnasio) |
| REL-004 | 7 | US-053 (gimnasio) |
| REL-005 | 1 | SP-002 (migracion) · US-026 (sueno) · US-136 (metricas) · US-005 (presion) · US-039 (pasos) · US-043 (actividades) · US-065 (examenes) · US-093 (exportar) · US-144 (hechos) · US-141 (tratamientos) · US-142 (detalle) |
| REL-005 | 2 | US-090 (migracion) · US-137 (metricas) · US-031 (sueno) · US-045 (actividades) · US-140 (hechos) |
| REL-005 | 3 | US-138 (metricas) · US-046 (actividades) |
| REL-005 | 4 | US-139 (metricas) · US-075 (actividades) |
| REL-006 | 1 | US-057 (asociaciones) · US-068 (recuperacion) · US-072 (hoy) · US-074 (resumenes) · US-076 (preocupantes) · US-070 (tendencias) · US-073 (sueno) · US-089 (fuentes) |
| REL-006 | 2 | US-077 (preocupantes) · US-058 (asociaciones) · US-071 (tendencias) · US-131 (resumenes) |
| REL-006 | 3 | US-069 (asociaciones) · US-132 (resumenes) |
| REL-006 | 4 | EN-015 (despliegue) |

Simulación con los puntos como duración y la regla de un ítem por carril:

| Release | Ítems | Puntos | Con 1 sesión | Con 3 sesiones | Con 4 sesiones | Tiempo con 3 o más activas (con 4 sesiones) |
|---|---|---|---|---|---|---|
| REL-001 | 31 | 87 | 87 | 32 | 26 (3,3 veces menos) | 81% |
| REL-002 | 29 | 77 | 77 | 27 | 23 (3,3 veces menos) | 74% |
| REL-003 | 32 | 78 | 78 | 29 | 22 (3,5 veces menos) | 82% |
| REL-004 | 32 | 87 | 87 | 31 | 25 (3,5 veces menos) | 84% |
| REL-005 | 20 | 59 | 59 | 22 | 19 (3,1 veces menos) | 68% |
| REL-006 | 15 | 51 | 51 | 19 | 16 (3,2 veces menos) | 75% |

Mide el orden, no horas: no cuenta la espera por tus aprobaciones ni la CI. El tramo más lento es el comienzo del REL-001, porque EN-001 crea el proyecto y mientras tanto solo pueden avanzar EN-008, que puede empezar ya, y SP-001, que espera la cuenta de servicio de Google. EN-015 va solo, al final, por decisión del dueño.

## Epics
| Épica | Qué hace el usuario |
|---|---|
| Presión arterial | Anota su presión, la corrige y ve cómo cambia |
| Peso | Anota su peso y sigue su tendencia |
| Glucosa | Anota su glucosa según el momento del día |
| Fotos y borradores | Registra con una foto y confirma lo que la IA leyó |
| Sueño | Ve sus noches, fases, siestas, deuda y regularidad |
| Corazón y oxígeno | Sigue su pulso, su oxígeno y su variabilidad cardíaca |
| Pasos y actividades | Ve cuánto se mueve y cómo le fue en cada actividad |
| Gimnasio | Registra sus sesiones y ve su progreso |
| Hábitos | Anota lo que consume o hace y ve si se asocia con su salud |
| Exámenes y documentos médicos | Guarda, busca y compara sus exámenes y papeles médicos |
| Análisis de mi salud | Entiende qué influye en qué y cómo se recupera |
| Avisos, recordatorios y resúmenes | Recibe pocos mensajes, solo los que importan |
| Datos del reloj | Deja que los datos del reloj entren solos y se entera si fallan |
| Control de mis datos | Ve cambios, recupera, exporta y decide quién accede |
| Uso desde Akashic | La aplicación y el asistente consultan y proponen |
| Citas médicas | Registra sus citas y llega preparado |
| Vacunas | Lleva su historial de vacunas y la próxima fecha |
| Medicamentos | Lleva sus tratamientos y sus tomas |
| Gráficos y métricas | Ve, filtra y compara cualquier dato en una gráfica |

## Notes
Reglas y límites que ya trae el brief (las R están en `docs/project-brief.md`) y el carril de cada ítem. El detalle va en `specs/<ID>/` cuando le toque.

- EN-001: Carril `base`. La usan: Todas. Incluye los tres paquetes (`dominio`, `fuentes`, `servidor`), la base con migraciones, la suite de aceptación y la distribución por carriles de `docs/architecture.md`. Es el único ítem que frena a los demás: va solo en código. Sin imagen Docker: es EN-015. Su PR `spec/EN-001-ci` ajusta dos líneas de `aes.yml`: sin navegadores, y `Cargo.toml` en vez de `src` como señal de que ya hay código.
- BUG-001: Carril `base`. Origen: EN-001 (verificación de TASK-001; hallazgos F-1, F-2 y F-3). Está solo en `dev`. Va antes de US-001, US-008 y EN-014, las primeras que guardan datos. Comportamiento correcto:
  1. Cada llamada a `BaseDeDatos::conexiones` contesta dentro de un plazo, haya las que haya a la vez. Hoy esperan en fila: con la base muda y un plazo de 1 s, cinco contestaron a 1, 2, 3, 4 y 5 s.
  2. Las comprobaciones de `/api/ready` abiertas a la vez tienen un tope que cabe en las 15 conexiones del servidor, y con la base sana ninguna da 503 por esa causa. Hoy no hay tope (visto en el código, sin reproducir).
  3. Un parámetro desconocido en `DATABASE_URL` impide arrancar: código 2, nombra la variable y no muestra el valor (dueño, 2026-12-26). Hoy `?sslmod=…` se ignora sin aviso.
  Severidad Menor: hoy ninguna ruta usa `conexiones` y ningún criterio aceptado se rompe.
- CH-001: Sin carril. T0, cerrado sin código: lo resolvió AES 2.26.0. La CI guarda su propia copia de cada imagen de `ci/aes-images.txt` en `ghcr.io` (`ci/aes-images.sh`), la refresca cada lunes y, si faltara, prueba Amazon, la copia de Google y, como último recurso, Docker Hub. Comprobado en las corridas 52062743071 y 52062923808 (`from CI's own copy`) y en el refresco 52377623398. Origen: EN-005. El 2026-12-26, `public.ecr.aws` negó tres veces la descarga (`Data limit exceeded`; corridas 51992558145, 52000767639 y 52000995865). `ci/postgres.sh` no cambia: usa la imagen por su nombre de siempre, que la CI deja lista antes.
- SP-001: Carril `drive`. Añadido en la incepción: la arquitectura pide probarlo antes de programar el resto. Necesita que el dueño cree la cuenta de servicio y le comparta las carpetas como lectora. Comprueba también cómo se llaman los archivos dentro de cada carpeta y cada cuánto cambian. No necesita EN-001.
- EN-008: Carril `ejemplos`. La usan: Todas las de importación y análisis. 25 CSV inventados, con fechas de 2019 y diez casos raros, en `fuentes/tests/ejemplos/`. Cada caso se busca por su `id` en `fuentes/tests/ejemplos/catalogo.json`. El formato está en `docs/architecture.md` ("Contrato del formato de Health Sync"). Las muestras reales siguen solo en `context/muestras/` (local).
- EN-005: Carril `fechas`. La usan: Todas las que usan fechas.
- EN-012: Carril `metricas`. La usan: Todas las que muestran métricas.
- EN-014: Carril `historial`. Añadido en la incepción: sin él, la primera "corregir" de cada sección inventaría su propio historial. Verlo es US-091 y recuperar, US-092.
- EN-006: Carril `fuentes`. La usan: US-089. Interfaces `Recolector` y `Traductor`, modelo común y la prueba del reloj inventado. No incluye traductores reales: cada señal trae el suyo con su historia. El `Traductor` recibe el archivo original, sea del formato que sea: el respaldo previsto entrega SQLite, no CSV (US-089).
- EN-013: Carril `acceso`. Añadido en la incepción: la arquitectura pide un token por aplicación y el brief solo trae los permisos (US-096). T3.
- EN-007: Carril `registros`. La usan: Todas. Incluye los tipos de `dominio::fuentes`: el `Debug` de `Lote` y de sus lecturas muestra el nombre del archivo y valores de salud. También los de `dominio::metricas`, cuyo `Debug` muestra las cifras (EN-012). Hoy nada los registra (EN-006, hallazgo F-2).
- EN-011: Carril `respaldo`. La usan: Todas. La versión de `pg_dump` tiene que ser igual o mayor que la de la base.
- US-105: Carril `base`. R11.
- US-001: Carril `presion`. Sistólica, diastólica, fecha y hora; pulso y nota opcionales.
- US-002: Carril `presion`. Por fechas o por "últimos N días".
- US-003: Carril `presion`. R2; indica cuántas lecturas hay.
- US-004: Carril `presion`. R4.
- US-006: Carril `presion`. R7.
- US-007: Carril `presion`. R7.
- US-008: Carril `peso`. En kilogramos.
- US-009: Carril `peso`. Muestra las mediciones y su promedio de 7 días.
- US-010: Carril `peso`. R7.
- US-011: Carril `peso`. R7.
- US-143: Carril `metricas`. R15. Motor de series: cada sección registra las suyas en su propio archivo.
- EN-002: Carril `originales`. La usan: US-081, US-082, US-088. El original se reconoce y se guarda por la huella de su contenido: Health Sync reemplaza cada archivo por otro con el mismo nombre, y algunos nombres llevan `:` (ADR-002). Volver a procesar un original con `servidor::lecturas::guardar` y su misma fecha corrige los datos (EN-003, D-04); un dato que el traductor corregido ya no entregue no se borra. `guardar` abre su propia transacción: reprocesar varios archivos en una sola pide ampliarlo.
- EN-003: Carril `lecturas`. La usan: US-081, US-082, US-089. Un mes puede venir solo en el archivo mensual: ningún tipo de archivo se da por sobrante. Ejemplos (EN-008): `mismo-dato-en-tres-archivos` y `mes-solo-mensual`.
- US-134: Carril `importacion`. R1, R6; mismo resultado que la carga automática. Primer camino completo de los datos del reloj, sin esperar a Drive. Trae el traductor del pulso, la lista de traductores conectados y la primera prueba con entradas al azar de un lector de archivos (fuzzing). Ejemplos del pulso: `fuentes/tests/ejemplos/catalogo.json` (EN-008). Guarda con `servidor::lecturas::guardar`, que dice cuántos datos fueron nuevos, corregidos y repetidos. En una subida a mano, la fecha del archivo es la de recibido: un archivo viejo subido hoy gana a uno más nuevo de Drive (EN-003); hay que decidir si se avisa.
- US-081: Carril `drive`. R6. Primer `Recolector` real: prueba que con la misma marca vuelve a traer lo mismo y que puede traer los archivos por partes (EN-006). Sigue ADR-002: historial de cambios de Drive, una baja no borra datos, y un 404 al descargar no es un fallo. La primera carga son unos 3.200 archivos, unos 20 minutos uno por uno: tiene que poder seguir donde quedó. Qué hacer con cada rechazo de Google, en `docs/spikes/SP-001.md`. Declara `gcp_auth` y `reqwest`.
- US-084: Carril `importacion`.
- US-088: Carril `originales`. Un archivo malo no detiene a los demás.
- EN-004: Carril `sueno`. La usan: US-023 a US-031. Un archivo puede traer varias noches y la hora de su nombre puede no coincidir con la de otro: la noche se reconoce por sus tramos, nunca por el nombre. Una noche que falta en el semanal no se borra. Ejemplos (EN-008): `noche-empieza-antes-en-el-semanal`, `noche-ausente-del-semanal`, `diario-de-sueno-con-tres-dias` y `semanal-llega-al-lunes`. Hoy `servidor::lecturas::guardar` rechaza entero un archivo con sueño (EN-003, D-06): esta historia lo admite.
- US-023: Carril `sueno`. Hora de dormir, de despertar y duración. Trae el traductor del sueño. Ejemplos (EN-008): los casos de sueño de `fuentes/tests/ejemplos/catalogo.json`. El semanal puede llegar hasta el lunes siguiente.
- US-024: Carril `sueno`. Imprescindible.
- US-012: Carril `glucosa`.
- US-013: Carril `glucosa`. Se puede filtrar por momento.
- US-014: Carril `glucosa`. R7.
- US-015: Carril `glucosa`. R7.
- US-032: Carril `corazon`.
- US-033: Carril `corazon`. Se calcula a partir del pulso; el reloj no lo entrega.
- US-034: Carril `oxigeno`. Imprescindible. Trae el traductor del oxígeno. Ejemplos: `fuentes/tests/ejemplos/catalogo.json` (EN-008). El valor siempre termina en `.0`.
- US-035: Carril `variabilidad`. Hoy no llega por Health Sync.
- US-036: Carril `variabilidad`. R4.
- US-037: Carril `pasos`. R5. Trae el traductor de los pasos. Ejemplo de día parcial (EN-008): `dia-parcial`.
- US-038: Carril `pasos`. Empieza en 5.000.
- US-040: Carril `pasos`. Suma los minutos de ejercicio registrado y los minutos con 100 pasos o más, sin contar dos veces el mismo minuto (propuesta). Falta confirmar qué es un minuto activo (brief §10). **Los ejemplos de EN-008 no sirven tal cual para probar esta historia:** los pasos de las actividades no cuadran con los del día (la carrera del 2019-11-19 dice 5.147 pasos y ese día suma 1.083), y sus filas de pasos no caen dentro de la actividad. Para probar que un minuto no se cuenta dos veces hay que inventar un ejemplo propio, donde los minutos de la actividad y los de 100 pasos o más se crucen, y agregarlo al catálogo de ejemplos con su prueba.
- US-041: Carril `actividades`. Trae los traductores del resumen (CSV de 8 y de 17 columnas) y del FIT. TCX, GPX y KML no se leen: el FIT ya trae el detalle por segundo. Ejemplos del resumen (EN-008): `actividad-de-8-o-17-columnas`. No hay FIT de ejemplo: lo inventa esta historia (decisión del dueño, 2026-12-31). **Velocidad media y máxima de `0.0` con distancia mayor que cero es un dato que falta, no un cero (R4):** así vienen las tres muestras de 17 columnas; ejemplo, `velocidad-ausente-escrita-como-cero`. Guardar actividades y unir las cifras del CSV y del FIT ya está (EN-003): aquí van los traductores. Los dos deben dar el mismo dispositivo y el mismo inicio, al segundo.
- US-042: Carril `actividades`. Duración, distancia, pulso, pasos y calorías, si vienen. Las calorías son una estimación del reloj. El resumen trae 8 o 17 columnas según su fecha; las calorías, los pasos y el pulso solo vienen en el de 17. La velocidad `0.0` del resumen con distancia es un dato ausente (R4): se muestra como no disponible o se toma del FIT. En los ejemplos de EN-008, los pasos de una actividad no cuadran con los del día.
- US-044: Carril `actividades`.
- US-025: Carril `sueno`. R4, R5.
- US-027: Carril `sueno`.
- US-028: Carril `sueno`. Se calcula contra la meta.
- US-029: Carril `sueno`.
- US-030: Carril `sueno`. Las siestas pueden venir sin fases. Una siesta puede ser un único tramo ligero, incluso de más de dos horas. Ejemplo (EN-008): `siesta-de-un-tramo-ligero`.
- US-054: Carril `habitos`. Fecha y hora; cantidad y nota opcionales.
- US-055: Carril `habitos`. Sin tipos repetidos.
- US-056: Carril `habitos`.
- US-059: Carril `habitos`. R7.
- US-060: Carril `habitos`. R7.
- US-082: Carril `importacion`. Desde junio de 2025; R6. Hay meses que solo tienen archivo mensual.
- US-083: Carril `drive`. Avisa si todavía no hay nada nuevo.
- US-087: Carril `importacion`. R4. Distingue lo que Health Sync todavía puede reenviar de lo que ya no.
- US-135: Carril `metricas`. R4, R5: los huecos se ven como huecos. Se construye sobre el motor; no toca las secciones.
- EN-009: Carril `documentos`. La usan: US-016, US-061, US-107, US-113.
- US-061: Carril `documentos`. Obligatorio: archivo, fecha y lugar (hospital, clínica o laboratorio). Opcional: hora, tipo, médico y nota. Admite varias páginas. Se conserva el original.
- US-107: Carril `documentos`. Recetas, radiografías, ultrasonidos, dictámenes, incapacidades, dentista y vista. Mismo formulario que US-061.
- US-108: Carril `documentos`.
- US-109: Carril `documentos`.
- US-066: Carril `documentos`. R7.
- US-067: Carril `documentos`. R7.
- US-062: Carril `examenes`. R1; todos o solo algunos, en cualquier momento. Valor, unidad y rango del laboratorio.
- US-064: Carril `examenes`. Marca los que están fuera del rango del laboratorio; R10.
- EN-010: Carril `avisos`. La usan: US-118, US-123, US-126. Motor común. Cada tipo de aviso es un archivo de la sección que lo pide.
- US-104: Carril `avisos`. Cada aviso se entrega una sola vez.
- US-080: Carril `avisos`.
- US-085: Carril `importacion`. Se repite según la tabla de EPIC-012, no a diario; no depende del teléfono. Tras un corte, el sueño solo recupera las últimas 3 noches y la última semana completa; por eso importa avisar pronto.
- US-086: Carril `importacion`. Salud entrega el enlace dentro del aviso; abrirlo es de la aplicación.
- US-112: Carril `citas`. Fecha, hora y motivo; lugar, médico y nota opcionales. También por dictado (US-102).
- US-113: Carril `citas`.
- US-115: Carril `citas`. También las pasadas.
- US-116: Carril `citas`. R7; los recordatorios se ajustan solos.
- US-117: Carril `citas`. R7.
- US-118: Carril `citas`. Tabla de EPIC-012; R14.
- US-119: Carril `vacunas`. Nombre y fecha; lugar, dosis, lote y foto opcionales.
- US-120: Carril `vacunas`.
- US-121: Carril `vacunas`. R7.
- US-122: Carril `vacunas`. R7.
- US-123: Carril `vacunas`. La fecha la pone el usuario; Akashic no la sugiere. Puede repetirse cada año, como la de la influenza.
- US-124: Carril `medicamentos`. Nombre, dosis, horario e inicio; fin y receta opcionales.
- US-125: Carril `medicamentos`.
- US-126: Carril `medicamentos`. R14; un solo mensaje por toma, sin insistir.
- US-127: Carril `medicamentos`. Opcional. A mano en la aplicación o diciéndoselo a la IA ("ya me tomé la pastilla de la presión").
- US-128: Carril `medicamentos`. R4: si no digo nada queda "sin marcar", que no es lo mismo que "no tomada".
- US-129: Carril `medicamentos`. R7, R10.
- US-130: Carril `medicamentos`. Queda en el historial.
- US-079: Carril `avisos`. No aplica a citas ni medicamentos, que dependen de su propia hora.
- US-016: Carril `fotos`. Tensiómetro, báscula o glucómetro.
- US-017: Carril `fotos`. R1; queda pendiente hasta completarla.
- US-018: Carril `fotos`.
- US-019: Carril `borradores`. R3.
- US-020: Carril `borradores`. No vencen.
- US-021: Carril `borradores`. R3; se puede corregir al confirmar.
- US-022: Carril `borradores`.
- US-047: Carril `gimnasio`.
- US-048: Carril `gimnasio`.
- US-049: Carril `gimnasio`.
- US-050: Carril `gimnasio`.
- US-051: Carril `gimnasio`.
- US-052: Carril `gimnasio`. R7.
- US-053: Carril `gimnasio`. R7.
- US-078: Carril `avisos`. Se responde con una foto o por escrito.
- US-133: Carril `avisos`. Se responde con una foto o por escrito.
- US-091: Carril `historial`. Usuario, asistente o importación.
- US-092: Carril `historial`.
- US-096: Carril `acceso`. Incluye al asistente. T3.
- US-097: Carril `acceso`. T3.
- US-098: Carril `consultas`. Los mismos filtros en todos los datos. Las series para gráficos están en EPIC-019. Filtros comunes: `desde`, `hasta` y `agrupar`.
- US-099: Carril `consultas`. R2.
- US-100: Carril `consultas`. R4, R5.
- US-101: Carril `catalogo`. Se mantiene al día con las funciones reales.
- US-102: Carril `dictado`. Repite lo entendido y espera confirmación; R3.
- US-103: Carril `dictado`. Nunca se aplica sin aprobación; R7.
- US-063: Carril `examenes`. R3.
- US-106: Carril `documentos`. R3; si falta un dato, lo pregunta.
- US-114: Carril `citas`. R3; si falta un dato, lo pregunta.
- US-110: Carril `examenes`. R2, R10; cita los valores en que se basa. No sugiere cambiar medicamentos. Salud entrega el examen y sus valores; la interpretación la hace la IA de la aplicación.
- US-111: Carril `examenes`. Siempre se guarda, con fecha y advertencia, separada de los resultados. Si el examen se corrige, queda marcada como desactualizada.
- SP-002: Carril `migracion`. Añadido en la incepción: es el inventario que pide el brief §10. No depende de nada: puede hacerse antes, en cualquier hueco.
- US-090: Carril `migracion`. Se compara el total antes y después. T3: toca datos existentes. Los "Requiere" se ajustan con el resultado de SP-002.
- US-005: Carril `presion`.
- US-026: Carril `sueno`. R2. Falta la fórmula, que aprueba el dueño (brief §10).
- US-031: Carril `sueno`. R8.
- US-039: Carril `pasos`. Un día es activo si cumple una condición: 5.000 pasos, 20 minutos de ejercicio registrado o una sesión de gimnasio. No usa calorías: el reloj no las entrega por día. También muestra la racha. La condición de gimnasio necesita US-047.
- US-043: Carril `actividades`. Solo si la actividad trae GPS. La ubicación es un dato sensible. La ubicación nunca va a los registros del sistema.
- US-045: Carril `actividades`. R8.
- US-046: Carril `actividades`.
- US-075: Carril `actividades`. R8. No manda mensaje.
- US-065: Carril `examenes`. Solo compara unidades equivalentes.
- US-093: Carril `exportar`.
- US-136: Carril `metricas`. Según el dato: mañana o noche, noche o siesta, tipo de actividad, ejercicio, momento de la glucosa.
- US-137: Carril `metricas`. Avisa si uno de los dos tiene muchos menos datos.
- US-138: Carril `metricas`. R9.
- US-139: Carril `metricas`. R8; necesita suficientes días.
- US-144: Carril `hechos`. R7; se puede hacer a mano o por dictado.
- US-140: Carril `hechos`. Inicio o fin de un tratamiento, cambio de reloj y lo anotado en US-144.
- US-141: Carril `tratamientos`. R9, R10.
- US-142: Carril `detalle`. Valor, hora, origen y foto si la hay.
- US-057: Carril `asociaciones`. R9; sin días suficientes, lo dice y no concluye. Falta decidir cuántos días hacen falta (brief §10).
- US-058: Carril `asociaciones`. R9.
- US-068: Carril `recuperacion`. Si falta un dato, lo dice y no lo inventa; R10. Falta la fórmula, que aprueba el dueño (brief §10).
- US-069: Carril `asociaciones`. R9; solo datos de Salud.
- US-070: Carril `tendencias`. R8.
- US-071: Carril `tendencias`. R8.
- US-072: Carril `hoy`. Incluye qué tan recientes son los datos.
- US-073: Carril `sueno`. Un solo hallazgo principal; R8. No manda mensaje.
- US-074: Carril `resumenes`. Corto. Indica si faltaron noches; R10.
- US-131: Carril `resumenes`. Cada 15 días o cada mes, según cuántas mediciones haya. Con muy pocas, espera al siguiente.
- US-132: Carril `resumenes`. Semanal, quincenal, mensual o nunca.
- US-076: Carril `preocupantes`. R8, R10. Faltan los límites y rangos de referencia, con fuente médica citada (brief §10).
- US-077: Carril `preocupantes`.
- US-089: Carril `fuentes`. R6. Candidata: Gadgetbridge, que exporta SQLite; falta comprobar si trae el oxígeno de este reloj. Se prueba si Health Sync se detiene más de dos veces en un mes. Intervals.icu está descartada. Dos relojes se distinguen por el nombre del dispositivo, nunca por la vía (EN-003): cada traductor pone el suyo.
- EN-015: Carril `despliegue`. Añadido por decisión del dueño (2026-12-25): Docker se hace al puro final. Hasta entonces Salud corre como programa y solo la base usa un contenedor. La imagen lleva `ca-certificates`: la base de Ubuntu no los trae y sin ellos no hay conexión con Google (SP-001). Incluye la guía de instalación y medir en la laptop la memoria y los 300 ms por gráfica. Su workflow construye la imagen solo al cambiar el empaquetado o al publicar un release, nunca en el PR de una historia. Si el dueño quiere instalarlo antes, se adelanta sin tocar nada más.
