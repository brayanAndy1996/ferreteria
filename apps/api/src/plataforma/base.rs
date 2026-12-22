//! Conexión con PostgreSQL y migraciones.

use std::time::Duration;

use sqlx::migrate::{MigrateError, Migrator};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{Connection, PgConnection};

use super::configuracion::Secreto;

/// Cuánto se espera a la base antes de darla por caída.
pub const ESPERA: Duration = Duration::from_secs(2);

static MIGRACIONES: Migrator = sqlx::migrate!("../../migraciones");

/// No conecta todavía: el servidor debe arrancar aunque la base no esté.
pub fn conectar(url: &Secreto) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .acquire_timeout(ESPERA)
        .connect_lazy(url.exponer())
}

/// Aplica las migraciones pendientes. El servidor no lo hace al arrancar (ADR 0009).
pub async fn migrar(url: &Secreto) -> Result<(), MigrateError> {
    let mut conexion = PgConnection::connect(url.exponer()).await?;
    MIGRACIONES.run(&mut conexion).await?;
    conexion.close().await?;
    Ok(())
}
