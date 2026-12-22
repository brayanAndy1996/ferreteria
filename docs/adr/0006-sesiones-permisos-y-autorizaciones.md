# 0006 · Sesiones, permisos y autorizaciones

Estado: **propuesto** · 2026-12-22

## Contexto

Al desactivar a un usuario, sus sesiones se cierran de inmediato (RF-204). Un administrador autoriza un descuento sin dar su contraseña (HU-08, RN-13).

## Opciones de sesión

| Opción | A favor | En contra |
| --- | --- | --- |
| **A. Sesión guardada en PostgreSQL y revisada en cada petición** | Borrarla la cierra al instante; una sola pieza | Una lectura más por petición |
| B. Token firmado de corta vida, con renovación | Sin lectura | El cierre tarda minutos; más partes |
| C. Token firmado de larga vida | Simple | No se puede cerrar |

## Opciones de autorización

| Opción | A favor | En contra |
| --- | --- | --- |
| **A. Quien autoriza aprueba desde su propio equipo** | Ningún secreto viaja; ve qué aprueba | Ambos necesitan internet |
| B. Escribe su clave en el equipo del cajero | Funciona con un solo equipo | La clave se puede ver y repetir |

## Decisión

- Sesión A. En la web viaja en una cookie que el código no puede leer; en la app, en el almacén seguro de Android. Los avisos abiertos de ese usuario se cortan al desactivarlo.
- Un celular sin internet se entera al reconectarse: entrega sus ventas, observadas si son posteriores a la desactivación, y se bloquea.
- Los permisos son una lista en `dominio` y cada ruta declara el suyo. Para operar un local hay que pasar por la comprobación de que el usuario trabaja ahí.
- Autorización A: el cajero crea una solicitud atada a esa venta y a ese descuento. Vale cinco minutos y una sola vez. Si la venta cambia, se anula.
- Intentos de ingreso limitados por cuenta. Contraseñas con Argon2id.

## Consecuencias

- Sin internet no se supera el tope de descuento.
