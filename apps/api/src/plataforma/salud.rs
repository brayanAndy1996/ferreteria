//! `GET /v1/salud`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use contratos::{EstadoSalud, Salud};

use super::base::ESPERA;
use crate::Estado;

/// Dice si el servidor y su base responden.
#[utoipa::path(
    get,
    path = "/v1/salud",
    responses(
        (status = 200, description = "El servidor y la base responden", body = Salud),
        (status = 503, description = "La base no responde", body = Salud),
    ),
    extensions(("x-permiso" = json!("publico")))
)]
pub(crate) async fn salud(State(estado): State<Estado>) -> (StatusCode, Json<Salud>) {
    // El límite cubre también la espera por una conexión libre.
    let consulta = sqlx::query("SELECT 1").execute(&estado.base);
    let (codigo, situacion) = match tokio::time::timeout(ESPERA, consulta).await {
        Ok(Ok(_)) => (StatusCode::OK, EstadoSalud::EnLinea),
        Ok(Err(error)) => {
            tracing::warn!(%error, "la base no responde");
            (StatusCode::SERVICE_UNAVAILABLE, EstadoSalud::SinBase)
        }
        Err(_) => {
            tracing::warn!("la base no respondió a tiempo");
            (StatusCode::SERVICE_UNAVAILABLE, EstadoSalud::SinBase)
        }
    };
    let respuesta = Salud {
        estado: situacion,
        version: env!("CARGO_PKG_VERSION").to_string(),
    };
    (codigo, Json(respuesta))
}
