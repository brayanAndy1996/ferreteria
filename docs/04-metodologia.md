# 04 · Metodología en este proyecto

La forma de trabajo completa está en `.claude/skills/metodologia-fabrica/SKILL.md`, ya ajustada. Aquí va solo lo propio de este repositorio.

## Roles y carpetas

| Rol | Modelo y esfuerzo | Escribe en |
| --- | --- | --- |
| arquitecto | Opus 5.6 · high | `docs/`, `.claude/`, `CLAUDE.md`, `crates/contratos/` |
| backend | Sonnet 5.6 · medium | `apps/api/`, `crates/`, `migraciones/` |
| frontend | Sonnet 5.6 · medium | `apps/web/` |
| movil | Sonnet 5.6 · medium | `apps/movil_caja/` |
| tester | Sonnet 5.6 · medium (Opus high en nivel A) | Pruebas y `docs/specs/` |
| adversario | Opus 5.6 · high | Pruebas y `HALLAZGOS.md` |
| devops | Haiku 5.5 · medium | `despliegue/`, `reglas/`, `.github/`, `docs/specs/` |

Solo tester y adversario escriben pruebas. Lo impone `.claude/hooks/limites.mjs`, probado en `limites.test.mjs`. El hook detiene descuidos; no es una barrera de seguridad, porque un comando de consola rebuscado podría esquivarlo. Por eso los escenarios ocultos viven en otra rama hasta la verificación.

## Decisiones

| Fecha | Decisión |
| --- | --- |
| 2026-12-22 | Montaje (spec 001) sin puerta humana propia: lo cubre la puerta 2 |
| 2026-12-22 | El despliegue al VPS sale de la spec 001 y tendrá la suya, antes del piloto |
| 2026-12-22 | Los mutantes empiezan con la primera spec de nivel A |
| 2026-12-22 | El desarrollo de las specs, desde el paso 3 de la 002, se hace en una conversación aparte |

## Preparar un entorno nuevo en la nube

Un contenedor nuevo no trae estas herramientas. En una PC, ver `README.md`.

- **Rust:** `rust-toolchain.toml` instala la versión al primer uso. Además: `cargo install --locked cargo-nextest@0.9.154`.
- **PostgreSQL:** encender Docker (`dockerd`) y `docker run -d --name ferre-pg -e POSTGRES_PASSWORD=local -p 5432:5432 postgres:18`. Las pruebas usan `DATABASE_URL=postgres://postgres:local@localhost:5432/postgres`.
- **Web:** `npm ci` en `apps/web`.
- **Flutter 3.50.4:** se descarga de `storage.googleapis.com`. El APK solo se construye en el CI, porque `dl.google.com` está bloqueado.
- **semgrep:** `pip install semgrep==1.190.0`.
- **Rama:** partir de la que tenga el último `ESTADO.md`.
