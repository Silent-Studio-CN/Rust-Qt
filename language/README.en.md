<div align="center">

[简体中文](../README.md) · English

</div>

**Documentation site:** https://silent-studio-cn.github.io/Rust-Qt/en/ · [简体中文](https://silent-studio-cn.github.io/Rust-Qt/)

# Rust-Qt

**Rust-Qt — Rust bindings for Qt.** Write beautiful Qt desktop applications in Rust, the most elegant way.

Rust-Qt is a Rust binding for **Qt 6 Widgets**. It exists to fill a gap left by QML-first Rust/Qt projects: Rust users deserve first-class access to the classic Qt Widgets toolkit — Q-prefixed widgets, Qt-style signal/slot, and the same QSS you already know.

Rust-Qt is developed in the open and is dogfooded by **WebTool 8.0** — a network diagnostics desktop tool written in Rust with a Qt Widgets interface. We built Rust-Qt because WebTool had to be written in Rust while keeping a real Qt Widgets UI and full control over every pixel. Every part of the binding is exercised by that real application: from window shell to QSS themes and background work.

> Status: **0.0.2 · development (unreleased)**. Rust bindings for Qt 6 Widgets — P2 development complete (0.0.2 unreleased): custom painting, events, property animation.

> Rust-Qt is an independent community project, not affiliated with or endorsed by Qt Group. Qt is a registered trademark of The Qt Company Ltd.

## Downloads

- crates.io (recommended): [rust-qt 0.0.1](https://crates.io/crates/rust-qt) → `cargo add rust-qt@0.0.1`
- [GitHub Release v0.0.1](https://github.com/Silent-Studio-CN/Rust-Qt/releases/tag/v0.0.1): `rust-qt-0.0.1.zip` source package; after extraction use `rust-qt = { path = "../rust-qt-0.0.1" }`
- Example sources live in `examples/`; no demo binaries are published.

## The gap

The mature Rust/Qt projects are QML-first:

- **cxx-qt** — great QObject/QML/CMake integration, but no QWidgets API
- **qmetaobject-rs** — QML-oriented
- **qtrs** — a young Qt6 Widgets binding by the community (builder-style API); a related experiment
- **qt_widgets / rust-qt-binding-generator** — Qt5 era, effectively dead

Qt ships official C++ and Python (PySide) bindings. On the Rust side, the official **Qt Bridge for Rust** currently offers a Technology Preview for Qt Quick/QML backends (Qt 6.10+; [official blog](https://www.qt.io/blog/qt-bridges-technology-preview-rust-csharp)); it is not a full Qt API binding and does not expose QWidget. There is still a gap for a **Qt 6 Widgets-first**, QSS-aware Rust binding built around Qt's signal/slot model. Rust-Qt is that project.

## Principles

- **Qt should feel like Qt**: `QPushButton`, `QLabel`, `QLineEdit`, `QVBoxLayout`, object names, QSS, signal/slot.
- **Slots are first-class**: connect a Rust closure/method to a signal with Qt-style `on_clicked`, `on_text_edited`, `on_toggled` names.
- **Safe on the outside, raw inside**: the public API does not expose `unsafe`; FFI stays inside the binding crate.
- **Qt 6 only** — target a supported Qt version, not a museum piece.
- **Demand-driven**: WebTool is the first consumer. Start with what it needs, then broaden the binding for the ecosystem.

## Current coverage (0.0.2)

- Application: QApplication, QTimer, style sheets, window icon, clipboard
- Window shell: QMainWindow, QMenuBar, QMenu, QAction, QToolBar, QStatusBar, QSystemTrayIcon
- Widgets: QWidget, QFrame, QLabel, QPushButton, QLineEdit, QPlainTextEdit, QCheckBox, QSpinBox, QDoubleSpinBox, QComboBox, QTabWidget, QStackedWidget, QScrollArea, QRadioButton, QSlider, QProgressBar, QGroupBox, QSplitter, QDialogButtonBox, QFormLayout, QDateTimeEdit, QScrollBar, QTextEdit, QTextBrowser, QListWidget, QTableWidget, QTreeWidget
- Dialogs: QDialog, QMessageBox, QInputDialog, QFileDialog, QColorDialog, QFontDialog
- Layouts: QVBoxLayout, QHBoxLayout, QGridLayout, QFormLayout
- Value types: QPoint, QSize, QRect, QColor, QFont, QKeySequence
- Other: QSettings, QShortcut, clipboard read/write/clear
- Signals / slots: on_clicked, on_text_edited, on_text_changed, on_toggled, on_value_changed, on_current_index_changed, on_current_changed, on_triggered, on_current_row_changed, on_cell_clicked, on_date_time_changed, on_accepted, on_rejected, on_activated
- QSS: community/fluent/theme.qss (Fluent theme, 10.7 KB)
- Combo: SlideDown open/reverse close animation, global animation speed + per-widget opt-out, capsule scrollbar, hover highlight, shadowless popup
- P2-1 / P2-2 (0.0.2): `on_paint(|p: &QPainter| ...)`, QPainter / QPen / QBrush, mouse/key/wheel/focus/resize events, `QPropertyAnimation` + Easing, QPainterPath, QLinearGradient, QImage, QPixmap, QIcon, FocusPolicy, opacity effect, drag & drop/QMimeData, frameless windows (native macOS corners + manual move/resize), `set_mouse_tracking`, `update`, `set_parent`
- Verified: macOS arm64 and Windows 10 x64, Qt 6.11.2

## Requirements

- Rust 1.85+ (MSRV not fixed yet)
- Qt 6 with development headers/frameworks
- Tested on macOS arm64 and Windows x64 (Qt 6.11.2)
- **Linux: planned to ship before 0.1.0; every subsequent release will continue to include Linux**

`build.rs` locates Qt via `RUST_QT_DIR` (legacy `WEBTOOL_QT_DIR` and `QTDIR` also accepted); otherwise it scans macOS `~/Qt/*/macos`, `~/.local/Qt/*/macos` or Windows `D:/Qt/*`, `C:/Qt/*`, `%USERPROFILE%/Qt/*` (needs MSVC + `vcvars64.bat`, and checks `Qt6Core/Gui/Widgets/Svg.lib` exist).

- Verified versions list: `qt-support.txt` at the repo root (currently `6.11.2`)
- A scanned version in the list → build directly
- Only unlisted versions found → error listing detected Qt installs; after accepting the risk set `RUST_QT_ALLOW_UNTESTED=1` to force the build (prints a `cargo:warning` that the version is untested)
- Custom support list: `RUST_QT_SUPPORT_FILE=/path/to/qt-support.txt` (not overwritten on update; editing it is your responsibility)
- Details: [Compiling and Qt versions](https://silent-studio-cn.github.io/Rust-Qt/en/build-and-test/qt-version/) · [Testing and verification](https://silent-studio-cn.github.io/Rust-Qt/en/build-and-test/testing/)

```bash
RUST_QT_DIR="$HOME/Qt/6.11.2/macos" cargo run --example theme_demo
```

## Example

```rust
use rust_qt::*;

fn main() {
    QApplication::init();
    QApplication::set_style("Fusion"); // one QStyle on every OS
    QApplication::set_style_sheet("QPushButton { border-radius: 4px; }");

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt");
    win.resize(420, 220);

    let root = QVBoxLayout::new();
    let mut btn = QPushButton::new("Click me");
    btn.on_clicked(|| println!("clicked!"));
    root.add_widget(&btn);

    win.set_layout(&root);
    win.show();
    QTimer::single_shot(1500, QApplication::quit);
    QApplication::exec();
}
```

The Q-prefixed widget/slot facade (P0) is implemented: `QWidget` / `QLabel` / `QPushButton` / `QLineEdit` / ... and closure slots such as `on_clicked(|| ...)` (see `docs/DESIGN.md`).

## Roadmap

See **[docs/BINDING-PLAN.en.md](docs/BINDING-PLAN.en.md)** for the full binding plan (L1/L2/L3 tiering, P0–P4 batches, industrial modules). Current status: **[docs/PLAN.en.md](docs/PLAN.en.md)**.

### Phase overview (current: P2 complete in development; 0.0.2 unreleased)

| Phase | Content | Status |
|---|---|---|
| **P0** | Foundation: C++ shim / FFI / dual-platform build / Q facade + slots / theme | ✅ DONE |
| **P1** | Common widgets, dialogs, window shell | ✅ DONE (0.0.1) |
| **P2** | Painting / events / animation | ✅ development complete (0.0.2 unreleased) |
| **P3** | Async / threads / system | ⬜ |
| **P4** | Industrial modules | ⬜ |

- [x] P0: minimal Qt 6 Widgets C++ shim + FFI + Q facade + closure slots + theme (verified macOS arm64 + Windows x64)
- [x] P1: dialogs, window shell, common widgets, text/views, value types, QSettings/QShortcut (0.0.1 complete)
- [x] Documentation site: GitHub Pages, bilingual
- [x] P2: painting / events / animation (0.0.2 development complete, unreleased)
- [ ] Handle registry + safe ownership model and thread-aware signal/slot registration
- [ ] Linux build instructions (Ubuntu VM pending; planned before 0.1.0)
- [ ] Custom paint hooks (QPainter)

All documents: 

- [0.0.1 release notes](releases/v0.0.1.en.md)
[Plan](docs/PLAN.en.md) · [Binding plan](docs/BINDING-PLAN.en.md) · [Design](docs/DESIGN.en.md) · [Generator](docs/GENERATOR.en.md) · [Slots](docs/SLOTS.en.md)

## Community assets

- [community/fluent](../community/README.md) — Fluent QSS theme (MIT OR Apache-2.0, free for commercial use)

## License

MIT OR Apache-2.0.

Rust-Qt is part of SilentStudio's experiments around making Qt first-class from other languages (see **JQt**, the Java counterpart).
