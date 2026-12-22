//! Núcleo del celular. La app en Flutter solo habla con este paquete.

/// Versión del núcleo, para mostrarla en la app.
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
