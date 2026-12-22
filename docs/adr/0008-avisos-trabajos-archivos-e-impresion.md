# 0008 · Avisos al instante, trabajos, archivos e impresión

Estado: **propuesto** · 2026-12-22

## Contexto

Cuatro necesidades menores que podrían sumar cuatro servicios. Se resuelven dentro del mismo servidor.

## Opciones y decisión

| Tema | Opciones | Decisión |
| --- | --- | --- |
| Avisos al instante: celular lector, autorizaciones, sesión cerrada | Consultar cada segundo · canal de dos sentidos (WebSocket) · **canal de un sentido (SSE)** | SSE. El celular envía cada código con una petición normal; el servidor lo pasa a la pantalla de la caja, que lo trata como un lector USB |
| Trabajos: importar Excel, exportar, avisos diarios | Librería apalis · servicio de colas · **tabla de trabajos en PostgreSQL** | Tabla propia, atendida por el mismo servidor. Cada trabajo corre dentro de su ferretería |
| Archivos y fotos | Almacenamiento externo · **disco del VPS** | Disco, con object_store. Las fotos se validan, se achican y se vuelven a codificar. Se sirven con permiso |
| Nota de venta en la web | Programa instalado en la PC · envío directo por USB · **impresión del navegador** | El navegador, con una página del ancho del ticket |
| Nota de venta en Android | — | El núcleo arma el ticket con escpos y lo envía por Bluetooth |
| PDF de cotizaciones | Typst dentro del servidor · **Typst como programa aparte** | Programa aparte: no alarga la compilación |

- El celular se vincula con un QR de un solo uso que vence en dos minutos.
- Excel: límites de tamaño y filas, sin macros; al exportar, ningún texto se escribe como fórmula.

## Consecuencias

- Todo supone un solo proceso servidor. Con dos, los avisos pasarían por PostgreSQL.
- En la web puede aparecer el cuadro de impresión en cada nota, salvo que Chrome se configure para imprimir directo.
- La web abierta en un celular no imprime por Bluetooth: para eso está la app.
- Si la versión 2 pide más de los trabajos, se reevalúa apalis.
