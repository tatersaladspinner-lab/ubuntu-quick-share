# Architecture Overview

## Application Flow

```
main.rs
  ├── build_ui()
  │   ├── Create ApplicationWindow
  │   ├── Create main_box (Vertical)
  │   ├── Add header (ui::header)
  │   ├── Add content_box (dynamic)
  │   ├── Add status_bar (ui::statusbar)
  │   └── Initialize with file_selector view
  │
  └── AppState (RefCell<RefCell<...>>)
      ├── selected_device: Option<Device>
      ├── selected_files: Vec<MockFile>
      ├── transfer_status: TransferStatus
      └── logs: Vec<String>
```

## Module Architecture

### Core Modules

**types.rs** - Type definitions
- `DeviceType` enum: Phone, Laptop, Tablet, Desktop
- `Device` struct: id, name, device_type, on_same_network
- `MockFile` struct: name, size, file_type
- `TransferStatus` enum: Idle, Connecting, Transferring, Success, Failed

**device.rs** - Device management
- `get_mock_devices()` - Returns hardcoded list of devices
- Filters devices on same network for UI display

**transfer.rs** - File transfer simulation
- `simulate_transfer()` - Async transfer with status callbacks
- Uses Tokio for async execution
- Random 80% success rate

### UI Modules (src/ui/)

**header.rs** - Title and subtitle
- Static header with app name and description

**statusbar.rs** - Activity logs
- Scrollable log view at bottom of window
- Displays timestamped events

**file_selector.rs** - File selection view
- First screen shown to users
- Button triggers file dialog
- Placeholder for GTK FileChooser integration

**device_list.rs** - Device selection view
- Lists available devices on network
- Filters to devices on same network
- Callbacks on device selection

**staging_view.rs** - Pre-transfer confirmation
- Shows selected device and file list
- File details: name and size
- Start transfer button

**transfer_view.rs** - Transfer progress
- Real-time transfer status display
- Progress bar with percentage
- Status message (Connecting, Transferring, Success, Failed)

## State Management

### AppState Structure

```rust
pub struct AppState {
    pub selected_device: Option<Device>,
    pub selected_files: Vec<MockFile>,
    pub transfer_status: TransferStatus,
    pub logs: Vec<String>,
}
```

**Why RefCell?**
- GTK callbacks require interior mutability
- UI events happen asynchronously
- RefCell provides runtime borrow checking
- Rc<RefCell<AppState>> shared across callbacks

### State Transitions

```
SELECT_FILES
    ↓ (files selected)
SELECT_DEVICE
    ↓ (device selected)
STAGING
    ↓ (start transfer)
TRANSFER → SUCCESS or FAILED
    ↓ (transfer done)
SELECT_FILES (reset)
```

## GTK4 Patterns

### Widget Creation
All widgets use builder pattern:
```rust
let button = Button::builder()
    .label("Text")
    .css_classes(vec!["class-name"])
    .build();
```

### Signal Handling
GTK connects to signals with closures:
```rust
button.connect_clicked(|_| {
    println!("Button clicked");
});
```

### Container Management
Widgets added to containers with `append()`:
```rust
box_container.append(&widget);
```

## Async Operations

**Tokio Integration:**
- Used for transfer simulation delays
- `transfer::simulate_transfer()` is async
- Could be extended for actual network operations

**GLib Event Loop:**
- Main event loop runs GTK/GLib event loop
- Tokio runtime can spawn tasks from GTK callbacks

## Styling

**CSS File:** `resources/style.css`
- Dark theme (gray-900 background)
- Button styling with hover states
- Class-based selectors for consistency

**CSS Classes:**
- `.title-1` - Main title
- `.title-2` - Section titles
- `.subtitle` - Secondary text
- `.heading` - Emphasized text
- `.suggested-action` - Primary action buttons

## Design Philosophy

1. **Separation of Concerns**
   - Types and data in types.rs
   - Business logic in device/transfer.rs
   - UI rendering in ui/ modules
   - State management in main.rs

2. **Rust Ownership**
   - No unsafe code
   - Leverage type system for safety
   - Interior mutability only where needed (RefCell)

3. **GTK4 Best Practices**
   - Use builder pattern for all widgets
   - Follow GTK naming conventions
   - Respect CSS styling separation

4. **Async/Await**
   - Tokio for simulation delays
   - Could extend for real network I/O
   - Non-blocking transfer operations
