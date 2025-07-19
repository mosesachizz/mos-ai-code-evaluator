FROM rust:1.88 as builder
WORKDIR /app
COPY . .
RUN cargo build -p mos-api --release

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/mos-api /usr/local/bin/mos-api
EXPOSE 8080
CMD ["mos-api"]
