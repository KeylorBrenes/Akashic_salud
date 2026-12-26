//! La configuración del servicio, leída de variables de entorno y validada antes de arrancar.

use std::net::SocketAddr;

use sqlx::postgres::PgConnectOptions;

const BIND_POR_DEFECTO: SocketAddr =
    SocketAddr::new(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 5090);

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
        let base = es_postgres
            .then(|| url.parse().ok())
            .flatten()
            .ok_or(invalida(
                "DATABASE_URL",
                "una URL postgres:// o postgresql://",
            ))?;
        Ok(Self { bind, base })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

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
            valor in prop_oneof!["\\PC{8,40}", "postgres://[a-z]{4}:[a-z:/@#?]{8,20}"],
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
