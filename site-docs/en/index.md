# Rust-Qt Documentation

**Rust-Qt** is a Rust binding for Qt 6 Widgets. It keeps Qt class names, Qt method names, QSS and Qt's signal/slot model, so Qt documentation applies directly.

> [简体中文](/Rust-Qt/) · [GitHub repository](https://github.com/Silent-Studio-CN/Rust-Qt)

![Rust-Qt theme_demo](assets/theme_demo.png)

## A short example

```rust
use rust_qt::*;

fn main() {
    QApplication::init();
    QApplication::set_style("Fusion");
    QApplication::set_style_sheet(include_str!("theme.qss"));

    let mut win = QWidget::new();
    win.set_window_title("Hello Rust-Qt");
    win.resize(480, 240);

    let root = QVBoxLayout::new();
    let mut label = QLabel::new("Hello, Qt");
    root.add_widget(&label);

    let mut btn = QPushButton::new("Click me");
    btn.set_object_name("OrangeButton");
    btn.on_clicked(|| println!("clicked!"));
    root.add_widget(&btn);

    win.set_layout(&root);
    win.show();
    QApplication::exec();
}
```

## Documentation map

| Page | Contents |
|---|---|
| [Getting started](getting-started.md) | dependencies, build, Qt path, first window |
| [Core concepts](concepts.md) | Q-prefixed API, wrapper lifetime, QApplication, Deref |
| [Widgets](widgets.md) | all bound widgets and their common methods |
| [Layouts](layouts.md) | QVBoxLayout, QHBoxLayout, QGridLayout |
| [Signals and slots](signals-slots.md) | closure slots, on_clicked / on_text_edited / … |
| [Styling and QSS](styling.md) | Fusion, QSS, theme.qss, object names |
| [QComboBox popup](combo.md) | animation, global speed, scrollbar, hover |
| [Compiling and Qt versions](build-and-test/qt-version.md) | Qt auto-discovery, verified list, forced builds |
| [Testing and verification](build-and-test/testing.md) | matrix, examples, pre-release checks |
| [API Reference](api.md) | complete facade method tables |
| [FAQ](faq.md) | Qt/QSS pitfalls and Windows build notes |
| [Development docs](https://github.com/Silent-Studio-CN/Rust-Qt/tree/main/language/docs) | plan, binding plan, design, rq-gen |

## Status

- Version: **0.0.2 · development (unreleased)**
- Verified: macOS arm64 and Windows 10 x64, **Qt 6.11.2**
- Qt 6 only. Verified: Qt 6.11.2. Qt 6.12 LTS (released 2026-09-30; latest patch 6.12.1) is not yet in the verified matrix.
- The public API does not expose `unsafe`; FFI stays inside the crate.
- Download 0.0.1: [rust-qt on crates.io](https://crates.io/crates/rust-qt) (`cargo add rust-qt@0.0.1`) · [GitHub Release](https://github.com/Silent-Studio-CN/Rust-Qt/releases/tag/v0.0.1) `rust-qt-0.0.1.zip` source package (usable as a path dependency)

## Relationship to the Qt documentation

Rust-Qt is not a separate UI framework. Class names, method names, object names and QSS selectors map directly to Qt:

- [Qt Widgets overview](https://doc.qt.io/qt-6/qtwidgets-index.html)
- [Signals and slots](https://doc.qt.io/qt-6/signalsandslots.html)
- [Qt Style Sheets](https://doc.qt.io/qt-6/stylesheet.html)
- [Object model](https://doc.qt.io/qt-6/object.html)

When reading Qt documentation, the class names are the same; this manual only explains the Rust-side differences.
