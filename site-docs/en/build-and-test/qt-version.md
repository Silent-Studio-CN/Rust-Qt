# Compiling and Qt versions

> [简体中文](/Rust-Qt/build-and-test/qt-version/) · [Back to index](../index.md) · [Testing and verification](testing.md)

> **Version note**: this page documents GitHub `main` (0.0.2 development, **not released yet**). The **0.0.1** crate on crates.io does **not** have the Qt auto-discovery / verified list / force-build logic below; it only reads `RUST_QT_DIR` (and legacy `WEBTOOL_QT_DIR`), and its missing-Qt error may print a misleading macOS path.

## Requirements

- **Rust** 1.85+ (MSRV not fixed yet)
- **Qt 6 development kit** (headers + libraries)
  - macOS: Qt 6.11.2 `macos` (frameworks)
  - Windows: Qt 6.11.2 `msvc2022_64` + MSVC; run `vcvars64.bat` first
  - Linux: include/lib branch exists but is not yet verified on an Ubuntu VM
- Needs `Qt6Core`, `Qt6Gui`, `Qt6Widgets`, `Qt6Svg`

## How build.rs finds Qt

At every build, `build.rs` tries, in order:

1. **Environment variables**: `RUST_QT_DIR` → `WEBTOOL_QT_DIR` → `QTDIR`. If set, that directory is used (it must be the Qt root containing `lib/` and `include/`)
2. **Standard install locations**:
   - macOS: `~/Qt/*/macos`, `~/.local/Qt/*/macos`
   - Windows: `D:/Qt/*/msvc2022_64`, `C:/Qt/*/msvc2022_64`, `%USERPROFILE%/Qt/*/msvc2022_64`
   - Versions are read from directory names; explicit directories also try `mkspecs/qconfig.pri`
3. Read the **verified-version list** `qt-support.txt` and decide

On Windows it also checks that `lib/Qt6Core.lib`, `Qt6Gui.lib`, `Qt6Widgets.lib` and `Qt6Svg.lib` exist.

## Verified-version list

[`qt-support.txt`](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/qt-support.txt) lists tested versions (currently only `6.11.2`):

```text
# Rust-Qt verified Qt versions (one exact version per line)
6.11.2
```

Maintainers only add a version after testing it; adding Qt 6.12 / 8 / 9 later is a one-line change.

## Verified vs unverified

- **A version in the list was found** → build directly, no warning. With multiple installs, the highest verified version is selected
- **Only unlisted versions were found** → fail by default and list everything detected, for example:

  ```text
  Found Qt installation(s), but none is in the verified list.
  Verified Qt versions: 6.11.2
  Detected:
    - Qt 6.12.0 at C:/Qt/6.12.0/msvc2022_64
  These versions have NOT been tested with Rust-Qt and may have unknown bugs.
  ```

  **build.rs does not prompt interactively** (CI/IDE builds have no usable stdin). Once you accept the risk, use an environment variable as confirmation:

  ```bash
  # macOS / Linux
  RUST_QT_ALLOW_UNTESTED=1 cargo build
  ```

  ```powershell
  # Windows PowerShell
  $env:RUST_QT_ALLOW_UNTESTED = "1"
  cargo build
  ```

  The forced build uses the highest detected version and prints:

  ```text
  cargo:warning=Using UNTESTED Qt 6.12.0 at C:/Qt/6.12.0/msvc2022_64 — not in the verified list (6.11.2); unknown bugs are possible.
  ```

- **`RUST_QT_DIR` points at an unverified version** → also fails by default; only builds with a warning when `RUST_QT_ALLOW_UNTESTED=1` is set
- **No Qt found at all** → error with install / `RUST_QT_DIR` guidance

### Bring your own support list

To avoid editing the crate on updates, point `RUST_QT_SUPPORT_FILE` at your own list:

```bash
RUST_QT_SUPPORT_FILE=/path/to/my-qt-support.txt cargo build
```

Same format (one exact version per line, `#` comments). It will not be overwritten by updates; if you add untested versions, the consequence is yours.

### Check the selected version

The build script writes the chosen version to the compile-time env variable `RUST_QT_VERSION`; read it in `build.rs` or with `option_env!("RUST_QT_VERSION")`.

## Platform builds

```bash
cargo build
cargo run --example theme_demo
```

- **macOS**: install Qt 6.11.2 → macOS via Qt Online Installer; usually auto-detected at `~/Qt/6.11.2/macos`
- **Windows**: install Qt 6.11.2 → **MSVC 2022 64-bit** (not MinGW), and build from an x64 MSVC developer prompt (after `vcvars64.bat`):
  ```bat
  call "C:/Program Files/Microsoft Visual Studio/2022/Community/VC/Auxiliary/Build/vcvars64.bat"
  set RUST_QT_DIR=D:/Qt/6.11.2/msvc2022_64
  set PATH=D:/Qt/6.11.2/msvc2022_64/bin;%PATH%
  cargo build
  ```
- **Linux**: unverified; add the version to the list only after confirming compatibility

## Common build errors

| Error | Meaning / action |
|---|---|
| `Qt 6 development kit not found` | Qt is not installed or not in a scanned location; install Qt 6 or set `RUST_QT_DIR` |
| `Found Qt installation(s), but none is in the verified list` | Unverified version; use `RUST_QT_ALLOW_UNTESTED=1` or add it to a support list |
| `RUST_QT_DIR is set to '…', but that directory does not exist` | Wrong path; point at the Qt root, not `bin/` or `lib/` |
| `Qt directory '…' is missing Qt6Widgets.lib in lib/` | Incomplete Qt kit, or wrong MinGW/directory |
| `error: failed to run custom build command for rust-qt` | Cargo prints build-script output first; the real reason is after `panicked at build.rs` |

See [FAQ](../faq.md) for QSS/widget issues.
