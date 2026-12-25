# Rust-Qt

**Rust-Qt — Rust bindings for Qt.** 让 Rust 开发者用最优雅的方式写出漂亮的 Qt 桌面应用。

Rust-Qt is a Rust binding for **Qt 6 Widgets**. It exists to fill a gap left by QML-first Rust/Qt projects: Rust users deserve first-class access to the classic Qt Widgets toolkit — Q-prefixed widgets, Qt-style signal/slot, and the same QSS you already know.

Rust-Qt is developed in the open and is dogfooded by **WebTool 8.0** — a network diagnostics desktop tool written in Rust with a Qt Widgets interface. We built Rust-Qt because WebTool had to be written in Rust while keeping a real Qt Widgets UI and full control over every pixel. Every part of the binding is exercised by that real application: from window shell to QSS themes and background work.

> Status: **0.1 · alpha**. The API is growing with WebTool; the goal is a proper Rust Qt Widgets binding, not a toy.

## The gap

The mature Rust/Qt projects are QML-first:

- **cxx-qt** — great QObject/QML/CMake integration, but no QWidgets API
- **qmetaobject-rs** — QML-oriented
- **qtrs** — a young Qt6 Widgets binding by the community (builder-style API); a related experiment
- **qt_widgets / rust-qt-binding-generator** — Qt5 era, effectively dead

Qt itself ships official C++ and Python (PySide) bindings — no official Rust binding. There is still a gap for a **Qt 6 Widgets-first**, QSS-aware Rust binding built around Qt's signal/slot model. Rust-Qt is that project.

## Principles

- **Qt should feel like Qt**: `QPushButton`, `QLabel`, `QLineEdit`, `QVBoxLayout`, object names, QSS, signal/slot.
- **Slots are first-class**: connect a Rust closure/method to a signal with Qt-style `on_clicked`, `on_text_edited`, `on_toggled` names.
- **Safe on the outside, raw inside**: the public API does not expose `unsafe`; FFI stays inside the binding crate.
- **Qt 6 only** — target a supported Qt version, not a museum piece.
- **Demand-driven**: WebTool is the first consumer. Start with what it needs, then broaden the binding for the ecosystem.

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

The Q-prefixed widget/slot facade is being added on top of the current FFI (see `docs/DESIGN.md`). The FFI layer underneath can already run the complete WebTool Rust-Qt window — including QSS theme, tabs, inputs and actions.

## Roadmap

See **[docs/BINDING-PLAN.md](docs/BINDING-PLAN.md)** for the full binding plan (L1/L2/L3 tiering, P0–P4 batches, industrial modules).

- [x] Minimal Qt 6 Widgets C++ shim + Rust FFI
- [x] Layouts, core widgets, signals
- [x] QSS theme compatibility (Fluent theme, 10 KB QSS)
- [ ] Q-prefixed widget/slot facade and handle registry
- [ ] Safe ownership model and signal/slot registration
- [ ] QSettings/QFileDialog/QMessageBox and more QtCore/QtGui value types
- [ ] Windows/Linux build instructions
- [ ] Custom paint hooks (QPainter)
- [ ] Documentation site / API reference
- [ ] WebTool 8.0 fully ported to Rust-Qt (first consumer, ongoing)

## License

MIT OR Apache-2.0.

Rust-Qt is part of SilentStudio's experiments around making Qt first-class from other languages (see **JQt**, the Java counterpart).