# 0001 · Separación entre ferreterías

Estado: **propuesto** · 2026-12-22

## Contexto

Ninguna ferretería puede ver ni tocar datos de otra (RNF-01, CO-10). Los agentes escribirán cientos de consultas: no basta con pedirles que no olviden el filtro.

## Opciones

| Opción | A favor | En contra |
| --- | --- | --- |
| A. Columna de ferretería y filtro escrito en cada consulta | Lo más simple | Un olvido lo expone todo y nada lo detiene |
| **B. Columna, seguridad por filas (RLS) y relaciones que incluyen la ferretería** | La base rechaza el error aunque el código lo olvide. Una sola base que migrar y respaldar | Las pruebas deben usar un usuario sin privilegios |
| C. Un esquema o una base por ferretería | Separación física | Cientos de migraciones y respaldos para una sola persona |

## Decisión

Opción B.

- Toda tabla de una ferretería lleva `ferreteria_id` y su clave es `(ferreteria_id, id)`. Toda relación incluye `ferreteria_id`: no se puede enlazar una fila ajena.
- RLS activado y forzado. Sin ferretería definida, la consulta **falla**; no devuelve todo.
- El servidor solo consigue una conexión mediante `TransaccionFerreteria`, que fija la ferretería para esa transacción y nada más. Una conexión reutilizada no conserva la anterior.
- Tres usuarios de base: `migrador`, dueño de las tablas; `app`, sin privilegios y sin permiso de editar o borrar ventas y movimientos (RN-10); y `operador`, para el panel, que solo lee ferreterías, planes, pagos y conteos de uso, nunca ventas ni productos.
- Con la suscripción vencida, y para el contador, la transacción es de solo lectura (RN-17). La entrega de ventas ya hechas en un celular se recibe igual.
- El ingreso ocurre antes de conocer la ferretería: usa unas pocas funciones de base, listadas y atacadas por el adversario.

## Consecuencias

- Lo ajeno responde «no existe», igual que lo inexistente.
- Las pruebas se conectan como `app`: un superusuario se salta el RLS.
- Las tablas sin ferretería (ferreterías, planes, pagos, operadores) van en una lista explícita.
