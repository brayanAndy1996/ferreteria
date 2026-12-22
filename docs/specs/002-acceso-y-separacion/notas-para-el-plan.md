# 002 · Notas para el plan

Las usa el arquitecto en el paso 3 y se borran cuando `plan.md` esté listo. Recogen lo que la spec no decide.

## Contradicciones por resolver en un ADR nuevo (0011)

- **Buscar antes de conocer la ferretería.** El ingreso busca por RUC, sesión o enlace, pero con RLS forzado y `migrador` sin BYPASSRLS una función normal fallaría. Hace falta una política o función específica que no permita enumerar ni leer de más.
- **Comandos del operador.** El ADR 0001 dice que el usuario `operador` solo lee, pero `api crear-ferreteria` y `api enlace-acceso` escriben. Propuesta: usan `migrador`.
- **Contador.** Su transacción es de solo lectura, pero debe guardar su sesión, su contraseña y su auditoría (CA-24).
- **Intentos de ingreso.** Es una tabla sin ferretería: se suma a la lista explícita del ADR 0001 y a la de `apps/api/tests/servidor/esquema.rs`.

Hay que probarlo en PostgreSQL 18 con el usuario `app`: ajuste vacío en una conexión reutilizada, escalada con `SET ROLE` o `search_path`, y 20 intentos simultáneos.

## Lo que el plan debe fijar

- Tablas con claves, políticas y permisos; todas pasan la prueba del esquema.
- La forma pública de `TransaccionFerreteria` y de la comprobación de permiso y local, para que olvidarlas falle solo (CA-6, CA-17).
- Reloj inyectable: CA-11 pide probar «un segundo antes».
- Rutas con permiso, códigos y mensajes, y un formato único de error.
- IP confiable detrás de Caddy (CA-10), peticiones desde otros sitios (CA-12) y cookie `Secure` en `http://localhost`.
- Canal de avisos y corte en 2 segundos (CA-19).
- Origen, licencia e inclusión de las 10,000 contraseñas más comunes.
- Pantallas y sus estados. El ingreso no está en `docs/diseno/estilo.md`: mostrar capturas al usuario antes de cerrar.
- Mutantes y cobertura en el CI, y las reglas que piden CA-5 y CA-6.

## Pendiente para otra spec

- **005:** HU-01 dice que el dueño registra su ferretería; el documento 01, que lo hace el operador. Lo decide el usuario.
