//! Servidor de la ferretería. La biblioteca expone lo que las pruebas necesitan.

pub mod plataforma;

use axum::Router;
use utoipa::OpenApi;
use utoipa::openapi::OpenApi as Contrato;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

/// Lo que comparten las rutas.
#[derive(Clone)]
pub struct Estado {
    pub base: sqlx::PgPool,
}

#[derive(OpenApi)]
#[openapi(info(title = "Ferretería", description = "Contrato del servidor"))]
struct Documento;

// Cada ruta se registra junto con su descripción: el contrato no puede olvidar una.
fn rutas() -> OpenApiRouter<Estado> {
    OpenApiRouter::with_openapi(Documento::openapi()).routes(routes!(plataforma::salud::salud))
}

pub fn aplicacion(estado: Estado) -> Router {
    let (router, _) = rutas().split_for_parts();
    router.with_state(estado)
}

pub fn contrato() -> Contrato {
    let mut contrato = rutas().into_openapi();
    // utoipa la declara vacía porque el paquete no tiene licencia pública.
    contrato.info.license = None;
    contrato
}
