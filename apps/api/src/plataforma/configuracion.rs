//! Configuración leída del entorno.

use std::env;
use std::fmt;
use std::net::SocketAddr;

const ESCUCHAR_POR_DEFECTO: &str = "0.0.0.0:3000";

/// Un valor que no debe aparecer en registros ni mensajes.
#[derive(Clone)]
pub struct Secreto(String);

impl Secreto {
    pub fn nuevo(valor: impl Into<String>) -> Self {
        Self(valor.into())
    }

    /// Único camino al valor: así se ve en el código dónde se usa.
    pub fn exponer(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secreto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secreto(***)")
    }
}

#[derive(Debug, Clone)]
pub struct Configuracion {
    pub base_url: Secreto,
    pub escuchar: SocketAddr,
}

#[derive(Debug)]
pub enum ErrorConfiguracion {
    FaltaBaseUrl,
    EscucharNoValido,
}

impl fmt::Display for ErrorConfiguracion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::FaltaBaseUrl => {
                "Falta la variable BASE_URL_BD. Defínela con la dirección de PostgreSQL."
            }
            Self::EscucharNoValido => {
                "La variable ESCUCHAR no es válida. Usa la forma 0.0.0.0:3000."
            }
        })
    }
}

impl std::error::Error for ErrorConfiguracion {}

/// Dirección de la base. Sola, porque migrar no necesita nada más.
pub fn base_url() -> Result<Secreto, ErrorConfiguracion> {
    match env::var("BASE_URL_BD") {
        Ok(valor) if !valor.is_empty() => Ok(Secreto::nuevo(valor)),
        _ => Err(ErrorConfiguracion::FaltaBaseUrl),
    }
}

impl Configuracion {
    pub fn del_entorno() -> Result<Self, ErrorConfiguracion> {
        let escuchar = env::var("ESCUCHAR")
            .unwrap_or_else(|_| ESCUCHAR_POR_DEFECTO.to_string())
            .parse()
            .map_err(|_| ErrorConfiguracion::EscucharNoValido)?;
        Ok(Self {
            base_url: base_url()?,
            escuchar,
        })
    }
}
