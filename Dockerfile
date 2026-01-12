# 構建階段
FROM rust:latest AS builder

WORKDIR /usr/src/chat_auth_service

RUN apt-get update && apt-get install -y libpq-dev

RUN cargo install diesel_cli --no-default-features --features postgres

COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -r src

COPY . .
RUN cargo build --release


# 運行階段
FROM rust:latest

WORKDIR /usr/src/chat_auth_service

COPY --from=builder /usr/local/cargo/bin/diesel /usr/local/bin/diesel
COPY --from=builder /usr/src/chat_auth_service/target/release/chat_auth_service .
COPY --from=builder /usr/src/chat_auth_service/migrations ./migrations

RUN apt-get update && apt-get install -y libpq5 && apt-get clean && rm -rf /var/lib/apt/lists/*

EXPOSE 8080

CMD ["sh", "-c", "diesel migration run && ./chat_auth_service"]