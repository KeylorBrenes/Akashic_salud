//! El binario como proceso: códigos de salida y cierre.

#![cfg(test)]

use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::ffi::OsStrExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::Duration;

// Nadie escucha en el puerto 1: estas pruebas no necesitan base.
const SIN_BASE: &str = "postgres://salud:salud@127.0.0.1:1/salud";
// Solo decide cuándo dar por colgado al proceso: ninguna prueba que pasa lo espera.
const COLGADO: Duration = Duration::from_secs(60);

fn lanzar(bind: &str, database_url: &OsStr) -> Child {
    Command::new(env!("CARGO_BIN_EXE_servidor"))
        .env("SALUD_BIND", bind)
        .env("DATABASE_URL", database_url)
        .env_remove("RUST_LOG")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

fn terminar(mut proceso: Child) -> (ExitStatus, String) {
    let identificador = proceso.id().to_string();
    let mut errores = proceso.stderr.take().unwrap();
    let (avisar, aviso) = mpsc::channel();
    std::thread::spawn(move || avisar.send(proceso.wait().unwrap()));
    let estado = aviso.recv_timeout(COLGADO).unwrap_or_else(|_| {
        let _ = Command::new("kill")
            .args(["-KILL", &identificador])
            .status();
        panic!("el servicio sigue corriendo")
    });
    let mut texto = String::new();
    errores.read_to_string(&mut texto).unwrap();
    (estado, texto)
}

#[test]
fn con_el_puerto_ocupado_termina_con_codigo_1() {
    let ocupante = TcpListener::bind("127.0.0.1:0").unwrap();
    let bind = ocupante.local_addr().unwrap().to_string();

    let (estado, errores) = terminar(lanzar(&bind, SIN_BASE.as_ref()));

    assert_eq!(estado.code(), Some(1));
    assert!(errores.contains("No se puede servir"), "{errores}");
}

#[test]
fn una_variable_que_no_es_utf8_no_es_valida() {
    let url = OsStr::from_bytes(b"postgres://salud:\xff@127.0.0.1:1/salud");

    let (estado, errores) = terminar(lanzar("127.0.0.1:0", url));

    assert_eq!(estado.code(), Some(2));
    assert!(errores.contains("DATABASE_URL no es válida"), "{errores}");
}

#[test]
fn con_una_senal_se_cierra_con_codigo_0() {
    for senal in ["-TERM", "-INT"] {
        let mut proceso = lanzar("127.0.0.1:0", SIN_BASE.as_ref());
        let mut registros = BufReader::new(proceso.stdout.take().unwrap()).lines();
        let direccion = registros
            .find_map(|linea| {
                let evento: serde_json::Value = serde_json::from_str(&linea.unwrap()).unwrap();
                evento["fields"]["direccion"].as_str().map(str::to_owned)
            })
            .unwrap();

        // Una conexión ya contestada y sin más que pedir.
        let mut conexion = TcpStream::connect(&direccion).unwrap();
        conexion
            .write_all(b"GET /api/health HTTP/1.1\r\nHost: salud\r\n\r\n")
            .unwrap();
        let mut respuesta = [0; 15];
        conexion.read_exact(&mut respuesta).unwrap();
        assert_eq!(&respuesta, b"HTTP/1.1 200 OK");

        let enviada = Command::new("kill")
            .args([senal, &proceso.id().to_string()])
            .status();
        assert!(enviada.unwrap().success());
        let (estado, errores) = terminar(proceso);
        assert_eq!(estado.code(), Some(0), "{senal}: {estado} {errores}");
    }
}
