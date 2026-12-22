//! Mensajes entre el servidor, la web y el celular (ADR 0007).

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Cómo está el servidor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Salud {
    pub estado: EstadoSalud,
    pub version: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EstadoSalud {
    EnLinea,
    SinBase,
}
