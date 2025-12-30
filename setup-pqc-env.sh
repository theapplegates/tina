#!/bin/bash
# Sequoia PQC Environment Setup for macOS (Homebrew)
# Source this file: source setup-pqc-env.sh

export OPENSSL_DIR=/opt/homebrew/opt/openssl@3
export OPENSSL_LIB_DIR=/opt/homebrew/opt/openssl@3/lib
export OPENSSL_INCLUDE_DIR=/opt/homebrew/opt/openssl@3/include
export PKG_CONFIG_PATH=/opt/homebrew/opt/openssl@3/lib/pkgconfig
export BINDGEN_EXTRA_CLANG_ARGS="-I/opt/homebrew/opt/openssl@3/include"
export RUSTFLAGS="-L/opt/homebrew/opt/openssl@3/lib"

echo "✓ Sequoia PQC environment variables set:"
echo "  OPENSSL_DIR=$OPENSSL_DIR"
echo "  OPENSSL_LIB_DIR=$OPENSSL_LIB_DIR"
echo "  OPENSSL_INCLUDE_DIR=$OPENSSL_INCLUDE_DIR"
echo "  PKG_CONFIG_PATH=$PKG_CONFIG_PATH"
echo "  BINDGEN_EXTRA_CLANG_ARGS=$BINDGEN_EXTRA_CLANG_ARGS"
echo "  RUSTFLAGS=$RUSTFLAGS"
echo ""
echo "Ready to build with: cargo build -p sequoia-openpgp --no-default-features --features crypto-openssl,compression"
