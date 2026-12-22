# 002 · Acceso y separación

Nivel: A · Estado: borrador · Requerimientos: RF-201 a 205, RNF-01, RNF-06

## Objetivo

Al ingresar en la web, el servidor sabe quién es la persona, su ferretería, su rol y sus locales. Nadie ve ni toca datos de otra ferretería.

## Alcance

- **Datos mínimos:** ferretería (RUC, razón social), local (nombre), usuario, sus locales, sesión, enlace, intentos y auditoría.
- **Primera ferretería:** el operador ejecuta `api crear-ferreteria` con RUC, razón social, locales y usuario del dueño; obtiene un enlace de activación.
- **Pantallas web:** ingreso, crear contraseña, inicio (nombre, rol, locales, salir), usuarios, mi cuenta (cambiar contraseña) y actividad (auditoría, 50 por página).
- **Avisos:** un canal que por ahora solo informa que la sesión terminó.

### Permisos

Un rol por usuario. Dueño y contador alcanzan todos los locales; los demás, los asignados, mínimo uno.

| Permiso | Dueño | Administrador | Cajero | Vendedor | Almacenero | Contador |
| --- | --- | --- | --- | --- | --- | --- |
| Gestionar usuarios | sí | limitado\* | no | no | no | no |
| Ver auditoría | sí | no | no | no | no | no |
| Ver costos y márgenes (desde 006) | sí | sí | no | no | no | sí |
| Anular ventas (010) | sí | sí | no | no | no | no |
| Autorizar descuentos (010) | sí | sí | no | no | no | no |

\* Solo cajeros, vendedores y almaceneros cuyos locales sean **todos** suyos.

**Un permiso nuevo** lo agrega la spec que lo necesita y decide los seis roles. Lo no escrito está prohibido. El operador no es usuario de una ferretería ni ingresa a la web.

### Valores

| Qué | Valor |
| --- | --- |
| Usuario | 3 a 30 caracteres: `a-z`, `0-9`, punto, guion; no distingue mayúsculas. Único por ferretería, incluso entre desactivados |
| Contraseña | 10 a 128 caracteres, sin el usuario ni el RUC, y fuera de las 10,000 más comunes |
| Hash | Argon2id: 19 MiB, 2 pasadas, 1 hilo |
| Sesión | Vence a las 8 horas sin uso o a los 7 días. Los avisos no cuentan como uso |
| Intentos | 5 fallos seguidos en 15 minutos bloquean 15 minutos ese RUC y usuario; 100 fallos, la IP |
| Enlace | Un uso. Activación, 72 horas; recuperación, 24. Uno nuevo anula el anterior |

### Auditoría

Registra ingreso, salida, bloqueo de cuenta existente, enlace generado y usado, cambio de contraseña, y alta, cambio, desactivación y reactivación de usuarios. Guarda fecha del servidor, autor, acción, afectado, local y valores anterior y nuevo. Precios, anulaciones y ajustes se suman en sus specs.

## Fuera de alcance

Régimen, cajas y pantallas de locales (005) · topes y autorización de descuentos (010) · HTTPS (011) · equipos y sesión sin internet (012) · Android (013) · suscripción vencida y panel del operador (020).

## Nivel de riesgo

1. Registra mal: no; sin montos ni stock.
2. Expone: sí; es la barrera entre ferreterías.
3. No se nota: sí; una fuga no avisa.
4. Combinaciones: sí; roles, locales y sesiones.

## Criterios de aceptación

**Separación**

- **CA-1** Sin ferretería definida, `app` recibe un error, no cero filas, en cualquier tabla del negocio.
- **CA-2** Con filas de A y B en cada tabla, `app` como A lee cero filas de B, y la base rechaza crear, mover o enlazar filas hacia B. La prueba falla si una tabla no tiene ejemplos o su política es `USING (true)`.
- **CA-3** Con una sola conexión usada por A, tras éxito, error o cancelación, la siguiente consulta sin ferretería falla.
- **CA-4** Un usuario de A que envía en ruta, cuerpo o filtro un identificador de B recibe el mismo 404 y texto que con uno inexistente.
- **CA-5** `app` solo lee su propia ferretería, no crea ferreterías, y no edita, borra ni vacía las tablas inalterables: hoy la auditoría; 007 y 009 sumarán movimientos y ventas.
- **CA-6** El CI falla si el código usa el pool fuera de `TransaccionFerreteria`, salvo una lista cerrada: salud, intentos, y buscar ferretería por RUC, sesión o enlace.

**Ingreso y sesión**

- **CA-7** Al ingresar recibe una cookie nueva `HttpOnly`, `Secure`, `SameSite=Strict`; la base guarda solo su huella.
- **CA-8** RUC inexistente, usuario inexistente, usuario desactivado y contraseña errada responden el mismo 401, tras calcular un Argon2id: «Los datos de ingreso no son correctos. Revísalos o pide un enlace nuevo a tu administrador.»
- **CA-9** Tras 5 fallos, incluso la contraseña correcta recibe 429: «Demasiados intentos. Espera 15 minutos o pide un enlace nuevo.» Ocurre igual si la cuenta no existe. De 20 errados simultáneos se verifican 5. Quien ya tenía la sesión abierta sigue trabajando.
- **CA-10** Un encabezado de IP falso no evita el bloqueo.
- **CA-11** Una sesión con 8 horas sin uso o 7 días de creada recibe 401: «Tu sesión terminó. Vuelve a ingresar.» Un segundo antes, funciona.
- **CA-12** Al salir, la cookie copiada no sirve. Una escritura desde otro sitio web recibe 403.
- **CA-13** Cambiar la contraseña exige la actual (errarla cuenta como intento) y cierra las otras sesiones.

**Enlaces**

- **CA-14** Abrir el enlace no lo gasta; guardar la contraseña, sí. De dos usos simultáneos, uno funciona. Usarlo cierra las sesiones y levanta el bloqueo de la cuenta.
- **CA-15** Un enlace vencido, usado, anulado o inventado responde igual: «Este enlace ya no sirve. Pide uno nuevo.»
- **CA-16** «¿Olvidaste tu contraseña?» dice a quién pedir el enlace, sin solicitar datos.

**Usuarios y permisos**

- **CA-17** Cada ruta, llamada con cada rol, responde según la tabla (403 si no puede); el CI falla si no declara permiso.
- **CA-18** Un administrador del local 1 que gestiona a alguien del local 2 o de ambos, asigna el local 2 u otorga un rol no permitido recibe 403 y nada cambia: «No tienes permiso para esto. Pídelo al dueño.»
- **CA-19** Al desactivar a un usuario, su siguiente petición recibe 401 y sus avisos abiertos se cortan en 2 segundos. Reactivarlo exige un enlace nuevo.
- **CA-20** Un cambio de rol o locales rige desde la siguiente petición.
- **CA-21** Desactivar o cambiar de rol al único dueño activo recibe 409: «Debe quedar al menos un dueño activo.» Si dos dueños se desactivan mutuamente a la vez, solo una operación vale.
- **CA-22** Repetir un alta con el mismo identificador no duplica el usuario.
- **CA-23** Cada límite de «Valores» se prueba en su borde; el mensaje dice qué regla falta cumplir.
- **CA-24** La base rechaza toda escritura de un contador, salvo su sesión, su contraseña y su auditoría.

**Auditoría, secretos y operador**

- **CA-25** Cada acción listada se audita en la misma operación; si no se puede, no se hace.
- **CA-26** Ningún registro, auditoría ni error contiene contraseñas, cookies, enlaces, hashes ni el usuario escrito en un ingreso fallido.
- **CA-27** `api crear-ferreteria` rechaza un RUC repetido, sin 11 dígitos o con dígito verificador errado, y no deja datos a medias. Con datos válidos, el dueño activa su cuenta e ingresa.
- **CA-28** `api enlace-acceso` genera el enlace de un dueño y lo audita.

## Casos de oro que aplican

CO-10 (CA-4).

## Preguntas abiertas

La spec asume la opción **a**.

1. **¿Con qué datos ingresa cada persona?**
   - **a) RUC, usuario y contraseña, como la Clave SOL (recomendada).** El navegador recuerda el RUC; nadie necesita correo.
   - b) Correo y contraseña: cada cajero necesita un correo.
2. **¿Cómo recupera el acceso quien olvidó su contraseña?**
   - **a) Con un enlace por WhatsApp (recomendada).** Lo da el dueño o administrador; al dueño se lo das tú, tras llamarlo a su teléfono conocido. No contratas nada.
   - b) Con un correo automático: no depende de nadie; exige contratar servicio y dominio ya.
   - c) Con una contraseña temporal: simple, pero otra persona la conoce.
3. **¿El administrador puede crear usuarios?**
   - **a) Sí, solo cajeros, vendedores y almaceneros de sus locales (recomendada).**
   - b) No, solo el dueño.

## Decisiones del usuario

Ninguna todavía.
