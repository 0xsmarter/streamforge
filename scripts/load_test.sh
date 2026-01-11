#!/bin/bash

# Load Test Script for StreamForge
# This script simulates high-concurrency traffic to test load balancing and stability.

set -e

DEFAULT_CONCURRENCY=100
DEFAULT_REQUESTS=10000
DEFAULT_URL="http://127.0.0.1:8080"

# Parse arguments
while [[ "$#" -gt 0 ]]; do
    case "$1" in
        -c|--concurrency)
            CONCURRENCY="$2"
            shift
            ;;
        -n|--num-requests)
            REQUESTS="$2"
            shift
            ;;
        -u|--url)
            URL="$2"
            shift
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

CONCURRENCY=${CONCURRENCY:-$DEFAULT_CONCURRENCY}
REQUESTS=${REQUESTS:-$DEFAULT_REQUESTS}
URL=${URL:-$DEFAULT_URL}

echo "========================================"
echo "StreamForge Load Test"
echo "========================================"
echo "Target URL: $URL"
echo "Concurrency: $CONCURRENCY"
echo "Total Requests: $REQUESTS"
echo "========================================"

# Check if ab (Apache Benchmark) is installed
if ! command -v ab &> /dev/null; then
    echo "Error: Apache Bench (ab) is not installed."
    echo "On Ubuntu/Debian: sudo apt-get install -y apache2-utils"
    echo "On macOS: brew install apache2"
    exit 1
fi

# Run the test
ab -n $REQUESTS -c $CONCURRENCY -g application/json -r -s 10 -p http://127.0.0.1:8080 $URL

echo "Load test complete."
