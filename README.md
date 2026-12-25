# Rust-Qt

**Rust-Qt — Rust bindings for Qt.** 让 Rust 开发者用最优雅的方式写出漂亮的 Qt 桌面应用。

A small, hand-written **Qt 6 Widgets** binding for Rust. Not a binding for QML. Q-prefixed widgets, Qt-style signal/slot idiom, the same QSS you already know, and only the API surface this project needs.

> Status: **0.1 · alpha**. This is a working minimal binding used by the WebTool Rust-Qt demo; coverage is intentionally partial.

## Why a new binding?

The mature Rust/Qt projects are QML-first:

- **cxx-qt** — great QObject/QML/CMake integration, but no QWidgets API
- **qmetaobject-rs** — QML-oriented
- **qtrs** — a young Qt6 Widgets binding
- **qt_widgets / rust-qt-binding-generator** — Qt5 era

There is still a gap for a small, readable, **QWidgets-first** Rust binding built around Qt's signal/slot model. Rust-Qt is that experiment: we bind only what we use, understand every line, and stay free to follow the Qt idioms rather than force Rust idioms on top of Qt.

## Principles

- **Qt should feel like Qt**: `QPushButton`, `QLabel`, `QLineEdit`, `QVBoxLayout`, object names, QSS, signal/slot.
- **Slots are first-class**: connect a Rust closure/method to a signal with the Qt-style `on_clicked`, `on_text_edited`, `on_toggled` names.
- **Safe on the outside, raw inside**: public API does not expose `unsafe`; FFI is hidden inside the binding crate.
- **Qt 6 only** — choose a supported Qt version, not a museum piece.
- **Small**: we add classes only when a demo needs them.

## Current coverage (0.1)

- Application: `app_init`, `app_exec`, `app_quit`, application style sheet, window icon
- Widgets: QWidget, QLabel, QPushButton, QLineEdit, QPlainTextEdit, QCheckBox, QSpinBox, QComboBox, QTabWidget, QStackedWidget, QScrollArea, QFrame
- Layouts: QVBoxLayout, QHBoxLayout, QGridLayout
- Signals: clicked, textEdited, textChanged, toggled, valueChanged, currentIndexChanged, currentTabChanged
- Timers: `timer_single_shot`
- QSS: freely use Qt Style Sheets — including the demo's Fluent theme

## Requirements

- Rust 1.85+ (MSRV not fixed yet)
- Qt 6 with development headers/frameworks
- macOS is the primary tested platform (Qt 6.11.2, arm64)

Set `WEBTOOL_QT_DIR` to the Qt installation root if it is not `~/Qt/6.11.2/macos`:

```bash
WEBTOOL_QT_DIR="$HOME/Qt/6.11.2/macos" cargo run --example smoke
```

`build.rs` finds `QtCore/QtGui/QtWidgets/QtSvg` from the Qt framework headers and links them into the Rust binary.

## Example

```rust
use rust_qt as qt;

extern "C" fn clicked(_: *mut std::ffi::c_void) { println!("clicked!"); }

fn main() {
    qt::app_init();
    qt::app_set_style_sheet("QPushButton { border-radius: 4px; }");

    let win = qt::widget_new();
    qt::widget_set_window_title(win, "Rust-Qt");
    qt::widget_resize(win, 420, 220);
    let root = qt::vbox_new();

    let btn = qt::button_new("Click me");
    qt::connect_clicked(btn, Some(clicked));
    qt::layout_add_widget(root, btn);

    qt::widget_set_layout(win, root);
    qt::widget_show(win);
    qt::app_exec();
}
```

The Q-prefixed widget/slot facade is being added on top of the current FFI (see `docs/DESIGN.md`). The FFI layer underneath can already run a complete main window (see the WebTool Rust-Qt demo).

## Roadmap

- [x] Minimal Qt 6 Widgets C++ shim + Rust FFI
- [x] Layouts, core widgets, signals
- [x] QSS theme compatibility (Fluent theme, 10 KB QSS)
- [ ] Q-prefixed widget/slot facade and handle registry
- [ ] Safe ownership model and signal/slot registration
- [ ] QSettings/QFileDialog/QMessageBox and more QtCore/QtGui value types
- [ ] Windows/Linux build instructions
- [ ] Custom paint hooks (QPainter)
- [ ] Documentation site / API reference

## License

MIT OR Apache-2.0.

This project is part of the SilentStudio experiments around making Qt first-class from other languages (see JQt, the Java counterpart).
