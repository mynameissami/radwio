#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

echo "Building radwio (release)..."
cargo build --release -p radwio-app --bin radwio

echo "Launching radwio..."
exec ./target/release/radwio
