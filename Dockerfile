FROM rust:1.82-slim AS builder
WORKDIR /app
COPY Cargo.toml rust-toolchain.toml ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/platform-control-plane /usr/local/bin/
EXPOSE 8080 443/udp
CMD ["platform-control-plane"]
