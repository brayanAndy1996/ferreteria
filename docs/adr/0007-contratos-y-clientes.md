# 0007 · Contratos y clientes generados

Estado: **propuesto** · 2026-12-22

## Contexto

Backend, web y móvil se programan en paralelo. Ninguno debe inventar una ruta o un campo.

## Opciones para la web

| Opción | A favor | En contra |
| --- | --- | --- |
| **A. orval 8.55.0** | Genera funciones para TanStack Query y datos simulados; no depende de la versión de TypeScript | Más código generado |
| B. openapi-typescript 7.13.0 | Genera solo tipos; mínimo | Declara soporte solo para TypeScript 5 |
| C. @hey-api/openapi-ts 0.99.0 | Completo | Aún sin versión 1: cambia seguido |

## Decisión

- Los mensajes se escriben una vez, en `crates/contratos`.
- **Servidor**: cada ruta se registra junto con su descripción (utoipa-axum). El servidor genera `apps/api/openapi.json`.
- **Web**: orval genera el cliente desde ese archivo. El CI falla si el archivo o el cliente no están al día.
- **Celular**: las llamadas al servidor las hace el núcleo en Rust, con los mismos tipos de `contratos`; no hay nada que generar. Flutter solo habla con el núcleo, por el puente que genera flutter_rust_bridge.
- La web usa **TypeScript 6.0.3**: typescript-eslint 8.77.0 no admite la 7.
- Las rutas llevan versión (`/v1`). Mientras haya apps que la usen, una versión solo agrega: no quita ni cambia el significado.

## Consecuencias

- Un cambio de contrato rompe la compilación de quien lo usa: se nota antes de probar.
- El frontend puede avanzar con datos simulados cuando el contrato existe y la ruta todavía no.
- Por comprobar en la spec 001: orval con TypeScript 6.0.3 y TanStack Query 5.108.9, y el puente con enteros de 64 bits.
