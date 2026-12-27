# Getting started

> [简体中文](/Rust-Qt/getting-started/) · [Back to index](index.md)

> **Version note**: the dependency snippet below uses **0.0.1**, the current crates.io release. Qt auto-discovery / verified list / forced builds are new in main (**0.0.2 development**); see [Compiling and Qt versions](build-and-test/qt-version.md).

## Requirements

- **Rust** 1.85+ (MSRV not fixed yet)
- **Qt 6 development kit**
  - macOS: Qt 6.11.2 `macos` (frameworks)
  - Windows: Qt 6.11.2 `msvc2022_64` plus MSVC (VS 18 Insiders / vcvars64)
  - Linux: the include/lib branch exists but is awaiting an Ubuntu VM test
- A Qt 6 SDK directory (`RUST_QT_DIR`)

## As a dependency

```bash
cargo add rust-qt@0.0.1
```

or in Cargo.toml:

```toml
[dependencies]
rust-qt = "0.0.1"
```

Source / local development can still use a git or path dependency.

## Let the build find Qt

A Qt 6 development kit is required. `build.rs` uses `RUST_QT_DIR` first (legacy `WEBTOOL_QT_DIR` / `QTDIR` are also accepted); otherwise it scans common Qt install locations and checks the verified-version list. If it only finds an unverified version, the build is refused and suggests `RUST_QT_ALLOW_UNTESTED=1` to force it.

See **[Compiling and Qt versions](build-and-test/qt-version.md)** for the full rules, support list, force flag and Windows / macOS steps.

> The current crates.io release **0.0.1** does not have auto-discovery / support-list / force-build logic; it only accepts `RUST_QT_DIR` manually.

## Build

See [Compiling and Qt versions](build-and-test/qt-version.md) for full requirements and error handling.

```bash
cargo build --example smoke
cargo run --example smoke        # click the button: the terminal prints clicked!
cargo run --example theme_demo   # full QSS / combo demo
```

On Windows, enter the MSVC environment first (`vcvars64.bat`):

```bat
call "C:/Program Files/Microsoft Visual Studio/18/Insiders/VC/Auxiliary/Build/vcvars64.bat"
set RUST_QT_DIR=D:/Qt/6.11.2/msvc2022_64
set PATH=D:/Qt/6.11.2/msvc2022_64/bin;%PATH%
cargo run --example theme_demo
```

`build.rs` compiles `cpp/qtshim.cpp` and links QtCore / QtGui / QtWidgets / QtSvg. One Qt 6.11 requirement: MSVC needs `/Zc:__cplusplus` (build.rs already sets it).

## First window

```rust
use rust_qt::*;

fn main() {
    QApplication::init();
    QApplication::set_style("Fusion");       // one QStyle on every OS

    let mut win = QWidget::new();
    win.set_window_title("Hello Rust-Qt");
    win.resize(480, 240);

    let root = QVBoxLayout::new();
    root.set_margins(20, 20, 20, 20);
    root.set_spacing(10);

    root.add_widget(&QLabel::new("Hello, Qt"));
    let mut btn = QPushButton::new("Click me");
    btn.on_clicked(|| println!("clicked!"));
    root.add_widget(&btn);

    win.set_layout(&root);
    win.show();
    QApplication::exec();
}
```

Continue with [Core concepts](concepts.md).
