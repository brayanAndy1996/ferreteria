# 001 · Cierre

Fusión: sin PR; el repositorio todavía no tiene rama `main`. 2026-12-22

Decisiones: las migraciones corren como `migrador` y los usuarios de base se crean al iniciar PostgreSQL (ADR 0009). La app se compila con el Rust fijado en `rust-toolchain.toml`.

Hallazgos: 2 bajos y 1 medio, en `docs/specs/HALLAZGOS.md`.

Pendiente para otras specs:

- 002: regla que prohíba usar el pool directo; que `app` no pueda editar ventas; que una política `USING (true)` se detecte con el ataque de separación.
- 013: firmar el APK con una clave propia, no la de depuración.
- El usuario comprueba el arranque en Windows.

## Métricas

Horas: 0.5 · Costo o tokens: unos 690 mil tokens de subagentes (Sonnet 5.6) · Escalamientos: 0 · Hallazgos (b/m/a): 2/1/0 · A la primera: 6 de 7 · Mutantes muertos: no aplica · Defectos escapados: 0
