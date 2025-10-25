# AGENTS.md for ubuntu-quick-share

## Build/Lint/Test Commands
- Build: `cargo build` (debug) or `cargo build --release`
- Lint: `cargo clippy`
- Format: `cargo fmt`
- Test all: `cargo test`
- Run single test: `cargo test <test_name>` (e.g., `cargo test test_frame_encoding`)
- Check: `cargo check`

## Code Style Guidelines
- **Imports**: Use explicit imports (e.g., `use std::collections::HashMap;`). Group std, external crates, then local modules.
- **Formatting**: Run `cargo fmt` before commits. Use 4-space indentation, trailing commas in multi-line lists.
- **Types**: Use explicit types where possible. Derive common traits (Debug, Clone, Serialize/Deserialize).
- **Naming Conventions**: snake_case for functions/variables, PascalCase for types/structs/enums. Descriptive names (e.g., `TransferStatus`).
- **Error Handling**: Use `Result<T, E>` or `anyhow::Result<T>`. Define custom errors with `thiserror`. Avoid panics; use `expect`/`unwrap` only in tests.
- **Comments**: Add doc comments for public APIs (///). Inline comments for complex logic.
- **Other**: Follow Rust idioms. Use async/await for I/O. No Cursor rules or Copilot instructions present.