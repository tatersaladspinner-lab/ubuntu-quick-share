# CRUSH Configuration - Rust GTK Edition

## Build & Development Commands

```bash
cargo build              # Debug build
cargo build --release   # Release build  
cargo run              # Run application
cargo check            # Check for compilation errors
cargo fmt              # Format code (run before commits)
cargo clippy           # Lint code for best practices
```

## Code Style Guidelines

### Imports & Organization
- Order imports: std, external crates, then local modules
- Group related imports together
- Use absolute paths for modules

### Naming Conventions
- Structs/Enums: PascalCase (e.g., `Device`, `TransferStatus`)
- Functions/variables: snake_case (e.g., `create_header`, `on_same_network`)
- Constants: UPPER_SNAKE_CASE (e.g., `APP_ID`)
- Private fields use `_` prefix only when unused

### Error Handling
- Use `Result<T, E>` for fallible operations
- Return early with `?` operator in functions returning Result
- Panic only for unrecoverable errors or logic bugs
- Always provide context in error messages

### Rust-specific Patterns
- Use `RefCell<T>` for interior mutability in UI state
- Use `Rc<RefCell<T>>` for shared mutable state in GTK callbacks
- Leverage Rust's ownership system; avoid unnecessary clones
- Use closures for GTK signal handlers
- Prefer `&str` over `String` for function parameters

### Module Organization
- One logical component per file in `src/ui/`
- Public APIs clearly marked with `pub`
- Private implementation details remain private
- `src/ui/mod.rs` declares and re-exports submodules

### GTK4 Conventions
- Use builder pattern for widget creation: `Widget::builder().property(value).build()`
- Call `.set_property()` for dynamic properties
- Connect signals with `.connect_*()` methods
- Use `prelude::*` for commonly needed traits
- Always call `.set_child()` or `.append()` to add widgets to containers

### Type System
- Use enums for fixed states (e.g., `TransferStatus`, `DeviceType`)
- Implement `derive` traits: `Clone`, `Copy` where appropriate
- Use `serde` for serialization with `#[serde(rename)]` for JSON keys

## Project Structure

- `src/main.rs` - Application entry, window setup, state management
- `src/types.rs` - Core data types and enums
- `src/device.rs` - Device discovery and management
- `src/transfer.rs` - File transfer logic (async with Tokio)
- `src/ui/` - GTK UI components
- `resources/style.css` - Dark theme styling

## Dependencies

- **gtk4** - GUI framework
- **glib** - GTK utilities
- **tokio** - Async runtime for transfer simulation
- **serde/serde_json** - Serialization
- **chrono** - Time/date utilities
- **uuid** - Unique identifiers
- **rand** - Random number generation

## Development Notes

- GTK4 requires development libraries (libgtk-4-dev on Ubuntu)
- Application runs on localhost:3000 (legacy from web version)
- Transfer simulation uses random 80% success rate
- UI state managed with `RefCell` for GTK callbacks
