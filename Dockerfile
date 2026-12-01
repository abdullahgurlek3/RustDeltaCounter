FROM rust:slim AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release --bin node_server

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/node_server /usr/local/bin/node_server
EXPOSE 7000/udp 7001/tcp
CMD ["node_server"]
