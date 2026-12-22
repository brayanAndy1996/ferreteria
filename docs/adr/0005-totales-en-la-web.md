# 0005 · Dónde se calculan los totales

Estado: **propuesto** · 2026-12-22

## Contexto

El total que ve el cajero debe ser el que se registra. La web solo vende con internet; el celular, también sin él.

## Opciones para la web

| Opción | A favor | En contra |
| --- | --- | --- |
| **A. El servidor guarda la venta en curso y la devuelve calculada** | Un solo cálculo. Sirve además para las ventas en espera y para que un vendedor arme y un cajero cobre | Cada cambio espera al servidor |
| B. `dominio` compilado a WebAssembly en el navegador | Respuesta instantánea | Otra compilación; el navegador puede tener una versión vieja |
| C. Repetir las reglas en TypeScript | — | Dos cálculos terminan por diferir |

## Decisión

- **Web**: opción A. Cada cambio de la venta va al servidor, que responde con líneas, descuentos, redondeo, total y vuelto. La web no opera con montos.
- **Al cobrar**, la web envía el total que vio. Si el servidor obtiene otro, por ejemplo porque cambió un precio mientras la venta esperaba, no cobra y muestra el nuevo.
- **Celular**: su núcleo usa el mismo `dominio`, con o sin internet. El servidor vuelve a calcular al recibir; si difiere, la venta queda observada (ADR 0003).

## Consecuencias

- La rapidez de la caja web depende de la red: hay que medirla desde Lima antes de elegir la región del VPS.
- Si resultara lenta, la opción B queda disponible sin rehacer nada, porque `dominio` no depende de red ni base.
- La venta en curso está en una tabla editable; al cobrar se crea la venta definitiva con el mismo identificador. Cobrar dos veces devuelve la misma.
