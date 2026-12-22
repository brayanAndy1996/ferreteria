//! Escribe `apps/api/openapi.json` a partir de las rutas del servidor.

use std::process::ExitCode;

const DESTINO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/openapi.json");

fn main() -> ExitCode {
    let escrito = api::contrato()
        .to_pretty_json()
        .map_err(std::io::Error::from)
        .and_then(|texto| std::fs::write(DESTINO, texto + "\n"));

    match escrito {
        Ok(()) => {
            println!("Contrato escrito en {DESTINO}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("No se pudo escribir {DESTINO}: {error}. Revisa los permisos.");
            ExitCode::FAILURE
        }
    }
}
