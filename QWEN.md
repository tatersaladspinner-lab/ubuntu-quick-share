# Ubuntu Quick Share - Project Context

## Project Overview

Ubuntu Quick Share is a desktop file sharing application built with Rust and GTK4. It allows users to send files to nearby devices on the same network. The application features a modern GTK4-based UI with device discovery, file selection, transfer staging, and real-time progress tracking.

### Key Technologies
- **Rust** (1.70+) - Core programming language
- **GTK4** - GUI framework for cross-platform desktop UI
- **Tokio** - Async runtime for networking and I/O operations
- **WebRTC** - P2P networking for cross-network file transfers
- **mDNS** - Service discovery for local network device detection
- **WebSockets** - Signaling for WebRTC peer connection coordination

## Current Architecture

### Core Modules
- `src/main.rs` - Application entry point and GTK window setup
- `src/types.rs` - Core data types (Device, MockFile, TransferStatus)
- `src/device.rs` - Device management and discovery
- `src/transfer.rs` - File transfer simulation
- `src/ui/` - UI components (header, file selector, device list, etc.)

### Network Modules
- `src/network/` - Networking implementation including WebRTC, signaling, and discovery
- `src/network/signaling/server.rs` - WebSocket signaling server for WebRTC
- `src/network/signaling/client.rs` - WebSocket signaling client for WebRTC
- `src/network/webrtc_client.rs` - WebRTC client implementation
- `src/network/discovery.rs` - mDNS service discovery
- `src/network/transport_manager.rs` - Transport management layer

## UI Components
- `src/ui/header.rs` - Title and subtitle
- `src/ui/file_selector.rs` - File selection view
- `src/ui/device_list.rs` - Device selection view
- `src/ui/staging_view.rs` - Pre-transfer confirmation
- `src/ui/transfer_view.rs` - Transfer progress display
- `src/ui/statusbar.rs` - Activity logs

## Building and Running

### Prerequisites
- Rust 1.70+
- GTK4 development libraries

#### Ubuntu/Debian
```bash
sudo apt-get install libgtk-4-dev libglib2.0-dev
```

#### Fedora
```bash
sudo dnf install gtk4-devel glib2-devel
```

### Build Commands
```bash
cargo build          # Debug build
cargo build --release # Release build
cargo run            # Run application
```

### Run Network Signaling Server
```bash
cargo run --bin signaling_server
```

### Run WebRTC Test
```bash
cargo run --bin test_webrtc
```

## Development Commands
```bash
cargo check         # Check for compilation errors
cargo fmt           # Format code
cargo clippy        # Lint code
cargo test          # Run tests
```

## Project Configuration

The project uses a modular architecture with the following key files:
- `Cargo.toml` - Dependencies and build configuration
- `resources/style.css` - Application styling
- Various markdown documents describing the architecture and implementation

## Network Implementation Strategy

The project is designed to use multiple networking approaches:

1. **WebRTC** - For cross-network P2P file transfers
   - Uses STUN servers for NAT traversal
   - WebSocket signaling server for connection coordination
   - Data channels for actual file transfer

2. **mDNS Service Discovery** - For local network device discovery
   - Uses `_quickshare._tcp.local.` service type
   - Automatically discovers nearby devices

3. **TCP/TLS** - Planned for direct LAN transfers
   - Binary frame protocol for reliable transfers
   - TLS encryption for security
   - Chunked file streaming with checksums

## State Management

The application uses shared state management through an `AppState` structure that contains:
- Selected device information
- Selected files for transfer
- Transfer status and progress
- Activity logs

UI components update and access shared state through RefCell references, enabling proper GTK callback handling.

## File Structure
```
src/
├── main.rs                 # Application entry point
├── types.rs                # Core data types
├── device.rs               # Device management
├── transfer.rs             # Transfer simulation
├── config.rs               # Configuration management
├── messages.rs             # Error handling
├── error.rs                # Custom error types
├── network/                # Network implementation
│   ├── mod.rs
│   ├── webrtc_client.rs    # WebRTC implementation
│   ├── discovery.rs        # Service discovery
│   ├── transport_manager.rs # Transport management
│   └── signaling/          # WebSocket signaling
│       ├── mod.rs
│       ├── server.rs       # Signaling server
│       ├── client.rs       # Signaling client
│       └── messages.rs     # Signaling message types
├── ui/                     # UI components
│   ├── mod.rs
│   ├── app_window.rs       # Main application window
│   ├── header.rs
│   ├── file_selector.rs
│   ├── device_list.rs
│   ├── staging_view.rs
│   ├── transfer_view.rs
│   ├── statusbar.rs
│   ├── styles.rs           # UI styling
│   └── error_dialog.rs     # Error dialogs
└── resources/
    └── style.css           # CSS styling
```

## Current Development Status

The project includes:
- Complete GTK4 UI with multiple views
- Mock implementations for device discovery and transfers
- WebRTC P2P networking infrastructure
- WebSocket signaling server/client
- mDNS discovery implementation
- Comprehensive documentation for network implementation

The project is actively working toward implementing full network file transfer capabilities with multiple protocols and security features.