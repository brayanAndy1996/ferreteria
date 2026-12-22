# Se construye desde la raíz del repositorio.
FROM rust:1.100.1-slim-trixie AS compilar
WORKDIR /obra
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY apps/api apps/api
# El puente de la app es miembro del workspace: cargo lo lee aunque no lo compile.
COPY apps/movil_caja/rust apps/movil_caja/rust
# Las migraciones se incluyen dentro del programa.
COPY migraciones migraciones
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/obra/target \
    cargo build --release --locked --package api --bin api \
    && cp target/release/api /usr/local/bin/api

FROM debian:trixie-slim
RUN useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin api
COPY --from=compilar /usr/local/bin/api /usr/local/bin/api
USER 10001
EXPOSE 3000
ENTRYPOINT ["api"]
