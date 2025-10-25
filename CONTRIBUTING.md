# Contributing to Ubuntu Quick Share

Thank you for your interest in contributing to Ubuntu Quick Share! This document provides guidelines and instructions for contributing to the project.

## Table of Contents
- [Code of Conduct](#code-of-conduct)
- [How Can I Contribute?](#how-can-i-contribute)
- [Development Setup](#development-setup)
- [Coding Standards](#coding-standards)
- [Pull Request Process](#pull-request-process)
- [Style Guides](#style-guides)

## Code of Conduct

This project and everyone participating in it is governed by our Code of Conduct. By participating, you are expected to uphold this code.

## How Can I Contribute?

### Reporting Bugs
- Use the issue tracker to report bugs
- Follow the bug report template if available
- Include steps to reproduce the issue
- Specify your environment (OS, Rust version, GTK version)

### Suggesting Enhancements
- Use the issue tracker for feature requests
- Explain the enhancement and its use cases
- Consider the project's scope and goals

### Code Contributions
- Fork the repository and create a feature branch
- Implement your changes following coding standards
- Add tests if applicable
- Update documentation as needed
- Submit a pull request

## Development Setup

1. Install Rust 1.70+ and GTK4 development libraries:
   ```bash
   # Ubuntu/Debian
   sudo apt-get install libgtk-4-dev libglib2.0-dev
   
   # Fedora
   sudo dnf install gtk4-devel glib2-devel
   ```

2. Clone the repository:
   ```bash
   git clone https://github.com/your-username/ubuntu-quick-share.git
   ```

3. Build the project:
   ```bash
   cd ubuntu-quick-share
   cargo build
   ```

4. Run the application:
   ```bash
   cargo run
   ```

## Coding Standards

### Rust Code
- Use `cargo fmt` to format code before committing
- Use `cargo clippy` to lint code and fix warnings
- Follow Rust naming conventions
- Write documentation for public functions
- Include tests for new functionality

### Git Commit Messages
- Use the imperative mood ("Add feature" not "Added feature")
- Limit the first line to 72 characters or less
- Reference issues and pull requests after a blank line

## Pull Request Process

1. Ensure your branch is up to date with the main branch
2. Make sure all tests pass (`cargo test`)
3. Update documentation as appropriate
4. Squash your commits if necessary
5. Submit your pull request with a clear description
6. Address any feedback provided during the review process

## Style Guides

### Rust Style
- Follow the official Rust style guide
- Use descriptive variable and function names
- Keep functions focused and small when possible
- Document public APIs with rustdoc
- Use proper error handling with Result and Option types

### UI Style
- Follow GTK4 UI patterns
- Use the existing CSS classes for consistency
- Maintain the existing visual design
- Ensure UI elements are accessible

## Questions?

If you have any questions about contributing, feel free to open an issue with the "question" label.