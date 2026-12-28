# Development

This document explains how to work on Copy for AI locally.

## Current status

The converter library (`crates/core`), the `copy-for-ai` command, and the right-click menu program (both in `apps/cli`) are in place. The desktop app has not been started. See [Architecture](architecture.md) for how the code is organized.

## Requirements

- [Rust](https://rustup.rs) (stable)
- On Windows, the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the "Desktop development with C++" workload

The desktop app is planned to use Tauri v2, React, and TypeScript.

## Branch workflow

Create a feature branch for each change:

```bash
git checkout main
git pull origin main
git checkout -b feature/my-change
```

Commit with a clear message:

```bash
git commit -m "feat: add clipboard copy command"
```

Push the branch:

```bash
git push -u origin feature/my-change
```

Open a pull request into `main`.

### Pull request checks

Every pull request must pass these checks, on both Linux and Windows:

- Formatting
- Linting
- Tests

CI also checks that the main documentation files exist.

## Running the CLI

```bash
cargo run -p copy-for-ai -- copy ./examples/example.md
cargo run -p copy-for-ai -- convert ./examples/example.md
```

Options go after the `--`, such as `--format text`. See [Settings](settings.md).

## Trying the right-click menu

Build both programs, then add the menu entry. This replaces the entry from an installed release:

```powershell
cargo build --release
.\target\release\copy-for-ai.exe menu install
```

If you have set `CARGO_TARGET_DIR`, the programs are in that folder instead of `target`.

To remove the entry:

```powershell
.\target\release\copy-for-ai.exe menu remove
```

If the keyboard shortcut is on, run `hotkey remove` before you build again, because Windows locks the running program.

See [Windows Integration](windows.md) for how both work.

## Checks

Run these before opening a pull request:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all
```

To fix formatting, run `cargo fmt --all`.

The clipboard test is skipped by default because it replaces your clipboard contents. To run it:

```bash
cargo test -- --ignored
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
