# Getting started

> [简体中文](/Rust-Qt/getting-started/) · [Back to index](index.md)

## Requirements

- **Rust** 1.85+ (MSRV not fixed yet)
- **Qt 6 development kit**
  - macOS: Qt 6.11.2 `macos` (frameworks)
  - Windows: Qt 6.11.2 `msvc2022_64` plus MSVC (VS 18 Insiders / vcvars64)
  - Linux: the include/lib branch exists but is awaiting an Ubuntu VM test
- A Qt 6 SDK directory (`RUST_QT_DIR`)

## As a dependency

Rust-Qt is not on crates.io yet. Use a git dependency:

```toml
[dependencies]
rust-qt = { git = "https://github.com/Silent-Studio-CN/Rust-Qt" }
```

For local development after cloning: `rust-qt = { path = "../Rust-Qt" }`.

## Point to Qt

`build.rs` reads `RUST_QT_DIR` (the old `WEBTOOL_QT_DIR` is also accepted):

```bash
export RUST_QT_DIR="$HOME/Qt/6.11.2/macos"      # macOS
# Windows: default D:/Qt/6.11.2/msvc2022_64
```

- macOS default: `~/Qt/6.11.2/macos`
- Windows default: `D:/Qt/6.11.2/msvc2022_64`

## Build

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
