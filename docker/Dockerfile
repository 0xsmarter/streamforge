# Multi-stage build for production image
FROM rust:1.75-alpine AS builder

WORKDIR /app
COPY . .

# Build dependencies in the compile stage
RUN cargo build --release --bins

# Minimal runtime image
FROM alpine:latest

# Install runtime dependencies if any (e.g., ca-certificates)
RUN apk add --no-cache ca-certificates

WORKDIR /app

# Copy the binary from the builder stage
COPY --from=builder /app/target/release/streamforge /usr/local/bin/streamforge

# Set user to non-root for security
RUN addgroup -g streamforge streamforge && \
    chown -R streamforge:streamforge /usr/local/bin/streamforge

USER streamforge

ENV SSL_CERT_FILE=/app/config/cert.pem
ENV SSL_KEY_FILE=/app/config/key.pem

ENTRYPOINT ["/usr/local/bin/streamforge", "--config", "config/streamforge.yaml"]
