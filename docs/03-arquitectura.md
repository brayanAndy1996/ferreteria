# 03 · Arquitectura

Estado: **borrador, espera la puerta 2** · 2026-12-22

## 1. Riesgo del dominio

Preguntas de la metodología adaptadas a ferreterías:

1. **Registra mal**: ¿un error deja guardado un cobro, vuelto, saldo, costo, stock o documento incorrecto?
2. **Expone**: ¿un error deja ver o cambiar datos de otra ferretería, o entrar sin permiso?
3. **No se nota**: ¿el cajero o el dueño tardaría en darse cuenta?
4. **Muchas combinaciones**: ¿mezcla presentaciones, listas de precios, medios de pago, equipos sin internet o usuarios a la vez?

| Módulo | Requerimientos | 1 | 2 | 3 | 4 | Nivel |
| --- | --- | --- | --- | --- | --- | --- |
| Acceso y separación entre ferreterías | RF-201 a 205, RNF-01 | no | sí | sí | sí | **A** |
| Cálculo: presentaciones, precios, totales, redondeo, costo y saldos | RF-302, 303, 305, 505, 506, 703 | sí | no | sí | sí | **A** |
| Inventario y traslados | RF-401 a 408 | sí | no | sí | sí | **A** |
| Ventas, anulaciones y devoluciones | RF-501, 504, 507 a 511, 513, 514 | sí | no | sí | sí | **A** |
| Caja y arqueo | RF-601 a 606 | sí | no | sí | sí | **A** |
| Venta sin internet y sincronización | RF-515, 516, RN-12 | sí | no | sí | sí | **A** |
| Facturación electrónica (versión 2) | RF-901 a 911 | sí | sí | sí | sí | **A** |
| Compras y deudas con proveedores | RF-702, 704 a 706 | * | no | sí | sí | **B** |
| Importación desde Excel y precios en bloque | RF-307, 308 | * | no | sí | sí | **B** |
| Reportes y exportaciones | RF-108, 801 a 805 | no | * | sí | sí | **B** |
| Planes y suscripciones | RF-104 a 107 | no | no | sí | sí | **B** |
| Catálogo, proveedores y etiquetas | RF-301, 304, 306, 309 a 311, 701 | no | no | sí | no | **C** |
| Registro de ferreterías, locales y cajas | RF-101 a 103 | no | no | sí | no | **C** |
| Celular como lector | RF-502, 503 | no | * | no | sí | **C** |
| Impresión de la nota de venta | RF-512 | no | no | no | sí | **C** |
| Configuración, textos, montaje | — | no | no | no | no | **D** |

\* El riesgo existe, pero lo cubre un módulo A. **Todo cálculo que queda registrado vive en el módulo de cálculo, y toda consulta pasa por la separación entre ferreterías.** Si una spec B o C rompe esa regla, sube a A.

El catálogo de ataques está en `docs/specs/ATAQUES.md`.

## 2. Vista general

Un solo servidor atiende a todas las ferreterías. Es la única autoridad: lo que no llegó al servidor todavía no cuenta para stock, caja ni reportes.

```mermaid
flowchart LR
  subgraph F[Ferretería]
    W[Web · React]
    A[App Android · Flutter<br/>núcleo Rust + SQLite]
    T[Ticketera]
  end
  subgraph V[VPS · Docker Compose]
    C[Caddy · HTTPS]
    S[Servidor Rust<br/>API + trabajos]
    P[(PostgreSQL 18)]
    D[(Archivos)]
    R[Respaldo]
  end
  W -->|pide y muestra| C --> S --> P
  S --> D
  A -->|envía ventas, baja catálogo| C
  S -.->|avisos al instante| W
  W -->|impresión del navegador| T
  A -->|Bluetooth| T
  P --> R -->|copia diaria cifrada| X[(Almacenamiento externo)]
```

| Pieza | Qué hace | Qué no hace |
| --- | --- | --- |
| Servidor | Guarda, valida y calcula todo lo que queda registrado | No confía en totales que le envían |
| Web | Muestra y pide | No calcula montos ni trabaja sin internet |
| App Android | Pantallas en Flutter. Su núcleo en Rust calcula con las mismas reglas del servidor, guarda en SQLite y envía cuando hay internet | Flutter no calcula ni llama al servidor por su cuenta |
| PostgreSQL | Una base para todas. Cada fila lleva su ferretería y la base impide leer o enlazar filas ajenas | No guarda decimales flotantes |

Las diez decisiones están en `docs/adr/`:

| ADR | Decisión |
| --- | --- |
| 0001 | Cada ferretería se separa dentro de PostgreSQL con seguridad por filas |
| 0002 | Dinero, costos y cantidades son números enteros en su unidad mínima |
| 0003 | La venta sin internet viaja como una cola de hechos que el servidor nunca descarta |
| 0004 | Turnos, liberación de caja, ventas tardías y numeración |
| 0005 | En la web, los totales los calcula el servidor |
| 0006 | Sesiones guardadas en la base, permisos por tipo y descuentos autorizados desde el equipo de quien autoriza |
| 0007 | Un contrato escrito en Rust del que se generan los clientes |
| 0008 | Avisos al instante, trabajos, archivos e impresión |
| 0009 | Despliegue, migraciones, respaldos y entorno en Windows |
| 0010 | Reglas automáticas y CI |

## 3. Carpetas

```
apps/
  api/                  servidor
    src/plataforma/     base de datos, sesiones, reloj, trabajos, avisos, archivos
    src/<área>/         acceso, ferreterias, catalogo, inventario, ventas, caja,
                        compras, reportes, sincronizacion, operador
    tests/              pruebas
    openapi.json        contrato generado
  web/                  React
    src/api/generado/   cliente generado
  movil_caja/           Flutter
    lib/                pantallas
    rust/               puente generado hacia nucleo_app
crates/
  dominio/              reglas puras: dinero, cantidades, totales, redondeo, IGV,
                        costo, permisos y texto de búsqueda
  contratos/            mensajes entre servidor, web y celular
  nucleo_app/           celular: SQLite, cola de envío, búsqueda y ticket
  facturacion/          se crea en la versión 2
migraciones/            SQL de PostgreSQL, solo hacia adelante
reglas/                 reglas de semgrep y comprobaciones propias
despliegue/local/       Compose para la PC con Windows
despliegue/vps/         Compose, Caddy, respaldo y restauración
docs/   .github/workflows/
```

Límites:

- `dominio` no lee ni escribe nada: ni red, ni base, ni reloj, ni archivos. Por eso se prueba en segundos y es el mismo en el servidor y en el celular.
- Un área del servidor usa de otra solo sus funciones públicas. Su SQL vive en su propia carpeta.
- La web y Flutter no contienen reglas del negocio.
- Lo generado (`openapi.json`, `generado/`, el puente) no se edita a mano.
- Cada rol escribe en lo suyo: backend en `apps/api/src` y `crates/`; frontend en `apps/web`; móvil en `apps/movil_caja/lib`; devops en `despliegue/`, `reglas/` y `.github/`; tester en `tests/`.
- Respecto de lo conversado se agrega `reglas/` y `facturacion/` se pospone, para no mantener una carpeta vacía.

## 4. Recorrido de una venta

**Con internet, en la web**

1. El cajero abre su turno. La base no admite dos turnos abiertos en la misma caja.
2. Cada producto que agrega va al servidor, que guarda la venta en curso y la devuelve con sus totales. La web solo los muestra.
3. Al cobrar, la web envía los pagos, el total que vio el cajero y un identificador creado por ella.
4. El servidor, en una sola operación, comprueba que el turno siga abierto en ese equipo, recalcula, y guarda la venta, sus pagos, la salida de stock, el ingreso a caja y el registro de auditoría. Si el total cambió, no cobra y avisa. Si la petición se repite, devuelve la misma venta.
5. El navegador imprime la nota.

**Sin internet, en el celular**

1. El turno se abrió con internet. El celular recibió su número de turno; ya tenía la llave que identifica al equipo.
2. El núcleo en Rust calcula la venta, le pone número (caja-turno-correlativo) y la guarda en SQLite junto con un hecho por enviar, numerado en orden. La ticketera imprime.
3. Al volver el internet, el celular envía los hechos en orden, firmados con la llave del equipo.
4. El servidor **primero guarda** cada hecho tal como llegó y **después lo aplica**. Un hecho repetido no se aplica dos veces. Lo que no cuadra (usuario ya desactivado, total distinto, descuento sobre el tope) se aplica y queda **observado** para el administrador. Si el stock queda negativo, se alerta (CO-08). Lo que no se puede aplicar queda **retenido** y visible. Nada se descarta.
5. El celular marca como enviado solo lo que el servidor confirmó, y muestra lo pendiente (RF-516).

Con internet, el celular sigue el mismo camino y envía de inmediato.

**Qué se guarda y cómo cambia**

- La venta en curso vive en su propia tabla y se puede editar. Al cobrar se crea la venta definitiva, con el mismo identificador, que ya no cambia.
- Anular, devolver, observar o regularizar **agrega** un registro enlazado a la venta; no la modifica.
- Cada movimiento de stock actualiza, en la misma operación, un saldo por producto y local. Esa fila se bloquea mientras tanto, así dos ventas simultáneas del último producto se atienden una tras otra.

**Si se libera la caja** (RF-605), el turno pasa a «liberado» y la caja puede abrirse en otro equipo con un turno nuevo. Las ventas que el celular anterior envíe después entran siempre en su turno original, nunca en el nuevo. Si ese turno ya se cerró, su arqueo no cambia: la diferencia se anota como regularización para el administrador. El detalle está en el ADR 0004.

## 5. Tecnologías

| Para | Tecnología y versión | Motivo |
| --- | --- | --- |
| Servidor y núcleo | Rust 1.100.1, axum 0.8.9, tokio 1.55.0 | Decidido. Lo más usado en Rust; axum ya trae los avisos al instante |
| Base | PostgreSQL 18 | Seguridad por filas; una versión detrás de la más nueva |
| Consultas y migraciones | sqlx 0.9.1 y sqlx-cli 0.9.1 | El compilador revisa cada consulta contra el esquema |
| Contrato | utoipa 6.0.0, utoipa-axum 0.3.0 | La ruta y su descripción se registran juntas |
| Web | React 19.3.1, Vite 8.4.5, TanStack Query 5.108.9 | Decidido |
| Lenguaje de la web | **TypeScript 6.0.3**, no 7.1.2 | typescript-eslint 8.77.0 solo admite versiones menores que 6.1 |
| Cliente de la web | orval 8.55.0 | Genera funciones y datos simulados; no depende de la versión de TypeScript |
| Reglas de la web | ESLint 10.17.0, typescript-eslint 8.77.0 | Reglas propias sobre montos y llamadas |
| App | Flutter 3.50.4, flutter_rust_bridge 2.13.0 | Decidido. El puente se genera |
| Base del celular | SQLite 3.54 con **rusqlite 0.43.0**, no 0.44 | Incluye búsqueda de texto (FTS5). La 0.44 choca con sqlx 0.9.1 en el mismo proyecto: ambas enlazan SQLite. Se actualizan juntas |
| Búsqueda | `pg_trgm` en PostgreSQL y FTS5 en SQLite | Ambos buscan sobre el mismo texto sin tildes que prepara `dominio` |
| Cámara y ticketera | mobile_scanner 7.5.1, print_bluetooth_thermal 1.2.5, escpos 0.20.2 | Lector, Bluetooth y formato del ticket |
| Contraseñas | argon2 0.6.0 | Estándar actual |
| Archivos | object_store 0.14.3, en disco | Permite pasar a almacenamiento externo sin cambiar código |
| Excel | calamine 0.40.0, rust_xlsxwriter 0.107.0 | Leer y escribir sin ejecutar fórmulas |
| PDF | Typst 0.15.1, como programa aparte | No alarga la compilación del servidor |
| Pruebas | cargo-nextest 0.9.154, proptest 1.12.0, insta 1.49.0, Vitest 5.1.2, Playwright 1.66.1 | Rápidas y filtrables por paquete |
| Calidad | cargo-llvm-cov 0.9.4, cargo-mutants 27.1.0, cargo-deny 0.22.3, semgrep 1.190.0, gitleaks | Cobertura, mutantes, licencias, reglas y secretos |
| Despliegue | Docker Compose, Caddy, restic | Versiones por fijar en la spec 001 |

**No se usan**, aunque se conversaron: rust_decimal (el dinero va en enteros), apalis (basta una tabla de trabajos), testcontainers (sqlx crea una base por prueba), uniffi y WebAssembly.

**Qué tan apta para agentes es la combinación**

| Criterio | Cómo queda |
| --- | --- |
| Compilador estricto | Fuerte: Rust, SQL revisado al compilar, TypeScript estricto |
| Popular y estable | axum, sqlx, React y Flutter, sí. El puente con Flutter y utoipa-axum son menos conocidos: van primero en las pruebas de riesgo |
| Generadores | Migraciones, contrato, cliente web y puente se generan |
| Pruebas rápidas y filtrables | Sí en `dominio`; el servidor compila lento (ADR 0010) |
| Límites por carpeta | Sí: cada rol tiene las suyas |
| Lint y mutantes | clippy, semgrep, ESLint y cargo-mutants |
| Terceros detrás de un puerto simulado | Correo, archivos, PDF e impresora; SUNAT en la versión 2 |

## 6. Convenciones críticas

| Convención | Qué la comprueba | Dónde falla |
| --- | --- | --- |
| Ninguna consulta corre sin ferretería | La base exige la ferretería en cada tabla; el servidor solo puede abrir una conexión a través de `TransaccionFerreteria`; clippy prohíbe usar el pool directo | Compilación y CI 1 |
| Ninguna fila se enlaza con otra ferretería | Toda relación incluye la ferretería. Una prueba recorre el esquema y falla si una tabla no cumple | CI 1 |
| El dinero nunca es flotante | Tipos `Soles`, `Cantidad` y `CostoUnitario`; clippy y semgrep prohíben `f32` y `f64` en los paquetes críticos; la prueba del esquema prohíbe columnas decimales | Compilación y CI 1 |
| Solo `dominio` calcula | `dominio` no puede depender de red ni base; ESLint y una regla de Dart prohíben operar con montos en los clientes | CI 1 |
| El saldo de stock es igual a la suma de sus movimientos | Prueba con operaciones simultáneas al azar, y una revisión diaria que avisa al operador | CI 2 y producción |
| Ventas y movimientos no se editan ni se borran | El usuario de base del servidor no tiene permiso para hacerlo | CI 1 |
| Todo lo que registra lleva un identificador creado por el cliente | Prueba sobre el contrato y restricción de unicidad | CI 1 |
| Toda ruta declara su permiso | Prueba que recorre el contrato y falla si falta | CI 1 |
| La web no inventa rutas | Cliente generado; ESLint prohíbe llamar a la red por fuera de él | Compilación |
| La hora sale de un solo reloj, y el día comercial (hora de Lima), de una sola función | clippy prohíbe pedir la hora del sistema fuera de `plataforma` | CI 1 |
| Ningún secreto en código ni registros | gitleaks; tipo `Secreto` que no se puede imprimir; semgrep sobre los registros | CI 1 |
| Sin `unsafe`, `unwrap` ni `panic` en producción | Lints del workspace | CI 1 |
| Quien implementa no toca pruebas | Hook por rol | Al instante |

## 7. Riesgos y la prueba que los despeja

Son pruebas cortas, dentro de la spec 001 o justo después de ella, antes de construir pantallas.

| Riesgo | Prueba corta |
| --- | --- |
| El núcleo en Rust con Flutter no rinde en un Android de gama baja, o no compila en el CI | App mínima que busca entre 10,000 productos en un celular barato: menos de 300 ms |
| El protocolo sin internet pierde o duplica una venta | Simulación con proptest de reenvíos, desorden, cortes y liberación de caja, sin pantallas |
| La web se siente lenta porque cada producto va al servidor | Medir desde Lima una venta de 30 líneas: cada respuesta en menos de 200 ms. Decide la región del VPS |
| La separación por filas deja un hueco o frena la venta | Una consulta sin ferretería falla y una conexión reutilizada no conserva la ferretería anterior; una venta completa tarda menos de 1 s |
| La ticketera del piloto no imprime bien | 20 notas seguidas desde Chrome y desde Android, con tildes y ñ |
| El CI de Rust no cabe en 8 minutos | Medirlo con el esqueleto y las dependencias reales |
| TypeScript 6, orval y ESLint no encajan | Generar el cliente de una ruta y pasar las reglas |
| Un respaldo que no restaura | Restaurar la copia en la PC con Windows antes del piloto |

**Ya comprobado el 2026-12-22**, con programas de prueba fuera del repositorio:

- sqlx 0.9.1 y rusqlite 0.43.0 conviven en el mismo proyecto; con rusqlite 0.44.0, no.
- SQLite busca sin tildes entre 10,000 productos en menos de 1 ms en un servidor. Falta medirlo en un celular barato.
- clippy rechaza `f64`, las operaciones con flotantes y la hora del sistema con la configuración propuesta.

## 8. Correcciones propuestas a lo aprobado

Se aplican a los documentos 01 y 02 si se aprueba la puerta 2.

| Regla | Hoy | Propuesta |
| --- | --- | --- |
| RN-05 | El IGV se obtiene del total | Se obtiene de las líneas gravadas; hay productos exonerados o inafectos (RF-310) |
| RN-06 | Costo promedio ponderado | Un solo costo por producto en toda la ferretería. Si no hay stock o es negativo, el costo pasa a ser el de la compra |
| RN-08 | Venta sin stock con alerta o bloqueo | Sin internet se usa el último stock conocido |
| RN-12 | Numeración propia de cada caja | El número incluye caja, turno y correlativo: `C03-0042-000017` |
| RN-13 | Otro usuario autoriza el descuento | La autorización pide internet |
| RN-17 | Suscripción vencida: solo lectura | Las ventas ya hechas en un celular se reciben igual |
| RF-204 | Desactivar cierra las sesiones de inmediato | En un celular sin internet, al reconectarse; como máximo opera 72 horas sin contacto |
| RF-601 | Abrir caja desde la web o la app | Abrir pide internet un momento; bastan los datos móviles |

Para el asesor se agrega la pregunta **A-7**: qué exige la ley de datos personales si el servidor está fuera del Perú.
