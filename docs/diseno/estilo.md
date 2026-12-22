# Estilo visual

Estado: **aprobado por el usuario** · 2026-12-22

Diseño completo: https://claude.ai/artifact/WJhnLFzyXj4Vir7BAKgQrZ (privado del usuario). Cuatro pantallas de celular, tres de escritorio y una lámina base.

## Color

| Nombre | Valor | Uso |
| --- | --- | --- |
| Amarillo | `#FFCB2E` | Acción principal y pestaña activa |
| Degradado de total | `#FFD95A` a `#FFC21A` | Total a cobrar y ventas del día |
| Tinta | `#14161B` | Texto, menú, botón de agregar y botón sobre amarillo |
| Luz | `#FFE48C` | Brillo en la esquina superior derecha |
| Fondo | `#FFF5D2` a `#FFFFFF` | Degradado vertical de cada pantalla |
| Arena | `#FBF3D9` | Tarjeta de producto |
| Hueso | `#F6F1E2` | Filtros y campos |
| Gris | `#5C584C` | Texto secundario |
| Aviso | `#8A3B00` sobre `#FFE1C7` | Stock bajo y errores |

**El amarillo nunca se usa para texto sobre fondo claro**: su contraste es de 1.5:1. Tinta sobre amarillo da 11.9:1, y gris sobre arena, 6.4:1.

## Letra

Manrope, con cifras de ancho fijo en todos los montos.

| Uso | Celular | Escritorio | Peso |
| --- | --- | --- | --- |
| Total | 44 px | 44 px | 600 |
| Título de inicio | 34 px | 46 px | 400 |
| Sección | 19 px | 21 px | 500 |
| Nombre de producto | 14 a 15 px | 15 a 16 px | 600 |
| Detalle | 13 a 14 px | 13 a 14 px | 400 |

## Forma

- Tarjetas de 22 a 26 px de radio, paneles de 32 px, botones en forma de píldora o círculo.
- Zona táctil de 48 px; 44 px como mínimo en listas densas.
- En celular, el menú es una píldora negra abajo. En escritorio, la misma píldora va arriba.
- En la caja de escritorio, la venta en curso queda siempre visible a la derecha.

## Contenido

- Las tarjetas muestran el stock disponible; si queda poco, en color de aviso.
- Sin foto del producto se usa la ilustración de su categoría (`ilustraciones/`, dibujos propios).

## Pendiente

Tema oscuro, pantallas de compras, reportes, inventario, ingreso y panel del operador.
