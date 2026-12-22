//! Arranque: `api` atiende y `api migrar` aplica las migraciones.

use std::error::Error;
use std::process::ExitCode;

use api::Estado;
use api::plataforma::{base, configuracion};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt().json().init();

    let orden = std::env::args().nth(1);
    let resultado = match orden.as_deref() {
        None => atender().await,
        Some("migrar") => migrar().await,
        Some(_) => Err("Orden desconocida. Usa `api` o `api migrar`.".into()),
    };

    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "el servidor se detuvo con un error");
            ExitCode::FAILURE
        }
    }
}

async fn atender() -> Result<(), Box<dyn Error>> {
    let config = configuracion::Configuracion::del_entorno()?;
    let estado = Estado {
        // El error original no se muestra: viene de leer una dirección con clave.
        base: base::conectar(&config.base_url)
            .map_err(|_| "BASE_URL_BD no es una dirección de PostgreSQL válida. Revísala.")?,
    };
    let oyente = TcpListener::bind(config.escuchar).await?;
    tracing::info!(direccion = %config.escuchar, "servidor escuchando");

    axum::serve(oyente, api::aplicacion(estado.clone()))
        .with_graceful_shutdown(apagado())
        .await?;

    estado.base.close().await;
    tracing::info!("servidor detenido");
    Ok(())
}

async fn migrar() -> Result<(), Box<dyn Error>> {
    base::migrar(&configuracion::base_url()?).await?;
    tracing::info!("migraciones aplicadas");
    Ok(())
}

/// Espera SIGTERM (Docker) o Ctrl+C. Si no se puede escuchar una señal, se ignora esa.
async fn apagado() {
    let interrupcion = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::warn!(%error, "no se puede escuchar Ctrl+C");
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminacion = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut senal) => {
                senal.recv().await;
            }
            Err(error) => {
                tracing::warn!(%error, "no se puede escuchar SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    // En Windows no hay SIGTERM.
    #[cfg(not(unix))]
    let terminacion = std::future::pending::<()>();

    tokio::select! {
        () = interrupcion => {}
        () = terminacion => {}
    }
    tracing::info!("deteniendo el servidor");
}
