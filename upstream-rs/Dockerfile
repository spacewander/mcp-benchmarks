FROM rust:latest as builder

WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/upstream-rs /usr/local/bin/upstream-rs
CMD ["upstream-rs"]
