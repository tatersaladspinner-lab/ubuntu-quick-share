# Quick Start Guide

## 1. Install Rust (if not already installed)

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

## 2. Install GTK4 Development Libraries

### Ubuntu/Debian
```bash
sudo apt-get update
sudo apt-get install -y libgtk-4-dev libglib2.0-dev pkg-config
```

### Fedora
```bash
sudo dnf install -y gtk4-devel glib2-devel pkgconfig
```

### macOS
```bash
brew install gtk4 glib pkg-config
```

## 3. Build the Project

```bash
# Quick build
cargo build

# Optimized release build
cargo build --release

# Or use provided script
./build.sh --release
```

## 4. Run the Application

```bash
# From cargo
cargo run

# Or direct binary
./target/release/ubuntu-quick-share
```

## 5. Use the Application

1. **Select Files** - Click "Choose Files" button
2. **Select Device** - Pick a device from the network
3. **Confirm** - Review files and click "Start Transfer"
4. **Monitor** - Watch transfer progress in real-time
5. **Done** - Transfer completes with success/failure status

## Project Structure

```
ubuntu-quick-share/
├── src/
│   ├── main.rs           # App entry point & window setup
│   ├── types.rs          # Data type definitions
│   ├── device.rs         # Device management
│   ├── transfer.rs       # Transfer logic
│   └── ui/               # UI components
│       ├── header.rs
│       ├── statusbar.rs
│       ├── file_selector.rs
│       ├── device_list.rs
│       ├── staging_view.rs
│       └── transfer_view.rs
├── resources/
│   └── style.css         # GTK styling
├── Cargo.toml            # Project dependencies
└── README.md             # Full documentation
```

## Development Commands

```bash
cargo run              # Run with debug symbols
cargo build            # Build debug binary
cargo build --release  # Build optimized binary
cargo check            # Check for errors without building
cargo fmt              # Format code
cargo clippy           # Lint code
cargo clean            # Remove build artifacts
```

## Environment Details

- **Language:** Rust 1.70+
- **GUI Framework:** GTK4
- **Async Runtime:** Tokio
- **Target:** Linux (Ubuntu/Debian/Fedora), macOS
- **Binary Size:** ~10-15MB (stripped)
- **Memory:** ~50MB idle

## Troubleshooting

**GTK libraries not found?**
```bash
export PKG_CONFIG_PATH=/usr/local/lib/pkgconfig:$PKG_CONFIG_PATH
```

**Build fails with linking errors?**
Ensure all development headers are installed:
```bash
# Ubuntu
sudo apt-get install libgtk-4-dev libglib2.0-dev libgdk-pixbuf2.0-dev
```

**Still having issues?**
Check detailed setup: `cat SETUP.md`
See architecture details: `cat ARCHITECTURE.md`
