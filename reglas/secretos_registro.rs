fn malas(config: Configuracion, base_url: &str) {
    // ruleid: secreto-en-registro
    tracing::info!(url = config.base_url.exponer(), "conectando");
    // ruleid: secreto-en-registro
    println!("{}", secreto.exponer());
    // ruleid: secreto-en-registro
    tracing::warn!("no se pudo abrir {base_url}");
    // ruleid: secreto-en-registro
    dbg!(&base_url);
    // ruleid: secreto-en-registro
    error!("fallo en {}", std::env::var("DATABASE_URL").unwrap_or_default());
    // ruleid: secreto-en-registro
    tracing::debug!(
        a = 1,
        b = format!("{}", otro(x.exponer())),
    );
}

fn buenas(url: &Secreto) {
    // ok: secreto-en-registro
    tracing::info!("migraciones aplicadas");
    // ok: secreto-en-registro
    tracing::error!("Falta la variable BASE_URL_BD. Defínela.");
    // ok: secreto-en-registro
    println!("Contrato escrito en {DESTINO}");
    // ok: secreto-en-registro
    let conexion = PgConnection::connect(url.exponer()).await;
}
