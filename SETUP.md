# Setup Instructions

## System Dependencies

### Ubuntu/Debian

```bash
sudo apt-get update
sudo apt-get install -y \
  libgtk-4-dev \
  libglib2.0-dev \
  pkg-config \
  build-essential
```

### Fedora/RHEL

```bash
sudo dnf install -y \
  gtk4-devel \
  glib2-devel \
  pkgconfig \
  gcc
```

### Arch

```bash
sudo pacman -S gtk4 glib2 pkg-config base-devel
```

### macOS

```bash
brew install gtk4 glib pkg-config
```

## Building the Project

Once dependencies are installed:

```bash
# Clone and enter directory
cd ubuntu-quick-share

# Check compilation
cargo check

# Build debug version
cargo build

# Build optimized release
cargo build --release

# Run directly from cargo
cargo run

# Run compiled binary
./target/release/ubuntu-quick-share
```

## Troubleshooting

### `pkg-config` not found
Ensure `pkg-config` is installed in your PATH.

### GTK4 libraries not found
Set `PKG_CONFIG_PATH` if libraries are installed in non-standard location:
```bash
export PKG_CONFIG_PATH=/usr/local/lib/pkgconfig:$PKG_CONFIG_PATH
```

### Compilation fails with linking errors
Ensure all development headers are installed (libgtk-4-dev, libglib2.0-dev, etc.)

## Running in Development

```bash
cargo run --release
```

The application will open a GTK4 window with the file sharing interface.

## Building for Distribution

For release builds:

```bash
cargo build --release
strip target/release/ubuntu-quick-share
```

The binary is located at `target/release/ubuntu-quick-share`
