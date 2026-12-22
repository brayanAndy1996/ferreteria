-- # ruleid: rls-desactivado
ALTER TABLE venta DISABLE ROW LEVEL SECURITY;
-- # ruleid: rls-desactivado
alter table venta no force row level security;
-- # ruleid: usuario-con-privilegios
ALTER ROLE app BYPASSRLS;
-- # ruleid: usuario-con-privilegios
CREATE ROLE otro LOGIN SUPERUSER;
-- # ok: usuario-con-privilegios
CREATE ROLE app LOGIN NOSUPERUSER NOBYPASSRLS;
-- # ok: rls-desactivado
ALTER TABLE venta ENABLE ROW LEVEL SECURITY;
-- # ok: rls-desactivado
ALTER TABLE venta FORCE ROW LEVEL SECURITY;
-- # ok: rls-desactivado
-- Nunca se usa DISABLE ROW LEVEL SECURITY.
