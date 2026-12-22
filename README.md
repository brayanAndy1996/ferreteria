# Ferretería

Sistema en la nube (SaaS) para ferreterías del Perú: servidor en Rust, web en React, app de caja en Flutter con núcleo en Rust y PostgreSQL 18. Por ahora es el esqueleto: el servidor responde por su salud, la web lo muestra y la app muestra la versión del núcleo.

El estado del trabajo está en `docs/specs/ESTADO.md`.

## Levantarlo en Windows

Con [Docker Desktop](https://www.docker.com/products/docker-desktop/) abierto, desde la carpeta del proyecto:

```powershell
docker compose -f despliegue/local/compose.yaml up --build
```

La web queda en <http://localhost:8080> y debe decir «Servidor en línea». La base queda en `localhost:5433`. La primera vez tarda varios minutos.

Para detenerlo, `Ctrl+C`. Para borrar también los datos:

```powershell
docker compose -f despliegue/local/compose.yaml down --volumes
```

Las claves de `compose.yaml` son de juguete: no sirven para un servidor.

## Trabajar en cada parte

### Servidor

Necesita [rustup](https://rustup.rs); la versión de Rust la fija `rust-toolchain.toml`. Deja la base en marcha y migrada con el comando de arriba y, en otra ventana:

```powershell
$env:BASE_URL_BD = "postgres://app:local_app@localhost:5433/ferreteria"
cargo run -p api
```

Atiende en `http://localhost:3000`. Si cambias una ruta, regenera el contrato y el cliente web:

```powershell
cargo run -p api --bin generar_contrato
cd apps/web
npm run generar
```

### Web

Necesita Node 22.22.2 o más nuevo y el servidor en el puerto 3000.

```powershell
cd apps/web
npm ci
npm run dev
```

Abre <http://localhost:5173>.

### App Android

Necesita Flutter 3.50.4, el SDK de Android y rustup. Con un celular conectado o un emulador abierto:

```powershell
cd apps/movil_caja
flutter pub get
flutter run
```

Si cambias las funciones de Rust que usa la app, regenera el puente:

```powershell
cargo install flutter_rust_bridge_codegen --version 2.13.0 --locked
flutter_rust_bridge_codegen generate
```

## Comprobaciones

Son las mismas del CI. Cada bloque se corre desde la carpeta del proyecto.

Servidor (con la base en marcha):

```powershell
$env:DATABASE_URL = "postgres://postgres:local_superusuario@localhost:5433/ferreteria"
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Web:

```powershell
cd apps/web
npm run revisar
```

App:

```powershell
cd apps/movil_caja
flutter analyze
flutter test
```

Límites por rol, reglas propias (`pip install semgrep==1.190.0`) y secretos:

```powershell
node --test ".claude/hooks/*.test.mjs"
semgrep --test --config reglas reglas
semgrep scan --error --config reglas .
docker run --rm -v "${PWD}:/repo" zricethezav/gitleaks:v8.30.1 git /repo --redact
```
