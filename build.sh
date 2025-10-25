#!/bin/bash

set -e

echo "Building Gemini File Drop (GTK Rust Edition)..."

if ! command -v cargo &> /dev/null; then
    echo "Error: Rust/Cargo not installed. Visit https://rustup.rs/"
    exit 1
fi

if ! pkg-config --exists gio-2.0 2>/dev/null; then
    echo "Error: GTK4 development libraries not found."
    echo "Please install:"
    echo "  Ubuntu/Debian: sudo apt-get install libgtk-4-dev libglib2.0-dev pkg-config"
    echo "  Fedora: sudo dnf install gtk4-devel glib2-devel pkgconfig"
    echo "  macOS: brew install gtk4 glib pkg-config"
    exit 1
fi

if [ "$1" == "--release" ]; then
    cargo build --release
    echo "Build complete: ./target/release/ubuntu-quick-share"
else
    cargo build
    echo "Build complete: ./target/debug/ubuntu-quick-share"
    echo "Tip: Use './build.sh --release' for optimized builds"
fi
