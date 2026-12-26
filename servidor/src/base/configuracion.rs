//! La configuración del servicio, leída de variables de entorno y validada antes de arrancar.

use std::net::SocketAddr;

use sqlx::ConnectOptions;
use sqlx::postgres::PgConnectOptions;
use url::Url;

const BIND_POR_DEFECTO: SocketAddr =
    SocketAddr::new(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 5090);

// Si el cliente de PostgreSQL usa la opción de la URL; las demás las ignora.
fn conocida(nombre: &str) -> bool {
    matches!(
        nombre,
        "sslmode"
            | "ssl-mode"
            | "sslrootcert"
            | "ssl-root-cert"
            | "ssl-ca"
            | "sslcert"
            | "ssl-cert"
            | "sslkey"
            | "ssl-key"
            | "statement-cache-capacity"
            | "host"
            | "hostaddr"
            | "port"
            | "dbname"
            | "user"
            | "password"
            | "application_name"
            | "options"
    ) || nombre
        .strip_prefix("options[")
        .is_some_and(|resto| resto.ends_with(']'))
}

/// Con qué arranca el servicio. Sin `Debug`: el de las opciones de la base escribe la clave.
pub struct Configuracion {
    pub bind: SocketAddr,
    pub base: PgConnectOptions,
}

/// Qué variable hay que corregir. No guarda su valor ni la causa, que pueden llevar la clave.
#[derive(Debug, thiserror::Error)]
pub enum ErrorConfiguracion {
    #[error("Falta la variable de entorno {0}.")]
    Falta(&'static str),
    #[error("La variable de entorno {0} no es válida: se espera {1}.")]
    Invalida(&'static str, &'static str),
}

impl Configuracion {
    /// Lee cada variable con `buscar`.
    pub fn desde(buscar: impl Fn(&str) -> Option<String>) -> Result<Self, ErrorConfiguracion> {
        let invalida = ErrorConfiguracion::Invalida;
        let bind = match buscar("SALUD_BIND") {
            None => BIND_POR_DEFECTO,
            Some(valor) => valor
                .parse()
                .map_err(|_| invalida("SALUD_BIND", "una dirección IP y un puerto"))?,
        };
        let url = buscar("DATABASE_URL").ok_or(ErrorConfiguracion::Falta("DATABASE_URL"))?;
        // El cliente de PostgreSQL no rechaza otros esquemas: se comprueban aquí.
        let es_postgres = url.starts_with("postgres://") || url.starts_with("postgresql://");
        // Se rechaza antes de dársela al cliente: así no escribe en el registro el valor de una
        // opción que no conoce.
        let base = es_postgres
            .then(|| Url::parse(&url).ok())
            .flatten()
            .filter(|url| url.query_pairs().all(|(nombre, _)| conocida(&nombre)))
            .and_then(|url| PgConnectOptions::from_url(&url).ok())
            .ok_or(invalida(
                "DATABASE_URL",
                "una URL de esquema postgres o postgresql, sin opciones desconocidas",
            ))?;
        Ok(Self { bind, base })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    use proptest::prelude::*;

    use super::*;

    const URL: &str = "postgres://usuario:clave@127.0.0.1:5432/salud";

    fn leer(variables: &[(&str, &str)]) -> Result<Configuracion, ErrorConfiguracion> {
        let mapa: HashMap<&str, &str> = variables.iter().copied().collect();
        Configuracion::desde(|nombre| mapa.get(nombre).map(|valor| valor.to_string()))
    }

    fn error(variables: &[(&str, &str)]) -> String {
        let Err(error) = leer(variables) else {
            panic!("debe fallar: {variables:?}")
        };
        error.to_string()
    }

    #[test]
    fn sin_salud_bind_escucha_solo_en_la_maquina() {
        let configuracion = leer(&[("DATABASE_URL", URL)]).unwrap();
        assert_eq!(configuracion.bind.to_string(), "127.0.0.1:5090");
        assert_eq!(configuracion.base.get_database(), Some("salud"));
    }

    #[test]
    fn acepta_los_dos_esquemas_de_postgres() {
        let otra = URL.replace("postgres://", "postgresql://");
        assert!(leer(&[("DATABASE_URL", &otra)]).is_ok());
    }

    #[test]
    fn sin_database_url_dice_que_falta() {
        assert!(error(&[]).contains("DATABASE_URL"));
    }

    #[test]
    fn database_url_vacia_de_otro_esquema_o_mal_formada_no_es_valida() {
        for valor in [
            "",
            "mysql://u:c@host/base",
            "u c host base",
            "postgres://u:c@host:puerto/base",
        ] {
            let mensaje = error(&[("DATABASE_URL", valor)]);
            assert!(mensaje.contains("DATABASE_URL"), "{valor:?}: {mensaje}");
        }
    }

    #[test]
    fn salud_bind_vacia_sin_puerto_o_con_nombre_no_es_valida() {
        for valor in ["", "127.0.0.1", "localhost:5090", "127.0.0.1:70000"] {
            let mensaje = error(&[("DATABASE_URL", URL), ("SALUD_BIND", valor)]);
            assert!(mensaje.contains("SALUD_BIND"), "{valor:?}: {mensaje}");
        }
    }

    // Lo que el cliente escribe en el registro mientras descompone una URL.
    #[derive(Clone, Default)]
    struct Registro(Arc<Mutex<Vec<u8>>>);

    impl Write for Registro {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    // El cliente por sí solo: si acepta la URL, y si avisa de que ignoró una opción.
    fn segun_el_cliente(url: &str) -> (bool, bool) {
        let registro = Registro::default();
        let escritor = registro.clone();
        let registros = tracing_subscriber::fmt()
            .with_writer(move || escritor.clone())
            .finish();
        let valida = tracing::subscriber::with_default(registros, || {
            url.parse::<PgConnectOptions>().is_ok()
        });
        let escrito = String::from_utf8(registro.0.lock().unwrap().clone()).unwrap();
        (
            valida,
            escrito.contains("ignoring unrecognized connect parameter"),
        )
    }

    fn con_opciones(opciones: &str) -> String {
        format!("{URL}?{opciones}")
    }

    const CONOCIDAS: [&str; 19] = [
        "sslmode",
        "ssl-mode",
        "sslrootcert",
        "ssl-root-cert",
        "ssl-ca",
        "sslcert",
        "ssl-cert",
        "sslkey",
        "ssl-key",
        "statement-cache-capacity",
        "host",
        "hostaddr",
        "port",
        "dbname",
        "user",
        "password",
        "application_name",
        "options",
        "options[search_path]",
    ];

    // Un nombre conocido, uno vecino o cualquier texto, con algunos caracteres codificados o no.
    fn nombre_de_opcion() -> impl Strategy<Value = String> {
        let conocido = proptest::sample::select(CONOCIDAS.to_vec()).prop_map(String::from);
        let vecino = (conocido.clone(), 0..4u8).prop_map(|(nombre, cambio)| match cambio {
            0 => nombre.to_uppercase(),
            1 => format!("{nombre}x"),
            2 => format!("x{nombre}"),
            _ => nombre[..nombre.len() - 1].to_string(),
        });
        let nombre = prop_oneof![3 => conocido, 2 => vecino, 1 => "\\PC{0,12}"];
        (nombre, any::<u64>()).prop_map(|(nombre, codificados)| {
            nombre
                .chars()
                .enumerate()
                .map(|(i, c)| {
                    if c.is_ascii() && codificados & (1 << (i % 64)) != 0 {
                        format!("%{:02X}", u32::from(c))
                    } else {
                        c.to_string()
                    }
                })
                .collect()
        })
    }

    fn opcion() -> impl Strategy<Value = String> {
        let valor = proptest::sample::select(vec![
            None,
            Some(""),
            Some("disable"),
            Some("1"),
            Some("127.0.0.1"),
            Some("a?b=c"),
        ]);
        (nombre_de_opcion(), valor).prop_map(|(nombre, valor)| match valor {
            None => nombre,
            Some(valor) => format!("{nombre}={valor}"),
        })
    }

    // Los que empiezan por `options[` y no cierran: el cliente los descarta sin avisar.
    fn sin_aviso(url: &str) -> bool {
        url::Url::parse(url).is_ok_and(|url| {
            url.query_pairs()
                .any(|(nombre, _)| nombre.starts_with("options[") && !nombre.ends_with(']'))
        })
    }

    #[test]
    fn una_opcion_desconocida_no_es_valida_en_cualquier_posicion() {
        for opciones in [
            "sslmod=disable",
            "sslmod=disable&port=1",
            "port=1&sslmod=disable",
            "port=1&sslmod=disable&user=u",
            "sslmod",
            "SSLMODE=disable",
        ] {
            let mensaje = error(&[("DATABASE_URL", &con_opciones(opciones))]);
            assert_eq!(
                mensaje,
                "La variable de entorno DATABASE_URL no es válida: se espera una URL de \
                 esquema postgres o postgresql, sin opciones desconocidas.",
                "{opciones}"
            );
        }
    }

    #[test]
    fn un_options_que_el_cliente_descarta_sin_avisar_no_es_valido() {
        for opciones in [
            "options[x=1",
            "options[a]b=1",
            "options%5Bx=1",
            "options[=1",
        ] {
            let url = con_opciones(opciones);
            assert_eq!(segun_el_cliente(&url), (true, false), "{opciones}");
            assert!(leer(&[("DATABASE_URL", &url)]).is_err(), "{opciones}");
        }
    }

    #[test]
    fn acepta_las_conocidas_ya_decodificadas() {
        for opciones in [
            "application_name=a%26sslmod%3Dx",
            "options%5Bsearch_path%5D=public",
            "sslmode=disable&options=-c%20a%3Db",
        ] {
            let url = con_opciones(opciones);
            assert!(leer(&[("DATABASE_URL", &url)]).is_ok(), "{opciones}");
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(1024))]

        #[test]
        fn se_acepta_exactamente_cuando_el_cliente_no_ignora_ninguna_opcion(
            opciones in proptest::collection::vec(opcion(), 1..4),
        ) {
            let url = con_opciones(&opciones.join("&"));
            prop_assume!(!sin_aviso(&url));
            let (valida, avisa) = segun_el_cliente(&url);
            prop_assert_eq!(leer(&[("DATABASE_URL", &url)]).is_ok(), valida && !avisa, "{}", url);
        }
    }

    proptest! {
        #[test]
        fn la_direccion_se_acepta_exactamente_cuando_es_un_socket_addr(
            valor in prop_oneof![any::<String>(), any::<SocketAddr>().prop_map(|a| a.to_string()),
                "[0-9a-f.:\\[\\]]{0,24}"],
        ) {
            let leida = leer(&[("DATABASE_URL", URL), ("SALUD_BIND", &valor)]);
            prop_assert_eq!(leida.ok().map(|c| c.bind), valor.parse::<SocketAddr>().ok());
        }

        #[test]
        fn ningun_mensaje_contiene_el_valor(
            nombre in prop_oneof![Just("SALUD_BIND"), Just("DATABASE_URL")],
            valor in prop_oneof!["\\PC{8,40}", "postgres://[a-z]{4}:[a-z:/@#?]{8,20}",
                "postgres://[a-z]{4}:[a-z]{8}@h/b\\?[a-z\\[\\]%=&_?]{8,20}"],
        ) {
            let otra = if nombre == "SALUD_BIND" { vec![("DATABASE_URL", URL)] } else { vec![] };
            let variables = [otra, vec![(nombre, valor.as_str())]].concat();
            if let Err(error) = leer(&variables) {
                let mensaje = error.to_string();
                prop_assert!(!mensaje.contains(&valor), "{}", mensaje);
            }
        }
    }
}
