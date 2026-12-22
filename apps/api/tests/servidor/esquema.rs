//! CA-5 (ADR 0001 y 0002): revisa el catálogo de PostgreSQL de una base migrada.
//! Las tablas malas se crean aquí, nunca en las migraciones.

use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool};

/// Tablas que no pertenecen a una ferretería (ADR 0001). Agregar una es una decisión visible.
const SIN_FERRETERIA: [&str; 0] = [];

const USUARIOS_SIN_PRIVILEGIOS: [&str; 2] = ["app", "operador"];

/// Relaciones de `public` que se revisan; `$1` son las que no tienen ferretería.
const RELACIONES: &str = "
    WITH RECURSIVE relacion AS (
        SELECT c.oid, c.relname::text AS nombre, c.relkind::text AS clase,
               c.relrowsecurity, c.relforcerowsecurity, c.reloptions
        FROM pg_class c
        WHERE c.relnamespace = 'public'::regnamespace
          AND c.relkind IN ('r', 'p', 'v', 'm', 'f')
          AND c.relname <> '_sqlx_migrations'
    )";

// Las particiones entran como tablas: consultadas directamente no heredan el RLS del padre.
const DE_TABLAS: &str = "
    , tabla AS (
        SELECT r.*, a.attnum, a.attnotnull
        FROM relacion r
        LEFT JOIN pg_attribute a
          ON a.attrelid = r.oid AND a.attname = 'ferreteria_id' AND NOT a.attisdropped
        WHERE r.clase IN ('r', 'p') AND r.nombre <> ALL($1)
    )
    SELECT format('tabla %s: %s', t.nombre, f.motivo)
    FROM tabla t
    CROSS JOIN LATERAL (VALUES
        (t.attnum IS NULL, 'no tiene ferreteria_id'),
        (NOT t.attnotnull, 'ferreteria_id admite nulos'),
        (t.attnum IS NOT NULL AND NOT EXISTS (
            SELECT FROM pg_index i
            WHERE i.indrelid = t.oid AND i.indisprimary AND i.indkey[0] = t.attnum
        ), 'ferreteria_id no es la primera columna de la clave primaria'),
        (NOT t.relrowsecurity, 'no tiene RLS activado'),
        (NOT t.relforcerowsecurity, 'no tiene RLS forzado'),
        (NOT EXISTS (SELECT FROM pg_policy p WHERE p.polrelid = t.oid),
         'no tiene ninguna política')
    ) AS f(falla, motivo)
    WHERE f.falla";

// `conparentid = 0`: las copias que PostgreSQL crea por partición repetirían la falta.
const DE_RELACIONES: &str = "
    , con_ferreteria AS (
        SELECT r.oid, r.nombre FROM relacion r
        WHERE r.nombre <> ALL($1) AND EXISTS (
            SELECT FROM pg_attribute a
            WHERE a.attrelid = r.oid AND a.attname = 'ferreteria_id' AND NOT a.attisdropped)
    )
    SELECT format('tabla %s: la clave foránea %s hacia %s no empareja ferreteria_id con ferreteria_id',
                  o.nombre, k.conname, d.nombre)
    FROM pg_constraint k
    JOIN con_ferreteria o ON o.oid = k.conrelid
    JOIN con_ferreteria d ON d.oid = k.confrelid
    WHERE k.contype = 'f' AND k.conparentid = 0 AND NOT EXISTS (
        SELECT FROM unnest(k.conkey, k.confkey) AS par(origen, destino)
        JOIN pg_attribute ao ON ao.attrelid = k.conrelid AND ao.attnum = par.origen
        JOIN pg_attribute ad ON ad.attrelid = k.confrelid AND ad.attnum = par.destino
        WHERE ao.attname = 'ferreteria_id' AND ad.attname = 'ferreteria_id')";

// Se desarma cada tipo (dominio, arreglo, compuesto, rango) hasta sus partes.
const DE_TIPOS: &str = "
    , parte(relacion, columna, tipo) AS (
        SELECT r.nombre, a.attname::text, a.atttypid
        FROM relacion r
        JOIN pg_attribute a ON a.attrelid = r.oid AND a.attnum > 0 AND NOT a.attisdropped
      UNION
        SELECT p.relacion, p.columna, s.tipo
        FROM parte p
        JOIN pg_type t ON t.oid = p.tipo
        CROSS JOIN LATERAL (
            SELECT t.typbasetype AS tipo WHERE t.typtype = 'd'
            UNION ALL SELECT t.typelem WHERE t.typcategory = 'A'
            UNION ALL SELECT a.atttypid FROM pg_attribute a
              WHERE t.typtype = 'c' AND a.attrelid = t.typrelid
                AND a.attnum > 0 AND NOT a.attisdropped
            UNION ALL SELECT g.rngsubtype FROM pg_range g
              WHERE t.oid IN (g.rngtypid, g.rngmultitypid)
        ) s
    )
    SELECT format('tabla %s: la columna %s usa %s; debe ser un entero', relacion, columna,
                  format_type(tipo, NULL))
    FROM parte
    WHERE tipo IN ('real'::regtype, 'double precision'::regtype,
                   'numeric'::regtype, 'money'::regtype)
      AND $1 IS NOT NULL";

const DE_VISTAS: &str = "
    SELECT CASE clase
        WHEN 'v' THEN format('vista %s: no tiene security_invoker y se salta el RLS', nombre)
        WHEN 'm' THEN format('vista materializada %s: guarda datos sin RLS', nombre)
        ELSE format('tabla externa %s: no admite RLS', nombre)
    END
    FROM relacion
    WHERE nombre <> ALL($1)
      AND (clase IN ('m', 'f') OR (clase = 'v' AND NOT COALESCE((
            SELECT o.option_value::boolean FROM pg_options_to_table(reloptions) o
            WHERE o.option_name = 'security_invoker'), false)))";

// Pertenecer a un rol permite asumirlo con SET ROLE: cuenta igual que tener el atributo.
const DE_USUARIOS: &str = "
    , usuario AS (
        SELECT u.nombre, r.oid, r.rolsuper
        FROM unnest($1::text[]) AS u(nombre) LEFT JOIN pg_roles r ON r.rolname = u.nombre
    )
    SELECT format('usuario %s: %s', u.nombre, f.motivo)
    FROM usuario u
    CROSS JOIN LATERAL (
        SELECT 'no existe' AS motivo WHERE u.oid IS NULL
        UNION ALL
        SELECT 'es superusuario o puede serlo' FROM pg_roles r
          WHERE r.rolsuper AND pg_has_role(u.oid, r.oid, 'MEMBER')
        UNION ALL
        SELECT 'tiene BYPASSRLS o puede tenerlo' FROM pg_roles r
          WHERE r.rolbypassrls AND (r.oid = u.oid
             OR (NOT u.rolsuper AND pg_has_role(u.oid, r.oid, 'MEMBER')))
        UNION ALL
        SELECT format('es dueño de %s', c.oid::regclass) FROM pg_class c
          WHERE c.relkind IN ('r', 'p', 'v', 'm', 'f')
            AND (c.relowner = u.oid
             OR (NOT u.rolsuper AND pg_has_role(u.oid, c.relowner, 'MEMBER')))
    ) f";

/// Devuelve las faltas del esquema, ordenadas y sin repetir.
async fn faltas(conexion: &mut PgConnection, sin_ferreteria: &[&str]) -> Vec<String> {
    let exentas: Vec<String> = sin_ferreteria.iter().map(ToString::to_string).collect();
    let usuarios: Vec<String> = USUARIOS_SIN_PRIVILEGIOS.map(String::from).to_vec();
    let mut todas = Vec::new();
    for (consulta, parametro) in [
        (DE_TABLAS, &exentas),
        (DE_RELACIONES, &exentas),
        (DE_TIPOS, &exentas),
        (DE_VISTAS, &exentas),
        (DE_USUARIOS, &usuarios),
    ] {
        // Los dos trozos son constantes de este archivo.
        let sql = AssertSqlSafe(format!("{RELACIONES}{consulta}"));
        let nuevas: Vec<String> = sqlx::query_scalar(sql)
            .bind(parametro)
            .fetch_all(&mut *conexion)
            .await
            .expect("no se pudo leer el catálogo");
        todas.extend(nuevas);
    }
    todas.sort();
    todas.dedup();
    todas
}

/// Aplica `sql` sobre la base migrada y devuelve las faltas que aparecen.
async fn faltas_tras(base: &PgPool, sql: &'static str) -> Vec<String> {
    let mut conexion = base.acquire().await.unwrap();
    sqlx::raw_sql(sql)
        .execute(&mut *conexion)
        .await
        .expect("la tabla de prueba no se creó");
    faltas(&mut conexion, &SIN_FERRETERIA).await
}

const NINGUNA: [&str; 0] = [];

/// Una tabla que cumple todo, para partir de ella.
macro_rules! buena {
    ($nombre:literal) => {
        concat!(
            "CREATE TABLE ",
            $nombre,
            " (ferreteria_id bigint NOT NULL, id bigint,
               PRIMARY KEY (ferreteria_id, id));
             ALTER TABLE ",
            $nombre,
            " ENABLE ROW LEVEL SECURITY;
             ALTER TABLE ",
            $nombre,
            " FORCE ROW LEVEL SECURITY;
             CREATE POLICY propia ON ",
            $nombre,
            "
               USING (ferreteria_id = current_setting('app.ferreteria_id')::bigint);"
        )
    };
}

#[sqlx::test(migrations = "../../migraciones")]
async fn tras_migrar_no_hay_faltas(base: PgPool) {
    let mut conexion = base.acquire().await.unwrap();

    assert_eq!(faltas(&mut conexion, &SIN_FERRETERIA).await, NINGUNA);
}

#[sqlx::test(migrations = "../../migraciones")]
async fn lo_correcto_no_da_falsas_alarmas(base: PgPool) {
    let sql = concat!(
        buena!("cliente"),
        buena!("venta"),
        "CREATE DOMAIN centimos AS bigint;
         ALTER TABLE venta ADD cliente_id bigint, ADD total_centimos centimos,
           ADD lineas bigint[], ADD nota text,
           ADD FOREIGN KEY (ferreteria_id, cliente_id) REFERENCES cliente (ferreteria_id, id);
         CREATE VIEW venta_vista WITH (security_invoker = true) AS SELECT * FROM venta;
         CREATE VIEW cliente_vista WITH (security_invoker) AS SELECT * FROM cliente;
         CREATE TABLE movimiento (ferreteria_id bigint NOT NULL, id bigint,
           PRIMARY KEY (ferreteria_id, id)) PARTITION BY LIST (ferreteria_id);
         CREATE TABLE movimiento_1 PARTITION OF movimiento FOR VALUES IN (1);
         ALTER TABLE movimiento ENABLE ROW LEVEL SECURITY;
         ALTER TABLE movimiento FORCE ROW LEVEL SECURITY;
         ALTER TABLE movimiento_1 ENABLE ROW LEVEL SECURITY;
         ALTER TABLE movimiento_1 FORCE ROW LEVEL SECURITY;
         CREATE POLICY propia ON movimiento USING (true);
         CREATE POLICY propia ON movimiento_1 USING (true);"
    );

    assert_eq!(faltas_tras(&base, sql).await, NINGUNA);
}

#[sqlx::test(migrations = "../../migraciones")]
async fn detecta_tabla_sin_ferreteria(base: PgPool) {
    assert_eq!(
        faltas_tras(&base, "CREATE TABLE mala (id bigint PRIMARY KEY)").await,
        [
            "tabla mala: no tiene RLS activado",
            "tabla mala: no tiene RLS forzado",
            "tabla mala: no tiene ferreteria_id",
            "tabla mala: no tiene ninguna política",
        ]
    );
}

#[sqlx::test(migrations = "../../migraciones")]
async fn una_tabla_de_la_lista_no_necesita_ferreteria(base: PgPool) {
    let mut conexion = base.acquire().await.unwrap();
    sqlx::raw_sql("CREATE TABLE plan (id bigint PRIMARY KEY, precio numeric)")
        .execute(&mut *conexion)
        .await
        .unwrap();

    // Se libra de la ferretería, no de la regla del dinero.
    assert_eq!(
        faltas(&mut conexion, &["plan"]).await,
        ["tabla plan: la columna precio usa numeric; debe ser un entero"]
    );
}

#[sqlx::test(migrations = "../../migraciones")]
async fn detecta_ferreteria_que_admite_nulos(base: PgPool) {
    // Sin clave primaria, que obligaría la columna.
    let sql = "CREATE TABLE mala (ferreteria_id bigint);
               ALTER TABLE mala ENABLE ROW LEVEL SECURITY;
               ALTER TABLE mala FORCE ROW LEVEL SECURITY;
               CREATE POLICY p ON mala USING (true);";

    assert_eq!(
        faltas_tras(&base, sql).await,
        [
            "tabla mala: ferreteria_id admite nulos",
            "tabla mala: ferreteria_id no es la primera columna de la clave primaria",
        ]
    );
}

#[sqlx::test(migrations = "../../migraciones")]
async fn detecta_ferreteria_en_segundo_lugar_de_la_clave(base: PgPool) {
    let sql = concat!(
        buena!("mala"),
        "ALTER TABLE mala DROP CONSTRAINT mala_pkey, ADD PRIMARY KEY (id, ferreteria_id);"
    );

    assert_eq!(
        faltas_tras(&base, sql).await,
        ["tabla mala: ferreteria_id no es la primera columna de la clave primaria"]
    );
}

#[sqlx::test(migrations = "../../migraciones")]
async fn detecta_rls_sin_activar_sin_forzar_y_sin_politica(base: PgPool) {
    let sql = concat!(
        buena!("sin_activar"),
        buena!("sin_forzar"),
        buena!("sin_politica"),
        "ALTER TABLE sin_activar DISABLE ROW LEVEL SECURITY;
         ALTER TABLE sin_forzar NO FORCE ROW LEVEL SECURITY;
         DROP POLICY propia ON sin_politica;"
    );

    assert_eq!(
        faltas_tras(&base, sql).await,
        [
            "tabla sin_activar: no tiene RLS activado",
            "tabla sin_forzar: no tiene RLS forzado",
            "tabla sin_politica: no tiene ninguna política",
        ]
    );
}

#[sqlx::test(migrations = "../../migraciones")]
async fn detecta_clave_foranea_sin_ferreteria(base: PgPool) {
    let sql = concat!(
        buena!("cliente"),
        buena!("venta"),
        "ALTER TABLE cliente ADD UNIQUE (id);
         ALTER TABLE venta ADD cliente_id bigint,
           ADD CONSTRAINT suelta FOREIGN KEY (cliente_id) REFERENCES cliente (id);"
    );

    assert_eq!(
        faltas_tras(&base, sql).await,
        [
            "tabla venta: la clave foránea suelta hacia cliente no empareja ferreteria_id con ferreteria_id"
        ]
    );
}

#[sqlx::test(migrations = "../../migraciones")]
async fn detecta_ferreteria_emparejada_con_otra_columna(base: PgPool) {
    // Los dos lados la incluyen, pero cruzada: enlazaría filas ajenas.
    let sql = concat!(
        buena!("cliente"),
        buena!("venta"),
        "ALTER TABLE cliente ADD UNIQUE (id, ferreteria_id);
         ALTER TABLE venta ADD cliente_id bigint,
           ADD CONSTRAINT cruzada FOREIGN KEY (ferreteria_id, cliente_id)
             REFERENCES cliente (id, ferreteria_id);"
    );

    assert_eq!(
        faltas_tras(&base, sql).await,
        [
            "tabla venta: la clave foránea cruzada hacia cliente no empareja ferreteria_id con ferreteria_id"
        ]
    );
}

#[sqlx::test(migrations = "../../migraciones")]
async fn detecta_columnas_flotantes_y_decimales(base: PgPool) {
    let sql = concat!(
        buena!("mala"),
        "CREATE DOMAIN precio AS numeric(12,2);
         CREATE DOMAIN precios AS precio[];
         CREATE TYPE par AS (x bigint, y double precision);
         ALTER TABLE mala ADD a real, ADD b double precision, ADD c numeric, ADD d money,
           ADD e real[], ADD f precio, ADD g precios, ADD h par, ADD i numrange;"
    );

    let esperadas: Vec<String> = [
        ("a", "real"),
        ("b", "double precision"),
        ("c", "numeric"),
        ("d", "money"),
        ("e", "real"),
        ("f", "numeric"),
        ("g", "numeric"),
        ("h", "double precision"),
        ("i", "numeric"),
    ]
    .iter()
    .map(|(columna, tipo)| {
        format!("tabla mala: la columna {columna} usa {tipo}; debe ser un entero")
    })
    .collect();
    assert_eq!(faltas_tras(&base, sql).await, esperadas);
}

#[sqlx::test(migrations = "../../migraciones")]
async fn detecta_particion_sin_rls(base: PgPool) {
    let sql = "CREATE TABLE movimiento (ferreteria_id bigint NOT NULL, id bigint,
                 PRIMARY KEY (ferreteria_id, id)) PARTITION BY LIST (ferreteria_id);
               ALTER TABLE movimiento ENABLE ROW LEVEL SECURITY;
               ALTER TABLE movimiento FORCE ROW LEVEL SECURITY;
               CREATE POLICY p ON movimiento USING (true);
               CREATE TABLE movimiento_1 PARTITION OF movimiento FOR VALUES IN (1);";

    assert_eq!(
        faltas_tras(&base, sql).await,
        [
            "tabla movimiento_1: no tiene RLS activado",
            "tabla movimiento_1: no tiene RLS forzado",
            "tabla movimiento_1: no tiene ninguna política",
        ]
    );
}

#[sqlx::test(migrations = "../../migraciones")]
async fn detecta_vistas_que_se_saltan_el_rls(base: PgPool) {
    let sql = concat!(
        buena!("venta"),
        "CREATE VIEW v_simple AS SELECT * FROM venta;
         CREATE VIEW v_apagada WITH (security_invoker = false) AS SELECT * FROM venta;
         CREATE MATERIALIZED VIEW v_copia AS SELECT * FROM venta WITH NO DATA;"
    );

    assert_eq!(
        faltas_tras(&base, sql).await,
        [
            "vista materializada v_copia: guarda datos sin RLS",
            "vista v_apagada: no tiene security_invoker y se salta el RLS",
            "vista v_simple: no tiene security_invoker y se salta el RLS",
        ]
    );
}

/// Los usuarios son de todo el servidor: se cambian dentro de una transacción que se
/// deshace, así ninguna otra prueba ni programa ve el cambio.
async fn faltas_sin_confirmar(base: &PgPool, sql: &'static str) -> Vec<String> {
    let mut conexion = base.acquire().await.unwrap();
    let mut transaccion = conexion.begin().await.unwrap();
    sqlx::raw_sql(sql).execute(&mut *transaccion).await.unwrap();
    let halladas = faltas(&mut transaccion, &SIN_FERRETERIA).await;
    transaccion.rollback().await.unwrap();
    halladas
}

#[sqlx::test(migrations = "../../migraciones")]
async fn detecta_usuario_superusuario_o_con_bypassrls(base: PgPool) {
    assert_eq!(
        faltas_sin_confirmar(&base, "ALTER ROLE app SUPERUSER").await,
        ["usuario app: es superusuario o puede serlo"]
    );
    assert_eq!(
        faltas_sin_confirmar(&base, "ALTER ROLE operador BYPASSRLS").await,
        ["usuario operador: tiene BYPASSRLS o puede tenerlo"]
    );
}

#[sqlx::test(migrations = "../../migraciones")]
async fn detecta_usuario_dueno_de_una_tabla(base: PgPool) {
    let propio = concat!(buena!("mala"), "ALTER TABLE mala OWNER TO app;");
    assert_eq!(
        faltas_sin_confirmar(&base, propio).await,
        ["usuario app: es dueño de mala"]
    );

    // Ser miembro del dueño da los mismos poderes.
    let heredado = concat!(
        buena!("mala"),
        "ALTER TABLE mala OWNER TO migrador; GRANT migrador TO operador;"
    );
    assert_eq!(
        faltas_sin_confirmar(&base, heredado).await,
        ["usuario operador: es dueño de mala"]
    );
}
