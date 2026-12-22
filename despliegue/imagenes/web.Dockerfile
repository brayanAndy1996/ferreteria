# Se construye desde la raíz del repositorio.
FROM node:22.22.2-trixie-slim AS compilar
WORKDIR /obra
COPY apps/web/package.json apps/web/package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY apps/web ./
RUN npm run build

FROM caddy:2.11.9-alpine
COPY despliegue/local/Caddyfile /etc/caddy/Caddyfile
COPY --from=compilar /obra/dist /srv
