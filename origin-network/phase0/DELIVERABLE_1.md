# Deliverable 1: Repository Structure & Workspace Configuration

## File Tree

```
origin-network/phase0/
├── .gitignore
├── LICENSE
├── CODE_OF_CONDUCT.md
├── SECURITY.md
├── CONTRIBUTING.md
├── Cargo.toml
├── rust-toolchain.toml
├── tsconfig.json
├── ci/
├── crates/
│   └── poo-core/
│       ├── Cargo.toml
│       └── src/
│           └── lib.rs
├── bindings/
│   └── ts/
│       ├── package.json
│       ├── tsconfig.json
│       └── src/
│           └── index.ts
├── docs/
│   └── rfc/
│       └── draft-ietf-opn-poo-v3-00.md
├── legal/
│   ├── README.md
│   └── compliance-baseline.md
├── threat-model/
│   └── threat-model.md
└── scripts/
```

## File Contents

### .gitignore

```
# Byte-compiled / optimized / DLL files
__pycache__/
*.py[cod]
*$py.class

# C extensions
*.so

# Distribution / packaging
.Python
build/
develop-eggs/
dist/
downloads/
eggs/
.eggs/
lib/
lib64/
parts/
sdist/
var/
wheels/
share/python-wheels/
*.egg-info/
.installed.cfg
*.egg

# PyInstaller
#  Usually these files are written by a python script from a temporary
#  directory before pyinstaller.exe is run, so they are not present in the
#  distribution. However, if you want to keep the temporary files used by
#  pyinstaller.exe, then uncomment the following line.
# *.manifest
# *.spec

# Installer logs
pip-log.txt
pip-delete-this-directory.txt

# Unit test / coverage reports
htmlcov/
.tox/
.nox/
.coverage
.coverage.*
.cache
nosetests.xml
coverage.xml
*.cover
*.py,cover
.hypothesis/
.pytest_cache/

# Environments
.env
.venv
env/
venv/
ENV/
env.bak/
venv.bak/

# IDE
.vscode/
.idea/
*.swp
*.swo
*~

# OS
.DS_Store
Thumbs.db

# Rust
target/
**/*.rs.bk
Cargo.lock

# Node.js
node_modules/
npm-debug.log*
yarn-debug.log*
yarn-error.log*
pnpm-debug.log*

# Build outputs
dist/
build/
*.tsbuildinfo

# Misc
*.log
*.bak
*.tmp
*.temp
*.swp
*~
.idea
*.iml
*.class
*.log
*.cache
*.aux
*.lof
*.lot
*.out
*.toc
*.lof
*.lot
*.out
*.toc
*.aux
*.lof
*.lot
*.out
*.toc
*.synctex.gz
*.fdb_latexmk
*.fls
*.lof
*.lot
*.out
*.toc
*.lof
*.lot
*.out
*.toc
```

### LICENSE

```
                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   Copyright [2026] [The Origin Network]

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.




                                 MIT License
                                       Copyright (c) 2026 The Origin Network

   Permission is hereby granted, free of charge, to any person obtaining a copy
   of this software and associated documentation files (the "Software"), to deal
   in the Software without restriction, including without limitation the rights
   to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
   copies of the Software, and to permit persons to whom the Software is
   furnished to do so, subject to the following conditions:

   The above copyright notice and this permission notice shall be included in all
   copies or substantial portions of the Software.

   THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
   IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
   FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
   AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
   LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
   FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
   DEALINGS IN THE SOFTWARE.

```

### CODE_OF_CONDUCT.md

# Contributor Covenant Code of Conduct

## Our Pledge

We as members, contributors, and leaders pledge to make participation in our
community a harassment-free experience for everyone, regardless of age, body
size, visible or invisible disability, ethnicity, sex characteristics, gender
identity and expression, level of experience, education, socio-economic status,
nationality, personal appearance, race, religion, or sexual identity
and orientation.

We pledge to act and interact in ways that contribute to an open, welcoming,
diverse, inclusive, and healthy community.

## Our Standards

Examples of behavior that contributes to a positive environment for our
community include:

* Demonstrating empathy and kindness toward other people
* Being respectful of differing opinions, viewpoints, and experiences
* Giving and gracefully accepting constructive feedback
* Accepting responsibility and apologizing to those affected by our mistakes,
  and learning from the experience
* Focusing on what is best not just for us as individuals, but for the
  overall community

Examples of unacceptable behavior include:

* The use of sexualized language or imagery, and sexual attention or
  advances of any kind
* Trolling, insulting or derogatory comments, and personal or political attacks
* Public or private harassment
* Publishing others' private information, such as a physical or electronic
  address, without explicit permission
* Other conduct that could reasonably be considered inappropriate in a
  professional setting

## Enforcement Responsibilities

Community leaders are responsible for clarifying and enforcing our standards of
acceptable behavior and will take appropriate and fair corrective action in
response to any behavior that they deem inappropriate, threatening, offensive,
or harmful.

Community leaders have the right to remove, edit, or reject comments, commits,
code, wiki edits, issues, and other contributions that are not aligned with
this Code of Conduct, and will communicate reasons for moderation decisions
when appropriate.

## Scope

This Code of Conduct applies within all community spaces, and also applies
when an individual is officially representing the community in public spaces.
Examples of representing our community include using an official email
address, posting via an official social media account, or acting as an appointed
representative at an online or offline event.

## Enforcement

Instances of abusive, harassing, or otherwise unacceptable behavior may be
reported to the community leaders responsible for enforcement at
https://github.com/origin-network/phase0/issues/contact.
All complaints will be reviewed and investigated promptly and fairly.

All community leaders are obligated to respect the privacy and security of
the reporter of any incident.

## Attribution

This Code of Conduct is adapted from the Contributor Covenant, version 2.0,
available at
https://www.contributor-covenant.org/version/2/0/code_of_conduct.html.

For answers to common questions about this code of conduct, see the FAQ at
https://www.contributor-covenant.org/faq.

```

### SECURITY.md

# Security Policy

## Reporting a Vulnerability

Please report suspected security vulnerabilities in private via email to
security@origin-network.org. Do not disclose security vulnerabilities
publicly until they have been addressed by the maintainers.

## Supported Versions

We release patches for the latest version. For information about which versions
are currently being supported with security updates, please check the
[releases page](https://github.com/origin-network/phase0/releases).

## How We Handle Vulnerability Reports

When a vulnerability is reported, we will:

1. Acknowledge receipt of the report within 48 hours.
2. Investigate the issue and determine its validity and severity.
3. Coordinate with the reporter to ensure they are informed of progress.
4. Develop a fix and test it thoroughly.
5. Release a patch in a timely manner.
6. Credit the reporter (if desired) in our release notes.

We appreciate your help in keeping the Origin Network secure.

```

### CONTRIBUTING.md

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

```

### Cargo.toml (Workspace Root)

```
[workspace]
members = [
    "crates/poo-core",
    # Add other crates here as they are created
]

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "MIT OR Apache-2.0"
authors = ["The Origin Network Contributors <dev@origin-network.org>"]
repository = "https://github.com/origin-network/phase0"
description = "The Origin Network v3.0 - Proof of Origin Core Cryptographic SDK"
keywords = ["cryptography", "provenance", "zero-knowledge", "attestation"]
categories = ["cryptography", "no-std"]

[workspace.dependencies]
# Workspace-wide dependencies (if any)
# Example: serde = { version = "1.0", features = ["derive"] }

[profile.release]
strip = true
lto = true
codegen-units = 1
panic = "abort"
incremental = false
```

### rust-toolchain.toml

```
[toolchain]
channel = "stable"
targets = ["wasm32-unknown-unknown"]
components = ["clippy", "rustfmt"]
```

### tsconfig.json (Root)

```
{
  "files": [],
  "references": [
    { "path": "./bindings/ts" }
  ],
  "compilerOptions": {
    "composite": true,
    "strict": true,
    "noImplicitAny": true,
    "strictBindCallApply": true,
    "strictFunctionTypes": true,
    "strictPropertyInitialization": true,
    "strictNullChecks": true,
    "useUnknownInCatchVariables": true,
    "alwaysStrict": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "exactOptionalPropertyTypes": true,
    "noImplicitReturns": true,
    "noFallthroughCasesInSwitch": true,
    "moduleResolution": "node",
    "allowSyntheticDefaultImports": true,
    "esModuleInterop": true,
    "forceConsistentCasingInFileNames": true,
    "skipLibCheck": true,
    "sourceMap": true,
    "outDir": "./dist",
    "removeComments": false,
    "preserveConstEnums": true
  }
}
```

### crates/poo-core/Cargo.toml

```
[package]
name = "poo-core"
version = "0.1.0"
edition = "2021"
license = "MIT OR Apache-2.0"
authors = ["The Origin Network Contributors <dev@origin-network.org>"]
repository = "https://github.com/origin-network/phase0"
description = "Proof of Origin v3.0 Core Cryptographic Library"
keywords = ["cryptography", "provenance", "ed25519", "hash", "zero-knowledge"]
categories = ["cryptographic-primitives", "no-std"]
documentation = "https://docs.origin-network.org/poo-core"
readme = "../../README.md"

[features]
default = ["std"]
std = []
# Enable no_std by default? We'll make std optional.
# For no_std, we disable features that require std.

[dependencies]
# Cryptographic primitives
ed25519-dalek = { version = "2.0.0", features = ["serde"] }
# For constant-time operations
subtle = { version = "2.5.0", features = ["constant_time_eq"] }
# For error handling
thiserror = { version = "1.0.0", features = ["std"] }
# For serialization (optional)
serde = { version = "1.0", features = ["derive"], optional = true }
# For randomness in testing (only in dev)
rand = { version = "0.8.0", optional = true }

[dev-dependencies]
# For property-based testing
proptest = { version = "1.4.0" }
# For tracing in tests
tracing = { version = "0.1.0", optional = true }
tracing-subscriber = { version = "0.3.0", optional = true }

[profile.release]
strip = true
lto = true
codegen-units = 1
panic = "abort"
incremental = false
# Optimize for size
opt-level = "z"

[profile.dev]
# Enable overflow checks and debug assertions
overflow-checks = true
debug = true

[profile.test]
inherits = "dev"

[profile.bench]
inherits = "release"
```

### bindings/ts/package.json

```
{
  "name": "@origin-network/poo-bindings",
  "version": "0.1.0",
  "description": "TypeScript bindings for The Origin Network Proof of Origin v3.0",
  "main": "dist/index.js",
  "types": "dist/index.d.ts",
  "scripts": {
    "build": "tsc",
    "test": "jest",
    "format": "prettier --write \"src/**/*.ts\"",
    "lint": "eslint \"src/**/*.ts\""
  },
  "keywords": [
    "cryptography",
    "provenance",
    "origin-network",
    "poo"
  ],
  "author": "The Origin Network Contributors <dev@origin-network.org>",
  "license": "MIT OR Apache-2.0",
  "repository": {
    "type": "git",
    "url": "https://github.com/origin-network/phase0.git",
    "directory": "bindings/ts"
  },
  "bugs": {
    "url": "https://github.com/origin-network/phase0/issues"
  },
  "homepage": "https://github.com/origin-network/phase0#readme",
  "devDependencies": {
    "@types/jest": "^29.5.0",
    "@types/node": "^20.0.0",
    "@typescript-eslint/eslint-plugin": "^6.0.0",
    "@typescript-eslint/parser": "^6.0.0",
    "eslint": "^8.0.0",
    "jest": "^29.5.0",
    "prettier": "^3.0.0",
    "typescript": "^5.0.0"
  },
  "dependencies": {
    "@napi-rs/cli": "^2.0.0"
  }
}
```

### bindings/ts/tsconfig.json

```
{
  "extends": "../../tsconfig.json",
  "compilerOptions": {
    "composite": true,
    "outDir": "../../dist/bindings/ts",
    "rootDir": "./src",
    "declaration": true,
    "declarationMap": true,
    "sourceMap": true,
    "removeComments": false,
    "preserveConstEnums": true,
    "emitDecoratorMetadata": true,
    "experimentalDecorators": true
  },
  "include": [
    "src/**/*"
  ],
  "exclude": [
    "node_modules",
    "dist",
    "**/*.test.ts",
    "**/*.spec.ts"
  ]
}
```
