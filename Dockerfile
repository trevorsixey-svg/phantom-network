# Build the Rust/Axum API from the repository root.
FROM rust:bookworm AS builder

WORKDIR /workspace
COPY engine/Cargo.toml ./engine/Cargo.toml
COPY engine/src ./engine/src
RUN cargo build --manifest-path engine/Cargo.toml --release

# Keep the runtime image small; the API does not need the Rust toolchain.
FROM debian:bookworm-slim AS runner

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /workspace/engine/target/release/phantom-network-engine /usr/local/bin/phantom-network-engine

ENV HOST=0.0.0.0
ENV PORT=8000
ENV PHANTOM_READ_ONLY=true
ENV RUST_LOG=info
EXPOSE 8000

USER 10001:10001
ENTRYPOINT ["/usr/local/bin/phantom-network-engine"]
