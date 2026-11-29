# Building and Running radwio

radwio is a standard Cargo workspace and builds natively on **Linux**, **Windows**, and **macOS**. CI verifies Linux and Windows on every push and pull request.

## Prerequisites

| Platform | Requirements |
|:---|:---|
| Linux | Rust 1.80+, `pkg-config`, X11/Wayland development headers (`libx11-dev`, `libwayland-dev` on Debian/Ubuntu), `libudev-dev`, `libasound2-dev` |
| Windows | Rust 1.80+ (MSVC toolchain) and **Visual Studio Build Tools** with the "C++ build tools" workload (SQLite is compiled from source via `rusqlite`'s `bundled` feature) |
| macOS | Rust 1.80+ and Xcode Command Line Tools |

Install Rust from [rustup.rs](https://rustup.rs/). Check your toolchain with:

```bash
rustc --version
cargo --version
```

## Quick start

From the repository root:

```bash
# Debug build and launch
cargo run -p radwio-app --bin radwio

# Optimised build and launch
cargo run --release -p radwio-app --bin radwio
```

Convenience scripts are provided in `scripts/`:

```bash
# Linux / macOS
./scripts/run.sh

# Windows PowerShell
.\scripts\run.ps1
```

Both scripts build the release binary and launch it from the repository root.

## Verify the workspace

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release --workspace
```

The end-to-end simulation and persistence test can be run on its own:

```bash
cargo test -p radwio-app --test simulation_flow
```

## Database location

The SQLite database is stored in a writable per-user location so the app also works when installed under a read-only directory (typical on Windows):

- **Windows:** `%LOCALAPPDATA%\radwio\radwio.db`
- **Linux:** `$XDG_DATA_HOME/radwio/radwio.db` or `$HOME/.local/share/radwio/radwio.db`
- **macOS:** `$HOME/Library/Application Support/radwio/radwio.db`
- Any existing `./radwio.db` is reused so older installations keep their data.

Set `RADWIO_DB` to override the location:

```bash
# Linux / macOS
RADWIO_DB=/tmp/my-radwio.db cargo run -p radwio-app --bin radwio

# Windows PowerShell
$env:RADWIO_DB = 'D:\data\radwio.db'
cargo run -p radwio-app --bin radwio
```

The active path is logged at startup and can also be changed in **Settings** in the app.

## Serial hardware (Wio-E5)

- **Linux:** port discovery via `/sys/class/tty` and a native POSIX termios transport. Your user must be in `dialout` or `uucp` to access `/dev/ttyUSB*` / `/dev/ttyACM*` without root.
- **Windows:** COM-port discovery and I/O via the `serialport` crate (e.g. `COM3`). No extra driver is required beyond the board's USB-serial driver.
- **macOS:** POSIX serial transport is available; automatic port discovery currently returns no entries.

All physical RF transmission remains guarded by the regional-band and antenna confirmation flow in the UI.

## Release binaries

Pushing a tag beginning with `v` (for example `v0.1.0`) triggers `.github/workflows/release.yml`. It builds on both `ubuntu-latest` and `windows-latest` and attaches two archives to the GitHub Release:

- `radwio-linux-x86_64.tar.gz` — `radwio`, `LICENSE`, `README.md`, `BUILDING.md`
- `radwio-windows-x86_64.zip` — `radwio.exe`, `LICENSE`, `README.md`, `BUILDING.md`

You can also run the workflow manually from the Actions tab and provide a tag name.

To package a Linux build locally:

```bash
cargo build --release -p radwio-app --bin radwio
mkdir -p dist/staging
cp target/release/radwio LICENSE README.md docs/BUILDING.md dist/staging/
tar -czf dist/radwio-linux-x86_64.tar.gz -C dist/staging .
rm -rf dist/staging
(cd dist && sha256sum radwio-linux-x86_64.tar.gz > SHA256SUMS)
```

`dist/` is gitignored; CI produces the matching Windows archive natively on a Windows runner.

## Troubleshooting

- **`cc` / linker errors on Windows:** install Visual Studio Build Tools with the C++ workload, then restart the terminal.
- **X11/Wayland headers missing on Linux:** install the development packages listed above (package names vary by distribution).
- **No ports listed:** check the USB cable/driver and serial permissions (Linux groups, as above). The simulator, analytics, and CSV import work without hardware.
- **Database errors at startup:** confirm the parent directory of `RADWIO_DB` exists and is writable.
