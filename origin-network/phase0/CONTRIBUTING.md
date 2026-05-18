# Contributing to The Origin Network

Thank you for considering contributing to The Origin Network! We welcome
contributions from the community.

## How to Contribute

1. Fork the repository on GitHub.
2. Clone your fork locally.
3. Create a branch for your feature or bugfix.
4. Make your changes.
5. Ensure your code passes tests and linters.
6. Commit your changes with a clear and descriptive message.
7. Push your branch to your fork.
8. Open a pull request against the `main` branch of this repository.

## Development Setup

### Prerequisites

- Rust (latest stable) - https://www.rust-lang.org/tools/install
- Node.js (>=18) and npm - https://nodejs.org/
- Git

### Building

```bash
# Clone the repository
git clone https://github.com/origin-network/phase0.git
cd phase0

# Build the Rust core
cargo build --release

# Build the TypeScript bindings
cd bindings/ts
npm install
npm run build
```

### Testing

```bash
# Run Rust tests
cargo test

# Run TypeScript tests
cd bindings/ts
npm test
```

## Code Style

### Rust
We follow the [Rust Rustfmt](https://github.com/rust-lang-nursery/rustfmt) defaults.
Run `cargo fmt` to format your code.

### TypeScript
We use [Prettier](https://prettier.io/) with the default configuration.
Run `npm run format` to format your code.

## Reporting Issues

Please use the [issue tracker](https://github.com/origin-network/phase0/issues)
to report bugs or request features. Include as much detail as possible.

## License

By contributing, you agree that your contributions will be licensed under the
dual MIT/Apache-2.0 license of this project.
