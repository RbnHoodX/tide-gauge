FROM rust:1.77-slim
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends git curl patch python3 python3-pip && rm -rf /var/lib/apt/lists/*
RUN git config --system --add safe.directory /app
COPY . .
RUN cargo build 2>/dev/null || true
