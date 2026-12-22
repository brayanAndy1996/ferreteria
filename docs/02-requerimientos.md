# 02 · Requerimientos

Estado: **aprobado en la puerta 1** · 2026-12-22 · Los casos de oro siguen siendo propuestos

La numeración es por módulo, para poder agregar requerimientos sin renumerar. **V1** = piloto, **V2** = facturación, **D** = después.

## 1. Ferreterías y suscripción

| ID | Requerimiento | V |
| --- | --- | --- |
| RF-101 | Registrar una ferretería con RUC, razón social, régimen y datos de contacto | V1 |
| RF-102 | Definir el régimen con fecha de inicio y conservar los anteriores | V1 |
| RF-103 | Crear locales y, en cada uno, sus cajas | V1 |
| RF-104 | Definir planes con límite de locales, cajas y usuarios | V1 |
| RF-105 | Registrar el pago de la suscripción y su fecha de vencimiento | V1 |
| RF-106 | Avisar antes del vencimiento y pasar la cuenta a solo lectura si vence | V1 |
| RF-107 | Dar al operador un panel con ferreterías, planes, vencimientos y uso | V1 |
| RF-108 | Exportar todos los datos de una ferretería a pedido del dueño | V1 |
| RF-109 | Cobrar la suscripción automáticamente | D |

## 2. Usuarios y permisos

| ID | Requerimiento | V |
| --- | --- | --- |
| RF-201 | Ingresar con usuario y contraseña, y recuperar el acceso | V1 |
| RF-202 | Asignar un rol a cada usuario y los locales donde trabaja | V1 |
| RF-203 | Limitar por rol la vista de costos y márgenes, las anulaciones y los descuentos | V1 |
| RF-204 | Desactivar un usuario y cerrar de inmediato sus sesiones. Un celular sin internet se bloquea al reconectarse y opera como máximo 72 horas sin contacto | V1 |
| RF-205 | Registrar quién cambió un precio, anuló una venta o ajustó stock, y cuándo | V1 |

## 3. Productos y precios

| ID | Requerimiento | V |
| --- | --- | --- |
| RF-301 | Registrar productos con código, código de barras, marca, categoría, medida, ubicación y foto | V1 |
| RF-302 | Definir la unidad base y varias presentaciones con su equivalencia | V1 |
| RF-303 | Vender cantidades con decimales | V1 |
| RF-304 | Agrupar variantes por medida, color, voltaje o espesor | V1 |
| RF-305 | Definir precio público, maestro y mayorista por presentación, y precio por volumen | V1 |
| RF-306 | Buscar por nombre parcial, código, marca o nombre popular, sin importar tildes | V1 |
| RF-307 | Cambiar precios en bloque por marca, categoría o proveedor, con vista previa | V1 |
| RF-308 | Importar productos desde Excel y mostrar qué filas fallaron y por qué | V1 |
| RF-309 | Imprimir etiquetas con código de barras | V1 |
| RF-310 | Guardar el tipo de IGV y la unidad según SUNAT de cada producto | V1 |
| RF-311 | Mostrar una ilustración de la categoría cuando el producto no tiene foto | V1 |
| RF-312 | Sugerir productos equivalentes, armar kits y registrar números de serie | D |

## 4. Inventario

| ID | Requerimiento | V |
| --- | --- | --- |
| RF-401 | Actualizar el stock por local con cada venta, compra, devolución, traslado o ajuste | V1 |
| RF-402 | Mostrar el kardex de un producto con cantidades y costos | V1 |
| RF-403 | Avisar cuando un producto llega a su stock mínimo y sugerir cuánto reponer | V1 |
| RF-404 | Contar el inventario total o por partes y registrar las diferencias | V1 |
| RF-405 | Registrar mermas, retazos y uso interno con su motivo | V1 |
| RF-406 | Controlar lotes con fecha de vencimiento y avisar antes de que venzan | V1 |
| RF-407 | Trasladar productos entre locales, con envío y recepción | V1 |
| RF-408 | Alertar cuando el stock queda negativo | V1 |

## 5. Ventas

| ID | Requerimiento | V |
| --- | --- | --- |
| RF-501 | Vender desde la web y desde la app, buscando o escaneando productos | V1 |
| RF-502 | Escanear con un lector USB en la web y con la cámara en la app | V1 |
| RF-503 | Vincular un celular a una caja abierta mediante un QR y usarlo como lector | V1 |
| RF-504 | Cobrar en efectivo, Yape, Plin, tarjeta o transferencia, combinando medios | V1 |
| RF-505 | Calcular el redondeo en efectivo y el vuelto | V1 |
| RF-506 | Aplicar descuentos con tope por rol y pedir autorización si se supera | V1 |
| RF-507 | Dejar ventas en espera y retomarlas | V1 |
| RF-508 | Permitir que un vendedor arme la venta y un cajero la cobre | V1 |
| RF-509 | Crear cotizaciones con vigencia, compartirlas en PDF y convertirlas en venta | V1 |
| RF-510 | Anular una venta y registrar devoluciones o cambios, a stock o a merma | V1 |
| RF-511 | Alertar al vender sin stock o por debajo del costo | V1 |
| RF-512 | Imprimir la nota de venta en ticketera, con la leyenda «No es comprobante de pago» | V1 |
| RF-513 | Anotar en la venta el número de la boleta o factura emitida fuera del sistema | V1 |
| RF-514 | Guardar el documento y el nombre del cliente cuando los dé | V1 |
| RF-515 | Vender sin internet en la app y sincronizar al reconectarse, sin duplicar ni perder ventas | V1 |
| RF-516 | Mostrar qué ventas faltan sincronizar | V1 |

## 6. Caja

| ID | Requerimiento | V |
| --- | --- | --- |
| RF-601 | Abrir caja con un efectivo inicial, desde la web o la app. Pide internet un momento | V1 |
| RF-602 | Impedir que una caja se abra en dos equipos a la vez | V1 |
| RF-603 | Registrar ingresos, gastos menores y retiros con su motivo | V1 |
| RF-604 | Cerrar caja con arqueo por medio de pago y mostrar las diferencias | V1 |
| RF-605 | Permitir que un administrador libere una caja que quedó abierta en un equipo perdido o dañado | V1 |
| RF-606 | Alertar cuando un cobro llega al monto que exige usar un medio bancario | V1 |

## 7. Compras y proveedores

| ID | Requerimiento | V |
| --- | --- | --- |
| RF-701 | Registrar proveedores con sus productos y condiciones de pago | V1 |
| RF-702 | Crear órdenes de compra y recibir la mercadería total o parcial | V1 |
| RF-703 | Registrar la compra con su comprobante y repartir el flete en el costo | V1 |
| RF-704 | Avisar cuando sube un costo y sugerir un precio según el margen | V1 |
| RF-705 | Llevar lo que se debe a proveedores, con vencimientos y pagos | V1 |
| RF-706 | Registrar devoluciones a proveedores | V1 |
| RF-707 | Comparar precios históricos entre proveedores | D |

## 8. Reportes

| ID | Requerimiento | V |
| --- | --- | --- |
| RF-801 | Resumen del día: ventas, cajas, ventas por hora y productos por reponer | V1 |
| RF-802 | Ventas por fecha, local, vendedor, producto, categoría y medio de pago | V1 |
| RF-803 | Ganancia y margen por producto y por venta | V1 |
| RF-804 | Productos más vendidos, sin movimiento y valor del inventario | V1 |
| RF-805 | Exportar los reportes a Excel | V1 |

## 9. Facturación electrónica

| ID | Requerimiento | V |
| --- | --- | --- |
| RF-901 | Guardar el certificado digital de cada ferretería cifrado y avisar antes de que venza | V2 |
| RF-902 | Emitir boletas, facturas y notas de crédito y débito, según el régimen | V2 |
| RF-903 | Enviar los comprobantes a SUNAT y mostrar si fueron aceptados, observados o rechazados | V2 |
| RF-904 | Reintentar los envíos pendientes y alertar antes de que venza el plazo | V2 |
| RF-905 | Exigir la identificación del comprador cuando la boleta supere el monto legal | V2 |
| RF-906 | Emitir guías de remisión para los traslados entre locales | V2 |
| RF-907 | Consultar RUC y DNI para completar los datos del cliente | V2 |
| RF-908 | Entregar el PDF y el XML al cliente | V2 |
| RF-909 | Exportar ventas y compras para el SIRE | V2 |
| RF-910 | Cambiar tasas, montos y plazos legales sin modificar el programa | V2 |
| RF-911 | Aplicar percepciones y detracciones cuando correspondan | V2 |

## Historias principales

- **HU-01** Como dueño, registro mi ferretería, mi local y mi caja para empezar a vender el mismo día.
- **HU-02** Como dueño, importo mis productos desde Excel para no escribirlos uno por uno.
- **HU-03** Como cajero, abro mi caja en la web y cobro con lector para atender rápido.
- **HU-04** Como cajero, uso mi celular como lector de la PC porque no tengo uno USB.
- **HU-05** Como vendedor, vendo 37.5 metros de un rollo sin hacer cuentas a mano.
- **HU-06** Como cajero, sigo vendiendo en el celular cuando se va el internet.
- **HU-07** Como cajero, cierro mi turno y veo si falta o sobra dinero.
- **HU-08** Como administrador, autorizo un descuento mayor sin dar mi contraseña al cajero.
- **HU-09** Como almacenero, recibo una compra incompleta y registro solo lo que llegó.
- **HU-10** Como almacenero, cuento un pasillo con el celular y corrijo las diferencias.
- **HU-11** Como dueño, veo desde mi celular cuánto vendí hoy en todos mis locales.
- **HU-12** Como operador, veo qué ferreterías vencen esta semana.

## No funcionales

Las metas son propuestas y se confirman con la arquitectura.

| ID | Requerimiento |
| --- | --- |
| RNF-01 | Ninguna ferretería puede ver ni modificar datos de otra, tampoco cambiando identificadores |
| RNF-02 | Buscar entre 10,000 productos responde en menos de 300 ms, también sin internet |
| RNF-03 | Registrar una venta en la web toma menos de 1 segundo |
| RNF-04 | La app funciona sin internet al menos un día completo de ventas |
| RNF-05 | Respaldo diario fuera del VPS, con una restauración probada cada mes |
| RNF-06 | Contraseñas con hash y conexiones cifradas; ningún secreto en código ni registros |
| RNF-07 | El sistema completo se levanta en una PC con Windows para probarlo |
| RNF-08 | La web se usa bien en PC y celular; la app, en celulares Android de gama baja |
| RNF-09 | Textos con contraste mínimo de 4.5:1 y zonas táctiles de 48 px |
| RNF-10 | Interfaz en español, montos en soles y hora de Lima |

## Casos de oro

**Propuestos, con datos inventados.** Se reemplazan o confirman con ejemplos de la ferretería piloto.

| ID | Situación | Resultado exacto |
| --- | --- | --- |
| CO-01 | De un rollo de 100 m se venden 37.5 m a S/ 2.50 el metro | Línea S/ 93.75; quedan 62.5 m |
| CO-02 | 37.5 m de cable a S/ 2.50, 0.75 kg de clavos a S/ 8.00 y una wincha a S/ 18.50. Paga en efectivo con S/ 120.00 | Suma S/ 118.25; cobra S/ 118.20; redondeo S/ 0.05; vuelto S/ 1.80 |
| CO-03 | La misma venta, pagada con Yape | Cobra S/ 118.25, sin redondeo |
| CO-04 | La misma venta: S/ 50.00 por Yape y el resto en efectivo, con S/ 70.00 | Efectivo S/ 68.20; redondeo S/ 0.05; vuelto S/ 1.80 |
| CO-05 | IGV incluido en S/ 118.25, con todas las líneas gravadas y tasa de 18 % | Base S/ 100.21; IGV S/ 18.04 |
| CO-06 | Se anula la venta de CO-02 en el mismo turno | Vuelven 37.5 m, 0.75 kg y 1 wincha; salen S/ 118.20 de la caja; la venta queda visible como anulada |
| CO-07 | Turno con S/ 200.00 iniciales, los cobros en efectivo de CO-02 y CO-04, un retiro de S/ 100.00 y un gasto de S/ 15.50. Se cuentan S/ 270.00 | Esperado S/ 270.90; faltan S/ 0.90 |
| CO-08 | Queda 1 wincha. Dos celulares sin internet venden una cada uno | Se conservan ambas ventas; stock −1; una alerta |
| CO-09 | Hay 10 winchas a S/ 11.00 de costo. Llegan 20 a S/ 12.50, con S/ 15.00 de flete | Costo de la compra S/ 13.25; costo promedio S/ 12.50 |
| CO-10 | Un usuario de la ferretería A pide un producto de la ferretería B por su identificador | Responde «no existe» y no revela ningún dato |
