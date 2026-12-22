//! Funciones de `nucleo_app` que ve Flutter.

/// Versión del núcleo.
#[flutter_rust_bridge::frb(sync)]
pub fn version() -> String {
    nucleo_app::version()
}
