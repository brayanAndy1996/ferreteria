# 0003 · Venta sin internet y sincronización

Estado: **propuesto** · 2026-12-22

## Contexto

El celular vende un día entero sin internet (RF-515, RNF-04). Al reconectarse nada se pierde ni se duplica, aunque haya reenvíos, cortes, relojes mal puestos o apps antiguas.

## Opciones

| Opción | A favor | En contra |
| --- | --- | --- |
| **A. Cola de hechos**: cada venta es un hecho que no cambia; el servidor lo guarda y luego lo aplica | Repetir es inofensivo; se puede simular | El servidor acepta ventas ya cobradas |
| B. Copiar tablas en ambos sentidos y resolver conflictos | Genérico | Conflictos sobre dinero y stock; otra pieza |

## Decisión

Opción A.

- **Identificador**: UUID versión 7 creado por el cliente. El mismo no se aplica dos veces.
- **Orden**: cada hecho lleva la secuencia de su turno. El servidor guarda todo en un buzón, aplica en orden y responde hasta dónde tiene. El celular reenvía lo que falte y conserva 30 días lo enviado.
- **Hecho consumado**: una venta cobrada nunca se rechaza. Si algo no cuadra, se aplica y queda observada.
- **Hora**: la del equipo, corregida con el desfase del último contacto. El servidor la acota entre la apertura del turno y la recepción, y guarda ambas.
- **Catálogo**: cada cambio recibe un número de versión por ferretería; el celular pide «desde la N». Nada se borra: se desactiva.
- **Versiones**: una app antigua no abre turno, pero siempre puede entregar.
- **Identidad**: una llave del equipo, guardada fuera de SQLite, autoriza la entrega; una base copiada no sirve en otro celular. Sin internet, la app se desbloquea con la contraseña del cajero del turno. Límite propuesto: 72 horas sin contacto.
- **Sin internet** se vende, se cobra, se imprime, se registran ingresos, gastos y retiros, y se anota el cierre. Lo demás pide conexión.

## Consecuencias

- El stock del celular es el del último contacto; el bloqueo de RN-08 usa ese dato.
- Las ventas del celular se recuperan aunque el servidor se restaure de un respaldo.
