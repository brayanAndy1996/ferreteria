# 0010 · Reglas automáticas y CI

Estado: **propuesto** · 2026-12-22

## Contexto

Las convenciones críticas deben fallar por máquina. Rust compila lento y el CI liviano tiene 8 minutos.

## Opciones para las reglas

| Opción | A favor | En contra |
| --- | --- | --- |
| **A. Tipos, clippy configurado, semgrep y pruebas sobre el esquema y el contrato** | Herramientas conocidas | Varias herramientas |
| B. Lints propios del compilador (dylint) | Muy precisos | Atados a versiones inestables de Rust |
| C. Texto en `CLAUDE.md` | Gratis | Nadie lo comprueba |

## Decisión

Opción A. Las convenciones están en `docs/03-arquitectura.md`, sección 6. Dos pruebas hacen la mayor parte, ambas en el nivel 1:

- **Del esquema**: migra una base vacía y recorre el catálogo de PostgreSQL. Falla si una tabla no tiene ferretería, RLS forzado o relaciones compuestas, si hay una columna decimal, o si `app` puede editar ventas.
- **Del contrato**: recorre `openapi.json`. Falla si una ruta no declara permiso o si una que registra no pide identificador.

Para caber en el tiempo:

| Medida | Efecto |
| --- | --- |
| `dominio` casi sin dependencias | Sus pruebas, cobertura y mutantes tardan segundos |
| Trabajos en paralelo y solo de lo que cambió | Un cambio en la web no compila Rust |
| Caché de compilación y nextest | No se recompilan dependencias |
| Consultas ya verificadas, guardadas en el repositorio | Rust compila sin base |
| Un solo programa de pruebas por paquete | Menos enlazado |
| Mutantes solo sobre lo que cambió | Paralelo al nivel 2 |

El nivel 2 agrega la integración con PostgreSQL, el ataque de separación sobre todas las rutas, las pruebas de punta a punta, los escenarios ocultos y el APK.

## Consecuencias

- Con la caché vacía, el nivel 1 puede pasar de 8 minutos. Se acepta.
- semgrep sobre Rust queda por comprobar en la spec 001; la alternativa es ast-grep 0.51.4.
- Un repositorio privado consume minutos de GitHub Actions.
