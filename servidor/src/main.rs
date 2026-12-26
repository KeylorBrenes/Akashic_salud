//! Entrada y salida del servicio: variables de entorno y código de salida.

use std::process::ExitCode;

use servidor::base::configuracion::Configuracion;

// Una variable que no es UTF-8 queda vacía: así es inválida, y no "ausente".
fn variable(nombre: &str) -> Option<String> {
    std::env::var_os(nombre).map(|valor| valor.into_string().unwrap_or_default())
}

fn main() -> ExitCode {
    // Se lee antes de iniciar los registros: el cliente de PostgreSQL avisa de los parámetros
    // de la URL que no conoce escribiendo su valor, que puede ser la clave.
    if let Err(error) = Configuracion::desde(variable) {
        eprintln!("{error}");
        return ExitCode::from(2);
    }
    ExitCode::SUCCESS
}
