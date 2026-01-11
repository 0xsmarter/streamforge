#!/bin/bash

# Generates self-signed SSL certificates for local development or testing.
# Do NOT use these in production.

set -e

COUNTRY="US"
STATE="California"
LOCALITY="San Francisco"
ORGANIZATION="StreamForge Dev"
COMMON_NAME="streamforge.local"
CERT_DIR="config/certs"
VALIDITY_DAYS=365

mkdir -p "$CERT_DIR"

echo "Generating CA certificate..."
openssl genrsa -out "$CERT_DIR/ca.key" 2048 2>/dev/null
openssl req -new -x509 -sha256 -key "$CERT_DIR/ca.key" -out "$CERT_DIR/ca.crt" \
    -subj "/C=$COUNTRY/ST=$STATE/L=$LOCALITY/O=$ORGANIZATION/CN=$COMMON_NAME CA"

echo "Generating Server certificate..."
openssl genrsa -out "$CERT_DIR/server.key" 2048 2>/dev/null
openssl req -new -sha256 -key "$CERT_DIR/server.key" -out "$CERT_DIR/server.csr" \
    -subj "/C=$COUNTRY/ST=$STATE/L=$LOCALITY/O=$ORGANIZATION/CN=$COMMON_NAME"
openssl x509 -req -in "$CERT_DIR/server.csr" -CA "$CERT_DIR/ca.crt" -CAkey "$CERT_DIR/ca.key" -CAcreateserial -days $VALIDITY_DAYS \
    -sha256 -out "$CERT_DIR/server.crt"

echo "Cleaning..."
rm "$CERT_DIR/ca.key" "$CERT_DIR/ca.crt" "$CERT_DIR/server.csr"

echo "Certificates generated in $CERT_DIR"
echo "  - $CERT_DIR/server.crt"
echo "  - $CERT_DIR/server.key"

# Set restrictive permissions for the private key
chmod 600 "$CERT_DIR/server.key"
chmod 644 "$CERT_DIR/server.crt"

echo "Done. Add to config:"
echo "tls:"
echo "  enabled: true"
echo "  cert_path: \"$CERT_DIR/server.crt\""
echo "  key_path: \"$CERT_DIR/server.key\""
