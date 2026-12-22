# 0009 · Despliegue, respaldos y entorno local

Estado: **aprobado** · 2026-12-22

## Contexto

Un VPS, una persona que lo mantiene, y una PC con Windows para probar (RNF-05, RNF-07).

## Opciones de respaldo

| Opción | Pérdida máxima | En contra |
| --- | --- | --- |
| **A. Copia diaria completa, cifrada, a otro proveedor** | 24 horas | Se pierde el día de ventas hechas en la web |
| B. Archivado continuo de PostgreSQL | Minutos | Más que configurar y vigilar |
| C. Instantáneas del proveedor del VPS | 24 horas | No salen del proveedor |

## Decisión

- **Cuatro contenedores**: Caddy (HTTPS y archivos de la web), servidor, PostgreSQL 18 y respaldo.
- **Imágenes** construidas en el CI y guardadas en el registro de GitHub. El VPS no compila.
- **Desplegar** es un guion: respalda, baja la imagen, migra, levanta y comprueba `/salud`. Si falla, vuelve a la imagen anterior.
- **Migraciones**: SQL solo hacia adelante, con el usuario `migrador`, dueño de la base. Los tres usuarios se crean con su clave al iniciar PostgreSQL; el superusuario no se usa después. La migración 0001 los crea solo si faltan, para que las pruebas partan de una base vacía. Primero se agrega y después se quita, para que la versión anterior siga funcionando.
- **Respaldo**: opción A para el piloto, con restic: base y archivos. El usuario guarda la clave también fuera del VPS. Un guion restaura la última copia en una base temporal y la verifica, cada mes.
- **Observabilidad**: registros en JSON con rotación, `/salud`, un monitor externo que avisa si el sitio cae o el respaldo no reportó, y en el panel del operador, los trabajos fallidos y los hechos retenidos.
- **Windows**: Docker Desktop y un solo comando levantan todo. El APK lo construye el CI.

## Consecuencias

- Antes de vender a más ferreterías conviene pasar a la opción B.
- Hacen falta tres cuentas externas: almacenamiento de respaldos, monitor y envío de correos (recuperar acceso, avisos de vencimiento).
- Tamaño inicial sugerido: 2 núcleos, 4 GB de memoria y 80 GB de disco.
