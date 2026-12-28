# Development

This document explains how to work on Copy for AI locally.

## Current status

The converter library (`crates/core`) and the CLI (`apps/cli`) are in place. The desktop app has not been started.

## Requirements

- [Rust](https://rustup.rs) (stable)
- On Windows, the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the "Desktop development with C++" workload

Planned stack:

- Tauri v2
- Rust
- React
- TypeScript
- Python converter sidecar

## Branch workflow

Create a feature branch for each change:

```bash
git checkout main
git pull origin main
git checkout -b feature/my-change
```

Commit with a clear message:

``git commit -m "feat: add clipboard copy command"``

Push the branch:

``git push -u origin feature/my-change``

Open a pull request into ``main``.

### Pull request checks

Every pull request should pass:

- Formatting
- Linting
- Tests
- Build

These checks will be expanded as the project grows.


## Running the CLI

```bash
cargo run -p copy-for-ai -- copy ./examples/example.md
cargo run -p copy-for-ai -- convert ./examples/example.md
```
Running tests

``cargo test``

The clipboard test is skipped by default because it replaces your clipboard contents. To run it:

``cargo test -- --ignored``

Formatting

``cargo fmt``

Linting
```
cargo clippy --all-targets --all-features
```

## Releasing

1. Set the new version in `apps/cli/Cargo.toml` and `crates/core/Cargo.toml`, and run `cargo check` to update `Cargo.lock`.
2. In `CHANGELOG.md`, move the entries under "Unreleased" to a section such as `## 0.2.0 - 2027-01-31`.
3. Merge these changes into `main`.
4. Tag `main` and push the tag:

   ```bash
   git tag v0.2.0
   git push origin v0.2.0
   ```

GitHub then builds the Windows zip and creates a draft release. Try the download, then publish the draft.

To build the zip locally, run `./scripts/package-windows.ps1` in PowerShell 7. It is created in `dist`.
