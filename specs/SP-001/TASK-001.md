# TASK-001 — Un prototipo que lista, detecta novedades y descarga de Google Drive

- **Historia:** SP-001
- **Track:** T2
- **Estado:** Ready
- **Agente:** programmer
- **Nivel de modelo:** estándar
- **Datos que ve el rol:** solo código
- **Depende de:** none
- **Proof:** none
- **Riesgo:** Medio
- **Ciclos FAIL acumulados:** 0 / 3

## Objetivo y resultado esperado
Un programa de línea de comandos, `sonda`, con el que el orquestador responde P-01 a P-07 contra el Drive real. Es desechable: se borra al cerrar el Spike.

## Alcance
El paquete `spikes/SP-001/`, con sus pruebas contra un servidor falso.

## Fuera de alcance
- El workspace del producto: `Cargo.toml` y `Cargo.lock` de la raíz, `dominio/`, `fuentes/`, `servidor/` y `migrations/`.
- La interfaz `Recolector`, la base de datos y leer lo que dicen los archivos.
- Reintentos, tareas periódicas, webhooks y configuración para producción.
- Conectarse al Drive real o buscar la clave: lo hace el orquestador. Las pruebas usan datos inventados.

## Criterios que pone en verde
Ninguno (`none`): es un Spike. Se comprueba con `TASK-001.checks`.

## Superficie de cambio
`specs/SP-001/TASK-001.scope`.

## Restricciones y permisos
Dependencias autorizadas, con versión exacta (`=`) en `spikes/SP-001/Cargo.toml`:
- `gcp_auth =0.13.1` y `reqwest =0.13.5` (con las funciones por defecto más `json`).
- Ya usadas por el producto, en la versión del `Cargo.lock` de la raíz: `tokio`, `serde`, `serde_json`, `sha2`, `thiserror`; para pruebas, `axum` y `proptest`.

Ninguna otra dependencia directa.

## Nota de diseño

### Lo que un paquete fuera del workspace no hereda
- `Cargo.toml` lleva una tabla `[workspace]` vacía; si no, Cargo lo rechaza por estar dentro del repositorio. `edition = "2024"`, `rust-version = "1.100"`, `publish = false`.
- Tiene su propio `Cargo.lock`, que se guarda en git, y su `.gitignore` con `/target/`.
- Declara sus reglas: `[lints.clippy] unwrap_used = "deny"`. `rust-toolchain.toml`, `rustfmt.toml` y `clippy.toml` de la raíz sí se aplican.

### Piezas
| Pieza | Responsabilidad |
|---|---|
| `src/drive.rs` | Hablar con la API de Drive v3: `Drive { http, base, token }` |
| `src/foto.rs` | Funciones puras sobre lo listado: patrón de un nombre, aplicar cambios a una foto, comparar dos fotos y elegir muestras |
| `src/main.rs` | Leer los argumentos y la clave, llamar a lo anterior e imprimir el resumen |
| `src/lib.rs` | Declara `drive` y `foto` para las pruebas |
| `tests/drive.rs` | El cliente contra un servidor falso de `axum` en un puerto libre |

`Drive::nuevo(base: String, token: String)` recibe la dirección y el token ya obtenido. Solo `main` usa `gcp_auth` (`CustomServiceAccount::from_file`) y conoce la dirección real, `https://www.googleapis.com/drive/v3`. Permiso pedido: `https://www.googleapis.com/auth/drive.readonly`. Ni `Drive` ni la clave derivan `Debug`.

### Órdenes
La ruta de la clave llega en `SALUD_DRIVE_CLAVE`.

| Orden | Qué hace | Qué imprime |
|---|---|---|
| `sonda foto <archivo>` | Pide la marca **antes** de listar. Lista las carpetas compartidas y sus archivos. Guarda la foto en JSON; si el destino existe, no lo pisa | Por carpeta: nombre, si la cuenta puede editarla ("no se sabe" si Drive no lo dice), total de archivos y total por patrón. Aparte, cuántos elementos ve fuera de esas carpetas |
| `sonda novedades <archivo>` | Pide dos veces los cambios desde la marca de la foto. Aplica los primeros a la foto y compara el resultado con un listado nuevo | Páginas y cambios; nuevos, quitados, modificados con el mismo identificador y **reemplazados** (mismo nombre y carpeta, otro identificador), por carpeta; si las dos peticiones coinciden; si la foto con cambios es igual al listado, y cuántos archivos difieren. De las carpetas se comparan solo el identificador y el nombre: su fecha cambia al cambiar su contenido |
| `sonda muestras <archivo> <carpeta> [<lista>]` | Elige muestras de la foto y las descarga en `<carpeta>/<carpeta de Drive>/<nombre>`. `<lista>` es un texto con un nombre exacto por línea, para añadir casos raros | Por carpeta: descargadas, bytes y cuántas coinciden en tamaño y huella. Cuántos nombres de la lista no aparecieron |
| `sonda rechazos` | Provoca cada rechazo, siempre leyendo: token inventado, identificador inexistente, marca inválida y página inválida | Código HTTP y `reason` de cada uno |

Termina con código 0 si todo salió bien; con 1 si hubo un error o algo no coincidió (huella, tamaño, peticiones o foto); con 2 si los argumentos o la variable faltan.

### Contrato con la API de Drive
| Llamada | Detalles |
|---|---|
| `GET /files` | `q` con `'<id>' in parents and trashed = false`, o `mimeType = 'application/vnd.google-apps.folder' and trashed = false` para las carpetas; `pageSize=1000`; sigue `nextPageToken` hasta que falte. `incompleteSearch: true` es un error: la lista no está completa |
| `GET /changes/startPageToken` | `startPageToken` |
| `GET /changes` | `pageToken`, `pageSize=1000`, `includeRemoved=true`, `restrictToMyDrive=false`. Sigue `nextPageToken`; la última página trae `newStartPageToken`. Una página puede venir con pocos cambios, o ninguno, y tener siguiente. Un cambio con `removed: true` no trae `file` |
| `GET /files/{id}?alt=media` | El contenido, por partes (`Response::chunk`), sin tenerlo entero en memoria |

- De cada archivo: `id`, `name`, `parents`, `size`, `sha256Checksum`, `createdTime`, `modifiedTime` y `trashed`. `size` llega como texto. Las fechas se guardan como texto; no se calculan.
- Siempre se manda `fields` con lo que se usa.
- Tiempo máximo por petición: 30 s para conectar y responder; 120 s por descarga.
- Se siguen páginas hasta un máximo de 1.000 por consulta. Pasarlo, o recibir el mismo `nextPageToken` que se envió, es un error y no un ciclo sin fin.

### Errores
`ErrorDrive` con `thiserror`: `Rechazo { codigo, razon }`, `Red`, `Respuesta` (cuerpo inesperado), `Incompleta`, `Archivo` (disco), `Clave` (falta o no se entiende) y `Credencial` (no se obtuvo el acceso con esa clave; no distingue el motivo).
- `razon` es `error.errors[0].reason` o, si falta, `error.status`. Se muestra si tiene de 1 a 64 letras ASCII o `_`; si no, o si el cuerpo no es JSON, "sin motivo". No hay una lista de motivos conocidos: escondería los que el Spike busca.
- **Ningún error, ni su `Debug`, muestra la URL, el token, el identificador, el nombre del archivo ni el cuerpo.** `reqwest::Error` incluye la URL: se convierte con `without_url()` o se descarta.

### Funciones puras (`foto.rs`)
- **`patron(nombre)`**: cada dígito pasa a `9` y los nombres de meses en inglés a `<mes>`. Todo lo demás queda igual. Solo los patrones se imprimen; nunca un nombre.
- **`aplicar(foto, cambios)`**: en orden. `removed`, `trashed` o fuera de las carpetas conocidas → se quita por identificador. Lo demás → se agrega o se sustituye. Un cambio de una carpeta no es un archivo: se ignora.
- **`comparar(antes, despues)`**: nuevos, quitados, modificados (mismo identificador, otra huella, nombre o fecha) y reemplazados. Un reemplazo no cuenta también como nuevo y quitado. Con nombres repetidos se emparejan de uno en uno.
- **`elegir(archivos, lista)`**: de cada patrón, el más antiguo y el más nuevo por `modifiedTime`, y el más pequeño y el más grande por `size`; más los de la lista. Sin repetir. En un empate, el de menor `id`.

### Descarga
- El nombre de Drive no es de fiar: si contiene `/`, `\`, un carácter de control, o es `.`, `..` o vacío, se rechaza esa muestra. Vale igual para el nombre de la carpeta.
- Los dos puntos se guardan como `-`, también en la carpeta: hay discos que no los admiten (NTFS). Las lecturas de la lista y el patrón usan el nombre original.
- Se escribe en `<nombre>.parcial` y se publica solo si coinciden el tamaño y la huella, sin pisar un destino que ya exista. Si no, se borra el parcial y se cuenta como diferente. Un parcial de una ejecución interrumpida se borra antes de empezar.
- Limitación aceptada: con dos archivos del mismo nombre en una carpeta se guarda uno y el otro cuenta como diferente. En el Drive real no hay ninguno (2026-12-30).
- Si el destino ya existe con la misma huella, se cuenta como descargado y no se vuelve a pedir. Si es distinto, no se pisa y se cuenta como diferente.
- Los archivos y la foto se crean con permiso `600`; las carpetas, con `700`.
- Si una muestra falla, las demás siguen.

### Patrón (nivel 2)
Ninguno: un cliente, tres archivos. No hay otra fuente ni otra forma de autenticarse.

### Lo que no se hace
- No hay interfaz para el cliente de Drive: el servidor falso se conecta con la dirección.
- No hay biblioteca para los argumentos: `std::env::args` y un `match`.
- No hay reintentos ni descargas a la vez.
- No se renueva el token: dura una hora y cada orden termina antes.

### Pruebas que la tarea obliga a cambiar
Ninguna: el producto no usa este paquete.

### Pruebas técnicas
| Pieza | Casos |
|---|---|
| `patron` | `proptest`: nunca falla, no deja dígitos distintos de `9` y aplicarla dos veces da lo mismo. Ejemplos: diario, semanal, mensual, sueño con hora y actividad |
| `aplicar` y `comparar` | `proptest`: para dos fotos cualesquiera A y B, aplicar a A los cambios que llevan a B da B; aplicarlos dos veces, también. Reemplazo, nombre repetido, papelera y carpeta desconocida |
| `comparar` | Un caso por cada total: nuevo, quitado, modificado solo en la huella y reemplazado |
| `elegir` | Un solo archivo sale una vez; empates; un nombre de la lista que no existe; el más grande sale aunque no sea el más nuevo ni el más antiguo |
| Listar | Dos páginas; `incompleteSearch`; el mismo `nextPageToken` repetido; `size` ausente |
| Cambios | Una página vacía con siguiente; `removed` sin `file`; la marca nueva solo en la última |
| Descargar | Correcta; nombre con dos puntos; un parcial que ya estaba; huella distinta; tamaño distinto con la huella correcta; corte a la mitad; nombre con `..`; destino que ya existe, igual y distinto |
| Rechazos | 401, 403, 404, 400, 429 y 500 con su motivo; cuerpo que no es JSON; 200 con cuerpo inesperado |
| Errores | Ni `Display` ni `Debug` contienen el token, el identificador, el nombre o la dirección, también con el servidor apagado |

Los datos de prueba son inventados y se nota: nombres con el año 2001 y contenido como `cuerpo de prueba`.

### ¿Cambia el catálogo?
No. Lo que se decida va en el ADR.

## Comandos exactos de validación
`specs/SP-001/TASK-001.checks`.

## Presupuesto
- **Presupuesto de producción:** 290 (drive 115, foto 90, main 85)
- **Presupuesto de pruebas:** 300

## Plan de commits
1. `feat(SP-001): funciones puras sobre la foto de Drive` — el paquete, `foto.rs` y sus pruebas
2. `feat(SP-001): cliente de Drive de solo lectura` — `drive.rs` y `tests/drive.rs`
3. `feat(SP-001): órdenes de la sonda` — `main.rs`

Cada commit compila y pasa sus pruebas.

## Condición de terminado
Los comandos de `TASK-001.checks` en verde y el informe con su salida.
