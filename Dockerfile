FROM node:24-bookworm-slim AS dashboard
WORKDIR /build/ui
COPY ui/package*.json ./
RUN npm ci
COPY ui ./
RUN npm run build

FROM rust:bookworm AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src src
COPY --from=dashboard /build/ui/dist ui/dist
RUN cargo build --release --locked

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=build /build/target/release/karkhana-simulator ./
COPY LICENSE NOTICE THIRD_PARTY_NOTICES.txt ./
ENV BIND=0.0.0.0
EXPOSE 8986
USER 65532:65532
ENTRYPOINT ["/app/karkhana-simulator"]
