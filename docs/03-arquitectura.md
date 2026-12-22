# 03 · Arquitectura

Estado: **borrador, espera la puerta 2** · 2026-12-22

## 1. Riesgo del dominio

Preguntas de la metodología adaptadas a ferreterías:

1. **Registra mal**: ¿un error deja guardado un cobro, vuelto, saldo, costo, stock o documento incorrecto?
2. **Expone**: ¿un error deja ver o cambiar datos de otra ferretería, o entrar sin permiso?
3. **No se nota**: ¿el cajero o el dueño tardaría en darse cuenta?
4. **Muchas combinaciones**: ¿mezcla presentaciones, listas de precios, medios de pago, equipos sin internet o usuarios a la vez?

| Módulo | Requerimientos | 1 | 2 | 3 | 4 | Nivel |
| --- | --- | --- | --- | --- | --- | --- |
| Acceso y separación entre ferreterías | RF-201 a 205, RNF-01 | no | sí | sí | sí | **A** |
| Cálculo: presentaciones, precios, totales, redondeo, costo y saldos | RF-302, 303, 305, 505, 506, 703 | sí | no | sí | sí | **A** |
| Inventario y traslados | RF-401 a 408 | sí | no | sí | sí | **A** |
| Ventas, anulaciones y devoluciones | RF-501, 504, 507 a 511, 513, 514 | sí | no | sí | sí | **A** |
| Caja y arqueo | RF-601 a 606 | sí | no | sí | sí | **A** |
| Venta sin internet y sincronización | RF-515, 516, RN-12 | sí | no | sí | sí | **A** |
| Facturación electrónica (versión 2) | RF-901 a 911 | sí | sí | sí | sí | **A** |
| Compras y deudas con proveedores | RF-702, 704 a 706 | * | no | sí | sí | **B** |
| Importación desde Excel y precios en bloque | RF-307, 308 | * | no | sí | sí | **B** |
| Reportes y exportaciones | RF-108, 801 a 805 | no | * | sí | sí | **B** |
| Planes y suscripciones | RF-104 a 107 | no | no | sí | sí | **B** |
| Catálogo, proveedores y etiquetas | RF-301, 304, 306, 309 a 311, 701 | no | no | sí | no | **C** |
| Registro de ferreterías, locales y cajas | RF-101 a 103 | no | no | sí | no | **C** |
| Celular como lector | RF-502, 503 | no | * | no | sí | **C** |
| Impresión de la nota de venta | RF-512 | no | no | no | sí | **C** |
| Configuración, textos, montaje | — | no | no | no | no | **D** |

\* El riesgo existe, pero lo cubre un módulo A. **Todo cálculo que queda registrado vive en el módulo de cálculo, y toda consulta pasa por la separación entre ferreterías.** Si una spec B o C rompe esa regla, sube a A.

El catálogo de ataques está en `docs/specs/ATAQUES.md`.
