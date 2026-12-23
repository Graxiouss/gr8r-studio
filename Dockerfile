FROM rust:1-slim AS frontend
WORKDIR /app
RUN rustup target add wasm32-unknown-unknown && cargo install trunk
COPY . .
RUN trunk build --release

FROM rust:1-slim AS server
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY app ./app
COPY server ./server
RUN cargo build --release -p gr8r-studio-server

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=frontend /app/dist ./dist
COPY --from=server /app/target/release/gr8r-studio-server ./gr8r-studio-server
ENV PORT=8080
EXPOSE 8080
CMD ["./gr8r-studio-server"]
