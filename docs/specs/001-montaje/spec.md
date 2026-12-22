# 001 · Montaje de la fábrica

Nivel: D · Estado: en curso · Requerimientos: RNF-06, RNF-07

## Objetivo

Que el esqueleto levante en una PC con Windows, que las reglas críticas fallen solas y que el CI quede en verde. Sin funciones de ferretería.

## Alcance

- Servidor con una sola ruta, `GET /v1/salud`, conectado a PostgreSQL 18.
- Contrato generado y cliente web generado desde él.
- Web con una pantalla que muestra el estado del servidor, con el estilo aprobado.
- App Flutter con una pantalla que muestra la versión del núcleo en Rust, por el puente.
- Entorno local con un solo comando, reglas automáticas y CI.
- Roles, límites y tableros.

## Fuera de alcance

Ingreso, ferreterías y toda tabla de negocio (spec 002 en adelante). Despliegue al VPS, respaldos y mutantes.

## Criterios de aceptación

- **CA-1** `docker compose -f despliegue/local/compose.yaml up --build` deja la web en `http://localhost:8080`, y ahí se ve «Servidor en línea».
- **CA-2** `GET /v1/salud` responde 200 con `{"estado":"en_linea","version":"0.1.0"}` y, sin base de datos, 503 con `{"estado":"sin_base","version":"0.1.0"}`. No revela direcciones, usuarios ni claves.
- **CA-3** `apps/api/openapi.json` y el cliente web se generan con un comando, y el CI falla si no están al día.
- **CA-4** Toda ruta del contrato declara su permiso en `x-permiso` (`publico` en salud); una prueba falla si falta.
- **CA-5** Una prueba migra una base vacía y falla si una tabla no tiene `ferreteria_id`, RLS activado y forzado, relaciones que incluyan la ferretería, o si tiene columnas flotantes o decimales. Se demuestra con tablas malas a propósito.
- **CA-6** Fallan solos: `f64` en código Rust, `unwrap` en producción, `fetch` fuera del cliente generado y un secreto en el código. Se demuestra con un ejemplo malo de cada uno.
- **CA-7** El hook impide que `backend` edite una prueba y lea `holdout/`.
- **CA-8** `flutter analyze` y `flutter test` pasan, y el CI construye el APK.
- **CA-9** El nivel 1 del CI queda en verde y se anota cuánto tardó con y sin caché. Meta: 8 minutos.

## Decisiones del usuario

- 2026-12-22: arquitectura aprobada (puerta 2).
