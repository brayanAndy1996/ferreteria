# 0004 · Turnos, liberación de caja y numeración

Estado: **propuesto** · 2026-12-22

## Contexto

Una caja se abre en un solo equipo (RN-11), pero un administrador puede liberarla (RF-605). El celular perdido puede tener ventas sin enviar, ya cobradas y con número impreso (RN-12).

## Opciones de numeración

| Opción | A favor | En contra |
| --- | --- | --- |
| **A. Caja-turno-correlativo** (`C03-0042-000017`) | Dos equipos nunca comparten turno: sin choques ni huecos | Número más largo |
| B. Correlativo corrido por caja, con bloques reservados | Número corto | Huecos al liberar; límite de ventas sin internet |
| C. Número asignado al sincronizar | Sin huecos | La nota impresa sin internet no tendría número |

## Decisión

Opción A, y tres estados:

```
abierto ── cierre ──────▶ cerrado
   └── liberación ──▶ liberado ── cierre del administrador ──▶ cerrado
```

- **Abrir** pide internet un momento; bastan los datos móviles del celular. La base no admite dos turnos abiertos en una caja. Sin ninguna conexión al empezar el día no se puede abrir.
- **Cerrar** es el último hecho del turno. El servidor cierra cuando tiene todos los anteriores; hasta entonces la caja sigue ocupada.
- **Liberar** lo hace un administrador, con motivo y viendo el último contacto del equipo. El equipo anterior, al enterarse, deja de vender y entrega lo pendiente; su llave ya solo sirve para eso.

| Llega un hecho de un turno | El servidor |
| --- | --- |
| Abierto, desde su equipo | Lo aplica |
| Liberado | Lo aplica en ese turno, marcado «tardío», y avisa |
| Liberado y ya cerrado | Lo aplica en ese turno. El arqueo no cambia: la diferencia va a una regularización que el administrador revisa |
| De otro equipo, repetido con otro contenido, o posterior al cierre hecho por el propio equipo | Lo guarda retenido, no lo aplica y avisa |

## Consecuencias

- Una venta tardía mueve el stock al llegar y cuenta en el día en que ocurrió, con su marca.
- El número del comprobante electrónico será otro dato, por definir en la versión 2 (pregunta A-4).
