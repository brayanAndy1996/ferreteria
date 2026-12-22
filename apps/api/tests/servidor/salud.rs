//! CA-2: `GET /v1/salud`.

use std::net::TcpListener;
use std::time::{Duration, Instant};

use api::Estado;
use api::plataforma::base;
use api::plataforma::configuracion::Secreto;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

const EN_LINEA: &str = r#"{"estado":"en_linea","version":"0.1.0"}"#;
const SIN_BASE: &str = r#"{"estado":"sin_base","version":"0.1.0"}"#;
const PRIVADOS: [&str; 4] = [
    "usuario_reservado",
    "clave_reservada",
    "base_reservada",
    "127.0.0.1",
];

struct Respuesta {
    codigo: StatusCode,
    cuerpo: String,
    /// Cabeceras y cuerpo: todo lo que ve quien pregunta.
    visible: String,
    demora: Duration,
}

async fn pedir_salud(base: PgPool) -> Respuesta {
    let pedido = Request::get("/v1/salud").body(Body::empty()).unwrap();
    let inicio = Instant::now();
    let respuesta = tokio::time::timeout(
        Duration::from_secs(10),
        api::aplicacion(Estado { base }).oneshot(pedido),
    )
    .await
    .expect("salud no respondió en 10 segundos")
    .unwrap();
    let demora = inicio.elapsed();
    let codigo = respuesta.status();
    let cabeceras = format!("{:?}", respuesta.headers());
    let bytes = to_bytes(respuesta.into_body(), 4096).await.unwrap();
    let cuerpo = String::from_utf8(bytes.to_vec()).unwrap();
    Respuesta {
        codigo,
        visible: format!("{cabeceras}\n{cuerpo}"),
        cuerpo,
        demora,
    }
}

fn direccion_reservada(puerto: u16) -> String {
    format!("postgres://usuario_reservado:clave_reservada@127.0.0.1:{puerto}/base_reservada")
}

fn comprobar_sin_base(respuesta: &Respuesta, puerto: u16) {
    assert_eq!(respuesta.codigo, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(respuesta.cuerpo, SIN_BASE);
    for privado in PRIVADOS {
        assert!(!respuesta.visible.contains(privado), "revela {privado}");
    }
    assert!(
        !respuesta.visible.contains(&puerto.to_string()),
        "revela el puerto"
    );
}

#[tokio::test]
async fn con_base_responde_en_linea() {
    let url = std::env::var("DATABASE_URL").expect("define DATABASE_URL para las pruebas");
    let base = base::conectar(&Secreto::nuevo(url)).unwrap();

    let respuesta = pedir_salud(base).await;

    assert_eq!(respuesta.codigo, StatusCode::OK);
    assert_eq!(respuesta.cuerpo, EN_LINEA);
}

#[tokio::test]
async fn sin_base_responde_503_sin_revelar_nada() {
    // Se toma un puerto libre y se suelta: nadie escucha en él.
    let puerto = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let base = base::conectar(&Secreto::nuevo(direccion_reservada(puerto))).unwrap();

    let respuesta = pedir_salud(base).await;

    comprobar_sin_base(&respuesta, puerto);
}

#[tokio::test]
async fn con_una_base_muda_responde_a_los_2_segundos() {
    // Acepta la conexión TCP y nunca contesta.
    let muda = TcpListener::bind("127.0.0.1:0").unwrap();
    let puerto = muda.local_addr().unwrap().port();
    // Un grupo sin límite corto propio: el límite tiene que ponerlo la ruta.
    let base = PgPoolOptions::new()
        .acquire_timeout(Duration::from_secs(30))
        .connect_lazy(&direccion_reservada(puerto))
        .unwrap();

    let respuesta = pedir_salud(base).await;

    comprobar_sin_base(&respuesta, puerto);
    assert!(
        respuesta.demora >= Duration::from_millis(1900),
        "se rindió antes de tiempo: {:?}",
        respuesta.demora
    );
    // Margen para una máquina cargada.
    assert!(
        respuesta.demora < Duration::from_millis(3500),
        "tardó más que el límite: {:?}",
        respuesta.demora
    );
}

#[sqlx::test(migrations = false)]
async fn una_consulta_que_no_puede_conseguir_conexion_respeta_el_limite(base: PgPool) {
    let unica = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(30))
        .connect_with((*base.connect_options()).clone())
        .await
        .unwrap();
    let ocupada = unica.acquire().await.unwrap();

    let respuesta = pedir_salud(unica.clone()).await;

    assert_eq!(respuesta.codigo, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(respuesta.cuerpo, SIN_BASE);
    assert!(
        respuesta.demora < Duration::from_millis(3500),
        "{:?}",
        respuesta.demora
    );
    drop(ocupada);
}
