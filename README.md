# Gemini File Drop - GTK Rust Edition

A desktop file sharing application built with Rust and GTK4. Send files to nearby devices on the same network.

## Prerequisites

- Rust 1.70+
- GTK4 development libraries

### Ubuntu/Debian

```bash
sudo apt-get install libgtk-4-dev libglib2.0-dev
```

### Fedora

```bash
sudo dnf install gtk4-devel glib2-devel
```

## Building

```bash
cargo build --release
```

## Running

```bash
cargo run
```

Or after building:

```bash
./target/release/ubuntu-quick-share
```

## Architecture

- `src/main.rs` - Application entry point and GTK window setup
- `src/types.rs` - Core data types (Device, MockFile, TransferStatus)
- `src/device.rs` - Device management and discovery
- `src/transfer.rs` - File transfer simulation
- `src/ui/` - UI components (header, file selector, device list, etc.)

## Features

- Select files to share
- Browse available devices on network
- Preview transfer details before sending
- Real-time transfer progress
- Activity logs

## Development Commands

```bash
cargo build         # Debug build
cargo build --release  # Release build
cargo run           # Run application
cargo check         # Check for compilation errors
cargo fmt           # Format code
cargo clippy        # Lint code
```
