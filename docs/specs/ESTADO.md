# Estado

| Spec | Nivel | Estado | Tarea actual | Nota |
| --- | --- | --- | --- | --- |
| 001-montaje | D | hecha | — | CI en verde. Falta que el usuario pruebe en Windows |
| 002-acceso-y-separacion | A | aprobada | Paso 3, sin empezar | Sigue el plan. Leer antes `notas-para-el-plan.md` de la spec |

# Backlog

Aprobado en la puerta 3 el 2026-12-22. Cada spec se especifica y se aprueba cuando le toca.

## Hito 1 · Se puede vender en la web

| Spec | Nivel | Qué entrega | Requerimientos | Depende de |
| --- | --- | --- | --- | --- |
| 002-acceso-y-separacion | A | Ingreso, sesiones, roles, permisos, auditoría y separación entre ferreterías | RF-201, 202, 203, 204, 205 | 001 |
| 003-pruebas-de-riesgo | D | Búsqueda en un celular barato, ticketera real y velocidad desde Lima. Necesita equipos del usuario | — | 001 |
| 004-calculo-de-venta | A | Presentaciones, precios, totales, redondeo, IGV y costo, sin pantallas | RF-302, 303, 305, 505 | 001 |
| 005-ferreteria-y-locales | C | Alta de la ferretería, régimen, locales y cajas | RF-101, 102, 103 | 002 |
| 006-catalogo | C | Productos, variantes, búsqueda y fotos | RF-301, 304, 306, 310, 311 | 004, 005 |
| 007-inventario | A | Movimientos, saldo, kardex, mermas y alertas de stock | RF-401, 402, 403, 405, 408 | 006 |
| 008-caja-y-turnos | A | Apertura, movimientos, arqueo y cierre | RF-601, 602, 603, 604 | 005 |
| 009-venta-en-la-web | A | Vender, cobrar, ventas en espera, lector USB y nota impresa | RF-501, 504, 507, 508, 511, 512, 513, 514, 606 | 007, 008 |
| 010-anulaciones-y-descuentos | A | Anular, devolver, cambiar y autorizar descuentos | RF-506, 510 | 009 |
| 011-despliegue | B | VPS, respaldo diario y restauración probada | RNF-05 | 009 |

## Hito 2 · Se puede vender en el celular, sin internet

| Spec | Nivel | Qué entrega | Requerimientos | Depende de |
| --- | --- | --- | --- | --- |
| 012-nucleo-sin-internet | A | Cola de ventas, sincronización, liberación de caja y ventas tardías, sin pantallas | RF-515, 516, 605 | 010 |
| 013-app-android | B | Pantallas de venta, cobro, caja y productos, con cámara y ticketera Bluetooth | RF-502 | 012, 003 |
| 014-celular-como-lector | C | Vincular el celular a una caja con un QR | RF-503 | 013 |

## Hito 3 · Gestión completa

| Spec | Nivel | Qué entrega | Requerimientos | Depende de |
| --- | --- | --- | --- | --- |
| 015-importacion-y-precios | B | Productos desde Excel, precios en bloque y etiquetas | RF-307, 308, 309 | 006 |
| 016-compras | B | Proveedores, órdenes, recepción, deudas y devoluciones | RF-701, 702, 703, 704, 705, 706 | 007 |
| 017-conteos-y-traslados | A | Conteo físico, traslados entre locales y vencimientos | RF-404, 406, 407 | 007 |
| 018-cotizaciones | C | Cotizar, compartir en PDF y convertir en venta | RF-509 | 009 |
| 019-reportes | B | Resumen del día, ventas, márgenes y exportaciones | RF-108, 801, 802, 803, 804, 805 | 010, 016 |
| 020-planes-y-operador | B | Planes, suscripciones, solo lectura y tu panel | RF-104, 105, 106, 107 | 005 |

**El piloto puede empezar al cerrar el hito 1**, con ventas en la web. La versión 2 (facturación) se divide en specs después del hito 3.
