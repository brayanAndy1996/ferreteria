# 001 · Tareas

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T1 | arquitecto | Opus · high | — | — | — | — | hecha |
| T2 | backend | Sonnet · medium | T1 | — | — | — | hecha |
| T3 | frontend | Sonnet · medium | T2 | — | — | ∥ | en curso |
| T4 | movil | Sonnet · medium | T2 | — | — | ∥ | en curso |
| T5 | tester | Sonnet · medium | T2 | — | — | ∥ | en curso |
| T6 | devops | Sonnet · medium | T2, T3, T4 | — | — | — | pendiente |
| T7 | tester | Sonnet · medium | T6 | — | — | — | pendiente |

### T1 · Fábrica

Hacer: CLAUDE.md, roles, hook con su prueba, plantillas y tableros.
Hecho cuando: `node --test ".claude/hooks/*.test.mjs"` pasa. Cubre CA-7.

### T2 · Workspace y servidor

Contexto: esta spec; `docs/03-arquitectura.md` secciones 3, 5 y 6; ADR 0001, 0002, 0007, 0009 y 0010.
Hacer: workspace con `apps/api`, `crates/{dominio,contratos,nucleo_app}`, lints y `clippy.toml`; `GET /v1/salud`; generador de `openapi.json`; `migraciones/0001` con los usuarios de base sin claves.
Hecho cuando: compila sin avisos, clippy limpio, y salud responde como CA-2 con y sin base.

### T3 · Web

Contexto: esta spec; `docs/diseno/estilo.md`; `apps/api/openapi.json`; ADR 0005 y 0007.
Hacer: Vite, React, TypeScript 6.0.3, ESLint, orval y la pantalla de estado.
Hecho cuando: `npm run revisar` (tipos, lint, cliente al día, build) pasa. Cubre parte de CA-3 y CA-6.

### T4 · App

Contexto: esta spec; `docs/diseno/estilo.md`; `crates/nucleo_app`; ADR 0002 y 0007.
Hacer: proyecto Flutter solo Android, puente con `nucleo_app` y pantalla con la versión.
Hecho cuando: `flutter analyze` limpio y la pantalla muestra la versión que devuelve Rust. Cubre CA-8 salvo el APK.

### T5 · Pruebas de base

Contexto: esta spec; interfaz pública de `apps/api`; ADR 0001, 0002 y 0010.
Hacer: pruebas de salud, del contrato (CA-4) y del esquema (CA-5) con tablas malas a propósito.
Hecho cuando: pasan con lo correcto y se demuestra que fallan con lo malo.

### T6 · Entorno local, reglas y CI

Contexto: esta spec; ADR 0009 y 0010; `package.json`, `Cargo.toml` y `pubspec.yaml`.
Hacer: Compose local, imágenes, reglas de semgrep con ejemplos malos, gitleaks y CI de dos niveles.
Hecho cuando: CA-1 y CA-6 se cumplen y el CI queda en verde. Se usa Sonnet porque diseña CI y Docker.

### T7 · Verificación

Contexto: esta spec y el repositorio.
Hacer: escribir las pruebas de las pantallas de web y app; comprobar cada criterio y anotar la evidencia en `resultados.md`.
Hecho cuando: CA-1 a CA-9 tienen comando y resultado.
