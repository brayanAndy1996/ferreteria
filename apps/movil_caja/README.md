# App de caja (Android)

Requisitos: Flutter 3.50.4, Rust con rustup y, una sola vez:

    cargo install flutter_rust_bridge_codegen --version 2.13.0 --locked

Regenerar el puente (desde `apps/movil_caja`, igual en Windows):

    flutter_rust_bridge_codegen generate

No edites a mano `lib/src/rust/` ni `rust/src/frb_generated.rs`.

Al actualizar cargokit, repone los `CAMBIO LOCAL` de `rust_builder/cargokit/` (Rust de `rust-toolchain.toml` y sin `android-x86`, este último en `gradle/plugin.gradle`).

Ejecutar: `flutter run`. Android mínimo: 7.0 (API 24).
