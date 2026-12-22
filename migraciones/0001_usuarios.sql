-- Usuarios de base (ADR 0001). Sin clave: cada despliegue pone la suya.
--   migrador: dueño de las tablas. app: el servidor. operador: el panel.
--
-- Los usuarios son de todo el servidor de PostgreSQL y esta migración corre una vez
-- por base, a veces a la vez: si otra base crea el usuario primero, se sigue de largo.
DO $$
DECLARE
  usuario text;
BEGIN
  FOREACH usuario IN ARRAY ARRAY['migrador', 'app', 'operador'] LOOP
    BEGIN
      IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = usuario) THEN
        EXECUTE format(
          'CREATE ROLE %I LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS',
          usuario
        );
      END IF;
    EXCEPTION
      WHEN duplicate_object OR unique_violation THEN NULL;
    END;
  END LOOP;
END
$$;

REVOKE CREATE ON SCHEMA public FROM PUBLIC;
-- El dueño de las tablas sí necesita crear en el esquema.
GRANT USAGE, CREATE ON SCHEMA public TO migrador;
