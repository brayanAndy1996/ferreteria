//! CA-3 y CA-4: el contrato está al día y toda operación declara su permiso.

use serde_json::{Value, json};

/// Claves de una ruta que no son operaciones; cualquier otra se trata como operación,
/// para que un método nuevo no pase sin revisar.
const NO_SON_OPERACIONES: [&str; 4] = ["summary", "description", "servers", "parameters"];

fn faltas_de_permiso(documento: &Value) -> Vec<String> {
    let Some(rutas) = documento["paths"].as_object().filter(|r| !r.is_empty()) else {
        return vec!["el contrato no tiene rutas: no hay nada comprobado".to_string()];
    };
    let mut faltas = Vec::new();
    for (ruta, elemento) in rutas {
        let Some(elemento) = elemento.as_object() else {
            faltas.push(format!("{ruta}: la ruta no es un objeto"));
            continue;
        };
        for (metodo, operacion) in elemento {
            if NO_SON_OPERACIONES.contains(&metodo.as_str()) || metodo.starts_with("x-") {
                continue;
            }
            let declara = operacion["x-permiso"]
                .as_str()
                .is_some_and(|permiso| !permiso.trim().is_empty());
            if !declara {
                faltas.push(format!("{metodo} {ruta}: no declara permiso en x-permiso"));
            }
        }
    }
    faltas
}

fn generado() -> Value {
    serde_json::from_str(&api::contrato().to_pretty_json().unwrap()).unwrap()
}

#[test]
fn el_archivo_del_contrato_esta_al_dia() {
    let archivo = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/openapi.json"))
        .expect("falta apps/api/openapi.json: genéralo con generar_contrato");
    let generado = api::contrato().to_pretty_json().unwrap() + "\n";

    assert_eq!(
        archivo, generado,
        "openapi.json no está al día: corre `cargo run -p api --bin generar_contrato`"
    );
}

#[test]
fn toda_operacion_declara_su_permiso() {
    assert_eq!(faltas_de_permiso(&generado()), Vec::<String>::new());
}

#[test]
fn salud_es_publica() {
    assert_eq!(
        generado()["paths"]["/v1/salud"]["get"]["x-permiso"],
        "publico"
    );
}

#[test]
fn detecta_una_ruta_sin_permiso() {
    let mut documento = generado();
    documento["paths"]["/v1/mala"] = json!({ "post": { "responses": {} } });

    assert_eq!(
        faltas_de_permiso(&documento),
        ["post /v1/mala: no declara permiso en x-permiso"]
    );
}

#[test]
fn detecta_permiso_vacio_o_que_no_es_texto() {
    for malo in [json!(""), json!("  "), json!(null), json!(true)] {
        let mut documento = generado();
        documento["paths"]["/v1/salud"]["get"]["x-permiso"] = malo.clone();

        assert_eq!(
            faltas_de_permiso(&documento),
            ["get /v1/salud: no declara permiso en x-permiso"],
            "con x-permiso = {malo}"
        );
    }
}

#[test]
fn un_contrato_sin_rutas_no_pasa() {
    assert_eq!(faltas_de_permiso(&json!({ "paths": {} })).len(), 1);
}
