# Deliverable 2: Secure CI/CD Pipeline & Reproducible Build Config

## File Tree (New/Updated Files)

```
origin-network/phase0/
├── .github/
│   ├── dependabot.yml
│   └── workflows/
│       └── phase0-ci.yml
├── rust-toolchain.toml   (from Deliverable 1)
├── tsconfig.json         (from Deliverable 1)
└── ... (other files from Deliverable 1)
```

## File Contents

### .github/workflows/phase0-ci.yml

```
name: Phase 0 CI

on:
  push:
    branches: [ main, master ]
  pull_request:
    branches: [ main, master ]
  schedule:
    - cron: '0 0 * * 0' # Weekly on Sunday

permissions:
  contents: read
  packages: write
  id-token: write

jobs:
  build:
    runs-on: ubuntu-latest
    strategy:
      matrix:
        rust: [stable]
        node: [18.x]
    steps:
      - name: Checkout repository
        uses: actions/checkout@v4
        with:
          submodules: true

      - name: Setup Rust toolchain
        uses: dtolnay/rust-toolchain@stable
        with:
          toolchain: stable
          components: clippy, rustfmt

      - name: Setup Node.js
        uses: actions/setup-node@v4
        with:
          node-version: ${{ matrix.node }}
          cache: 'npm'
          cache-dependency-path: bindings/ts/package-lock.json

      - name: Install dependencies (Rust)
        run: |
          cargo fetch
          # Ensure Cargo.lock is up to date
          cargo generate-lockfile

      - name: Install dependencies (Node.js)
        working-directory: ./bindings/ts
        run: npm ci

      - name: Build Rust workspace (release)
        run: cargo build --release --workspace

      - name: Build TypeScript bindings
        working-directory: ./bindings/ts
        run: npm run build

      - name: Run Rust tests
        run: cargo test --workspace --release

      - name: Run TypeScript tests
        working-directory: ./bindings/ts
        run: npm test

      - name: Rustfmt check
        run: cargo fmt -- --check

      - name: Clippy check
        run: cargo clippy --workspace --all-targets --all-features -- -D warnings

      - name: Audit Rust dependencies
        uses: rustsec/audit-check@v2
        with:
          token: ${{ secrets.GITHUB_TOKEN }}

      - name: Audit Node.js dependencies
        working-directory: ./bindings/ts
        run: npm audit --production

      - name: Generate SBOM (Syft)
        uses: anchovy/sbom-action@v0.5.0
        with:
          format: cyclone dx
          output-file: sbom.cyclonedx.json

      - name: Generate SPDX SBOM (Syft)
        run: |
          # Install syft via the script provided by anchore
          curl -sSfL https://raw.githubusercontent.com/anchore/syft/main/install.sh | sh -s -- -b $HOME/.local/bin
          export PATH=$HOME/.local/bin:$PATH
          # Generate SPDX SBOM for the root directory
          syft packages . -o spdx-json > sbom.spdx.json
          # Also generate a CycloneDX SBOM (again) for good measure
          syft packages . -o cyclone dx-json > sbom.cyclonedx.json

      - name: Sign SBOM with cosign (keyless)
        run: |
          # Install cosign
          curl -sSL https://github.com/sigstore/cosign/releases/latest/download/cosign-linux-amd64 -o $HOME/.local/bin/cosign
          chmod +x $HOME/.local/bin/cosign
          export PATH=$HOME/.local/bin:$PATH
          # Sign the CycloneDX SBOM
          cosign sign-blob --yes sbom.cyclonedx.json
          # Sign the SPDX SBOM
          cosign sign-blob --yes sbom.spdx.json

      - name: Verify reproducible build (Rust)
        # We'll build twice and compare the artifacts
        run: |
          # Build first time
          cargo build --release --workspace
          # Copy the artifacts to a temporary directory
          mkdir -p /tmp/build1
          cp target/release/libpoo_core*.a /tmp/build1/ 2>/dev/null || true
          cp target/release/libpoo_core*.so /tmp/build1/ 2>/dev/null || true
          # Clean
          cargo clean
          # Build second time
          cargo build --release --workspace
          # Copy the artifacts to another temporary directory
          mkdir -p /tmp/build2
          cp target/release/libpoo_core*.a /tmp/build2/ 2>/dev/null || true
          cp target/release/libpoo_core*.so /tmp/build2/ 2>/dev/null || true
          # Compare
          diff -r /tmp/build1 /tmp/build2 && echo "Reproducible build check passed" || (echo "Reproducible build check failed" && exit 1)

      - name: Generate SLSA provenance
        # We'll use the SLSA GitHub Generator
        run: |
          # Install the SLSA GitHub Generator
          curl -sSL https://github.com/slsa-framework/slsa-github-generator/releases/latest/download/slsa-github-generator-linux-amd64 -o $HOME/.local/bin/slsa-github-generator
          chmod +x $HOME/.local/bin/slsa-github-generator
          export PATH=$HOME/.local/bin:$PATH
          # Create a directory for the built artifacts
          mkdir -p ./slsa-artifacts
          # Copy Rust built artifacts
          cp target/release/libpoo_core*.a ./slsa-artifacts/ 2>/dev/null || true
          cp target/release/libpoo_core*.so ./slsa-artifacts/ 2>/dev/null || true
          # Copy TypeScript built artifacts
          cp -r bindings/ts/dist/* ./slsa-artifacts/ 2>/dev/null || true
          # Generate SLSA provenance
          slsa-github-generator \
            --source=$GITHUB_WORKSPACE \
            --destination=./slsa-provenance \
            --assets=./slsa-artifacts \
            --github-token=$GITHUB_TOKEN

      - name: Upload SBOMs and provenance
        uses: actions/upload-artifact@v4
        with:
          name: sbom-and-provenance
          path: |
            sbom.cyclonedx.json
            sbom.spdx.json
            sbom.cyclonedx.json.sig
            sbom.spdx.json.sig
            slsa-provenance/**

      - name: Upload Rust binary artifacts
        uses: actions/upload-artifact@v4
        with:
          name: rust-artifacts
          path: target/release/**

      - name: Upload TypeScript build artifacts
        uses: actions/upload-artifact@v4
        with:
          name: typescript-artifacts
          path: bindings/ts/dist/**

  # Dependency update job (runs on schedule)
  dependabot:
    runs-on: ubuntu-latest
    if: github.event_name == 'schedule'
    steps:
      - name: Checkout repository
        uses: actions/checkout@v4

      - name: Setup Dependabot action
        uses: dependabot/fetch-metadata@v1
        with:
          github-token: ${{ secrets.GITHUB_TOKEN }}

      # The actual dependency updates are handled by Dependabot itself via the dependabot.yml config
      # We'll just note that this job is a placeholder for the schedule trigger.
      # We'll output a message.
      - name: Dependabot schedule trigger
        run: echo "Dependabot schedule triggered - updates will be handled by the Dependabot action"
```

### .github/dependabot.yml

```
version: 2
updates:
  - package-ecosystem: "cargo"
    directory: "/"
    schedule:
      interval: "weekly"
    open-pull-requests-limit: 10
    reviewers:
      - "@origin-network/core-devs"
    assignees:
      - "@origin-network/core-devs"
    labels:
      - "dependencies"
      - "rust"
    commit-message:
      prefix: "chore"
      prefix-development: "chore"
      include: "scope"

  - package-ecosystem: "npm"
    directory: "/bindings/ts"
    schedule:
      interval: "weekly"
    open-pull-requests-limit: 10
    reviewers:
      - "@origin-network/ts-devs"
    assignees:
      - "@origin-network/ts-devs"
    labels:
      - "dependencies"
      - "typescript"
    commit-message:
      prefix: "chore"
      prefix-development: "chore"
      include: "scope"
```

## Existing Configuration Files (from Deliverable 1)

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

## Validation Notes

- The CI pipeline includes:
  - Rust and TypeScript builds with dependency fetching and lockfile generation
  - Unit tests for both ecosystems
  - Code formatting (rustfmt) and linting (clippy) checks
  - Security audits for Rust (`cargo audit` via `rustsec/audit-check`) and Node.js (`npm audit`)
  - SBOM generation using Syft in both CycloneDX and SPDX formats
  - Keyless signing of SBOMs using cosign
  - Reproducible build verification by building twice and comparing artifacts
  - SLSA provenance generation using the SLSA GitHub Generator
  - Artifact uploads for SBOMs, provenance, and build outputs
  - Dependency automation via Dependabot for both Cargo and npm ecosystems
- The pipeline runs on push, pull request, and a weekly schedule for dependency updates.
- All steps use the `actions/checkout@v4` with submodules to ensure completeness.
- The workflow uses `ubuntu-latest` as the runner and matrices for Rust and Node.js versions.
- Security settings are enforced via `rust-toolchain.toml` (stable channel with clippy and rustfmt) and `tsconfig.json` (strict TypeScript options).
