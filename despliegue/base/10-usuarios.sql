-- Corre una sola vez, al crear la base (docker-entrypoint-initdb.d), como superusuario.
-- Local y VPS usan este mismo archivo; las claves llegan por variables de entorno.
-- Es SQL y no un guion de consola para que no dependa de fines de línea ni permisos.
\getenv clave_migrador CLAVE_MIGRADOR
\getenv clave_app CLAVE_APP
\getenv clave_operador CLAVE_OPERADOR

-- Sin las tres claves no se crea nada a medias: la primera orden que la use falla.
\if :{?clave_migrador}
\else
  \warn 'Falta CLAVE_MIGRADOR'
  SELECT falta_clave_migrador;
\endif
\if :{?clave_app}
\else
  \warn 'Falta CLAVE_APP'
  SELECT falta_clave_app;
\endif
\if :{?clave_operador}
\else
  \warn 'Falta CLAVE_OPERADOR'
  SELECT falta_clave_operador;
\endif

CREATE ROLE migrador LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS
  PASSWORD :'clave_migrador';
CREATE ROLE app LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS
  PASSWORD :'clave_app';
CREATE ROLE operador LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS
  PASSWORD :'clave_operador';

ALTER DATABASE :"DBNAME" OWNER TO migrador;
