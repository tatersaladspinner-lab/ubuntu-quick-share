# Ubuntu Quick Share

A desktop file sharing application built with Rust and GTK4. Send files to nearby devices on the same network.

## Features

- Select files to share
- Browse available devices on network
- Preview transfer details before sending
- Real-time transfer progress
- Activity logs
- WebRTC for cross-network transfers
- mDNS for local device discovery
- WebSocket signaling server for connection coordination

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

### Core Components
- `src/main.rs` - Application entry point and GTK window setup
- `src/types.rs` - Core data types (Device, MockFile, TransferStatus)
- `src/device.rs` - Device management and discovery
- `src/transfer.rs` - File transfer logic
- `src/ui/` - UI components (header, file selector, device list, etc.)

### Network Components
- `src/network/` - Networking implementation
- `src/network/webrtc_client.rs` - WebRTC client implementation
- `src/network/discovery.rs` - mDNS service discovery
- `src/network/transport_manager.rs` - Transport management layer
- `src/network/signaling/` - WebSocket signaling components

### UI Components
- `src/ui/header.rs` - Title and subtitle
- `src/ui/file_selector.rs` - File selection view
- `src/ui/device_list.rs` - Device selection view
- `src/ui/staging_view.rs` - Pre-transfer confirmation
- `src/ui/transfer_view.rs` - Transfer progress display
- `src/ui/statusbar.rs` - Activity logs

## Development Commands

```bash
cargo build         # Debug build
cargo build --release  # Release build
cargo run           # Run application
cargo check         # Check for compilation errors
cargo fmt           # Format code
cargo clippy        # Lint code
```

## Project Structure

```
.
├── Cargo.toml              # Project configuration and dependencies
├── README.md              # This file
├── ARCHITECTURE.md        # Architecture overview
├── IMPLEMENTATION_GUIDE.md # Implementation guide
├── NETWORK_DESIGN.md      # Network design documentation
├── NETWORK_IMPLEMENTATION_SUMMARY.md # Network implementation summary
├── NETWORK_QUICK_REFERENCE.md # Network quick reference
├── PROJECT_SUMMARY.md     # Project summary
├── QUICKSTART.md          # Quick start guide
├── SETUP.md              # Setup guide
├── build.sh              # Build script
├── resources/            # Resources including CSS styles
└── src/                  # Source code
    ├── main.rs           # Application entry point
    ├── types.rs          # Type definitions
    ├── device.rs         # Device management
    ├── transfer.rs       # Transfer logic
    ├── config.rs         # Configuration management
    ├── error.rs          # Error types
    ├── messages.rs       # Message handling
    ├── network/          # Network implementation
    │   ├── mod.rs
    │   ├── webrtc_client.rs
    │   ├── discovery.rs
    │   ├── transport_manager.rs
    │   └── signaling/    # WebRTC signaling
    │       ├── mod.rs
    │       ├── server.rs
    │       ├── client.rs
    │       └── messages.rs
    └── ui/               # UI components
        ├── mod.rs
        ├── app_window.rs
        ├── header.rs
        ├── file_selector.rs
        ├── device_list.rs
        ├── staging_view.rs
        ├── transfer_view.rs
        ├── statusbar.rs
        ├── styles.rs
        └── error_dialog.rs
```

## Network Implementation

This application supports multiple networking approaches:

1. **WebRTC** - For cross-network P2P file transfers using STUN servers and WebSocket signaling
2. **mDNS** - For local network device discovery
3. **TCP/TLS** - Planned for direct LAN transfers with security

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Commit your changes (`git commit -m 'Add some amazing feature'`)
5. Push to the branch (`git push origin feature/amazing-feature`)
6. Open a Pull Request

## License

This project is licensed under the terms specified in the LICENSE file (to be added).