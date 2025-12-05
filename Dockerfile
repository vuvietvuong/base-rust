# Use the official Rust image to build the application
FROM rust:1.76.0-slim-bullseye AS builder

WORKDIR /app
COPY . .

RUN apt-get update && apt-get install -y \
    librdkafka-dev \
    pkg-config \
    libssl-dev \
    build-essential
    
RUN cargo install cargo-watch
# Install dependencies and build the application
RUN cargo build --release

CMD ["myapp"]
