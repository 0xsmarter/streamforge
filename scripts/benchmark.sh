#!/bin/bash

# Executes Criterion benchmarks to measure performance of algorithms and data structures.

set -e

echo "Running StreamForge Benchmarks..."

# Run all benches in the workspace
cargo bench -- -- --bench streamforge-core/balancer -- --bench streamforge-core/backend

echo "Benchmarks finished."
