//! Un solo programa de pruebas para el servidor (ADR 0010).
// Clippy solo perdona esto dentro de `#[test]`; las funciones auxiliares de las pruebas
// también deben poder detenerse cuando falta algo del entorno.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod contrato;
mod esquema;
mod salud;
