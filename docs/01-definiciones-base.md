# 01 · Definiciones base

Estado: **aprobado en la puerta 1** · 2026-12-22

## Qué es

Un sistema en la nube que se vende por suscripción a ferreterías del Perú. Cada ferretería controla sus productos, stock, ventas, cajas y compras desde la web y el celular.

## Para quién

| Actor | Qué hace |
| --- | --- |
| Operador | Dueño del sistema. Da de alta ferreterías, administra planes, cobra y da soporte |
| Dueño | Ve y configura todo lo de su ferretería |
| Administrador | Dirige uno o más locales: precios, stock, compras y cajas |
| Cajero | Abre caja, vende, cobra y cierra caja |
| Vendedor | Atiende y arma ventas o cotizaciones; otro las cobra |
| Almacenero | Recibe mercadería, cuenta stock y registra traslados |
| Contador | Consulta y exporta; no modifica nada |

## Alcance

| Versión | Incluye |
| --- | --- |
| **1 · Piloto** | Web y app Android. Ferreterías, usuarios, productos, stock, ventas, caja, compras, traslados, reportes y suscripciones. Imprime una nota de venta interna |
| **2 · Facturación** | Boletas, facturas, notas, guías de remisión, consulta de RUC y DNI, exportación para el SIRE |
| **Después** | App instalable para Windows, iPhone, catálogo en línea, kits, números de serie, libro de reclamaciones virtual |

**Fuera de alcance:** venta al crédito, cobranza a clientes, despachos a obra, anticipos y entregas parciales.

## Glosario

| Término | Significado |
| --- | --- |
| Ferretería | Cliente del sistema, identificado por su RUC. Sus datos están separados de los demás |
| Local | Tienda de una ferretería. Tiene su propio stock y sus propias cajas |
| Caja | Punto de cobro de un local, con numeración propia |
| Turno | Periodo entre la apertura y el cierre de una caja |
| Equipo | PC o celular donde está abierta una caja |
| Celular vinculado | Celular que envía los códigos que escanea a una caja abierta en otro equipo |
| Unidad base | Unidad en la que se guarda el stock: metro, kilo o unidad |
| Presentación | Forma de comprar o vender un producto, con su equivalencia: rollo = 100 metros |
| Lista de precios | Precio según el cliente: público, maestro o mayorista |
| Movimiento de stock | Entrada o salida con fecha, motivo y usuario. El stock es la suma de los movimientos |
| Kardex | Historial de movimientos de un producto, con cantidades y costos |
| Merma | Pérdida por rotura, vencimiento o retazo |
| Arqueo | Comparación entre el efectivo esperado y el contado al cerrar el turno |
| Nota de venta interna | Constancia que imprime la versión 1. No es comprobante de pago |
| Régimen | Régimen tributario: Nuevo RUS, Especial, MYPE Tributario o General |

## Reglas del negocio

**Dinero**

- **RN-01** Los montos van en soles con dos decimales. Nunca se usan números de coma flotante.
- **RN-02** Los precios se registran con IGV incluido.
- **RN-03** Cada línea se redondea al céntimo (medio céntimo sube). El total es la suma de las líneas.
- **RN-04** La parte que se paga en efectivo se redondea hacia abajo a S/ 0.10. Los demás medios cobran el monto exacto. La diferencia queda registrada como redondeo.
- **RN-05** El IGV se obtiene de la suma de las líneas gravadas, con la tasa vigente en la fecha de la venta. Las líneas exoneradas o inafectas no llevan IGV. La tasa es un dato con fecha de inicio, no un valor fijo.
- **RN-06** El costo es el promedio ponderado de las compras, con el flete repartido. Es uno solo por producto en toda la ferretería. Si no hay stock o es negativo, el costo pasa a ser el de la compra.

**Stock**

- **RN-07** El stock se guarda en la unidad base, con hasta tres decimales, y solo cambia mediante movimientos.
- **RN-08** Se puede vender sin stock registrado, con alerta. Cada ferretería puede bloquearlo. Sin internet se usa el último stock conocido.
- **RN-09** Un traslado descuenta del origen al enviarse y suma en el destino al recibirse.

**Ventas y caja**

- **RN-10** Una venta no se borra ni se edita. Se anula con motivo, y se revierten su stock y su cobro.
- **RN-11** Una caja tiene un solo turno abierto y en un solo equipo a la vez.
- **RN-12** El número de la nota incluye caja, turno y correlativo (`C03-0042-000017`). No se repite, aunque el equipo esté sin internet.
- **RN-13** Todo descuento respeta el tope del rol. Si lo supera, otro usuario con permiso lo autoriza desde su propio equipo. La autorización pide internet.
- **RN-14** El día comercial usa la hora de Lima.

**Régimen y suscripción**

- **RN-15** El régimen se guarda con fecha de inicio. Lo ya vendido conserva el régimen que tenía.
- **RN-16** Una ferretería del Nuevo RUS tiene un solo local, y el sistema avisa al acercarse a su límite anual de ingresos.
- **RN-17** Con la suscripción vencida, la cuenta queda en solo lectura y puede exportar sus datos. Las ventas ya hechas en un celular se reciben igual.

## Decisiones del usuario

| Fecha | Decisión |
| --- | --- |
| 2026-12-22 | Servidor en Rust; app en Flutter con Rust; web en React; PostgreSQL. Pruebas en la PC y despliegue en un VPS |
| 2026-12-22 | La facturación electrónica va en la versión 2. Cada ferretería consigue su certificado digital por su cuenta |
| 2026-12-22 | Sin venta al crédito ni despachos |
| 2026-12-22 | La caja también se abre y se usa desde la web |
| 2026-12-22 | Android primero. La app para Windows, después del piloto |
| 2026-12-22 | Precios con IGV incluido; venta sin stock con alerta; efectivo redondeado a favor del cliente |
| 2026-12-22 | Se busca una ferretería real para el piloto antes de programar las ventas |
| 2026-12-22 | Estilo visual aprobado: ver `docs/diseno/estilo.md` |
| 2026-12-22 | Costo por promedio ponderado |
| 2026-12-22 | En la versión 1, las ferreterías pagan la suscripción por Yape o transferencia y el operador registra el pago |
| 2026-12-22 | Definiciones y requerimientos aprobados (puerta 1) |
| 2026-12-22 | Arquitectura, diez ADR y correcciones a las reglas aprobados (puerta 2) |
| 2026-12-22 | Sin internet se vende, se cobra, se registran movimientos de caja y se anota el cierre. Lo demás pide conexión |
| 2026-12-22 | En la web se imprime con el navegador. Respaldo diario durante el piloto |

## Preguntas abiertas

Para un asesor tributario. A-1 y A-2 afectan a la versión 1; las demás, a la 2:

- **A-1** Al calcular la ganancia, ¿se descuenta el IGV en todos los regímenes, salvo en el Nuevo RUS?
- **A-2** ¿La nota de venta interna con la leyenda «No es comprobante de pago» es suficiente para el piloto?
- **A-3** ¿El sistema puede firmar con el certificado de cada ferretería sin registrarse como Proveedor de Servicios Electrónicos?
- **A-4** Sin internet, ¿se puede entregar el ticket y firmar el comprobante al reconectarse?
- **A-5** ¿El redondeo en efectivo cambia el monto del comprobante?
- **A-6** ¿Qué productos de ferretería están sujetos a percepción o detracción?
- **A-7** ¿Qué exige la ley de datos personales si el servidor está fuera del Perú?
