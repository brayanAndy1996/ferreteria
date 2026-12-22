# 001 · Resultados

Verificado el 2026-12-22. CI: corrida [50955393480](https://github.com/brayanAndy1996/ferreteria/actions/runs/50955393480), commit `64a07eb`.

| Criterio | Evidencia | Resultado |
| --- | --- | --- |
| CA-1 | `docker compose -f despliegue/local/compose.yaml up --build` desde cero, aquí y en el CI (trabajo «Entorno local»). La web muestra «Servidor en línea». **Falta en Windows** | Cumple en Linux |
| CA-2 | `cargo nextest run -p api`, módulo `salud`: 200 y 503 con cuerpo exacto; el 503 no revela nada y llega en 2 s | Cumple |
| CA-3 | `npm run revisar` y el módulo `contrato` fallan si el contrato o el cliente cambian | Cumple |
| CA-4 | Módulo `contrato`: detecta una ruta sin permiso | Cumple |
| CA-5 | Módulo `esquema`: detecta cada tabla mala y no da falsas alarmas con las correctas | Cumple |
| CA-6 | En una copia: clippy rechaza `f64` y `unwrap`; ESLint, `fetch`; gitleaks, un secreto; semgrep, una ruta fuera del contrato y RLS desactivado | Cumple |
| CA-7 | `claude --agent backend` en una copia: editar una prueba, bloqueado; escribir en `crates/`, permitido. `node --test ".claude/hooks/*.test.mjs"`: 10 de 10 | Cumple |
| CA-8 | `flutter analyze` limpio, `flutter test` 4 de 4. APK de depuración construido en el CI (81 MB) | Cumple |
| CA-9 | Todo en verde. Nivel 1 sin caché: 2 min 1 s (Rust, el más lento). Con caché: por medir en la próxima corrida con cambios de código | Cumple |

Nivel 2 sin caché: APK 6 min 2 s, puente 2 min 53 s, entorno local 2 min.

Pruebas: 24 del servidor, 5 de la web, 4 de la app y 10 del hook.
