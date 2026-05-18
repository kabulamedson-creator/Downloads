# Phase 0 Validation Commands

Copy and paste the following commands to validate that all deliverables have been correctly generated and meet the basic requirements.

## 1. Verify Rust workspace builds
```bash
cargo build --release --workspace
```

## 2. Verify Rust tests pass
```bash
cargo test --workspace --release
```

## 3. Verify TypeScript bindings build and test
```bash
cd bindings/ts
npm ci
npm run build
npm test
```

## 4. Check for any clippy warnings
```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## 5. Check for any rustfmt issues
```bash
cargo fmt -- --check
```

## 6. Verify dependency audits pass (no high-severity findings)
```bash
cargo audit
cd ../bindings/ts
npm audit --production
```

## 7. Verify SBOM generation and signing works (check CI script presence)
```bash
ls -la .github/workflows/phase0-ci.yml
```

## 8. Verify reproducible build step is present in CI
```bash
grep -A 20 "Verify reproducible build" .github/workflows/phase0-ci.yml
```

## 9. Verify SLSA provenance step is present in CI
```bash
grep -A 20 "Generate SLSA provenance" .github/workflows/phase0-ci.yml
```

## 10. Verify Dependabot configuration is present
```bash
ls -la .github/dependabot.yml
```

## 11. Verify threat model document exists
```bash
ls -la threat-model/threat-model.md
```

## 12. Verify RFC draft exists
```bash
ls -la docs/rfc/draft-ietf-opn-poo-v3-00.md
```

## 13. Verify legal documents exist
```bash
ls -la legal/README.md
ls -la legal/compliance-baseline.md
```

## 14. Verify all required configuration files from Deliverable 1 exist
```bash
ls -la .gitignore LICENSE CODE_OF_CONDUCT.md SECURITY.md CONTRIBUTING.md Cargo.toml rust-toolchain.toml tsconfig.json
```

## 15. Verify PoO core source exists
```bash
ls -la crates/poo-core/src/lib.rs
```

## 16. Verify TypeScript bindings source exists
```bash
ls -la bindings/ts/src/index.ts
```

## 17. Verify deliverable summary files exist (optional)
```bash
ls -la DELIVERABLE_1.md DELIVERABLE_2.md DELIVERABLE_3.md DELIVERABLE_4.md DELIVERABLE_5.md DELIVERABLE_6.md DELIVERABLE_7.md
```

## Expected Outcomes

All commands should exit with a status code of 0 (success). Any failures indicate issues that must be resolved before considering Phase 0 complete.

## Notes

- These validation commands are designed to be run from the root of the `origin-network/phase0` directory.
- Some commands (like `cargo test` and `npm test`) may take several minutes to complete.
- If any command fails, consult the relevant deliverable documentation for troubleshooting guidance.