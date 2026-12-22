fn malas() {
    // ruleid: ruta-fuera-del-contrato
    let a = Router::new().route("/v1/x", get(x));
    // ruleid: ruta-fuera-del-contrato
    let b = OpenApiRouter::new().route("/v1/x", get(x));
    // ruleid: ruta-fuera-del-contrato
    let c = a.route_service("/v1/y", servicio);
}

fn buena() {
    // ok: ruta-fuera-del-contrato
    let a = OpenApiRouter::new().routes(routes!(plataforma::salud::salud));
}
