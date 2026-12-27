# Rust-Qt Plan — 2026-12-26 (status update)

> Source: [language/docs/PLAN.en.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/language/docs/PLAN.en.md)

## Snapshot (0.0.2 in development · 2026-12-27)

- Repo: https://github.com/Silent-Studio-CN/Rust-Qt
- Code: src/lib.rs 700+ lines · src/facade.rs 1186 · cpp/qtshim.cpp 795
- Public surface: 323 free FFI wrapper fns + 342 facade methods (65 pub structs)
- Facade types: 55 Q-prefixed types (windows, layouts, widgets, dialogs, menus, value types, QSettings, QShortcut…)
- Signals/slots: on_clicked, on_text_edited, on_text_changed, on_toggled, on_value_changed, on_current_index_changed, on_current_changed, on_triggered, on_current_row_changed, on_cell_clicked, on_date_time_changed, on_accepted, on_rejected, on_activated
- QSS: community/fluent/theme.qss + Fluent theme; theme_demo is the visual reference
- Animation API: Animation::set_speed; PopupAnimation Instant/SlideDown; popup close reverse; per-widget set_use_global_animation
- Combo: no-shadow popup (NoDropShadowWindowHint), combobox-popup:0 (list-style), capsule scrollbar, item:hover highlight + set_item_hover_effect, max visible/scrollbar policy, 200ms InOutCubic close
- Verified: macOS arm64 Qt 6.11.2 + Windows 10 x64 Qt 6.11.2 msvc2022_64, same commit; Windows foreground via session 1
- The WebTool Rust-Qt demo is the first consumer, paused while Rust-Qt itself is the focus.

## Phase status (aligned with the P phases in BINDING-PLAN)

### P0.1 — Dual-platform baseline — DONE (2026-12-26)
- [x] OS-aware build.rs: macOS frameworks; Windows include + Qt6Core/Gui/Widgets/Svg.lib; Linux branch
- [x] RUST_QT_DIR env support; MSVC /Zc:__cplusplus + /permissive-
- [x] Windows x64 smoke build + run; macOS arm64 smoke
- [x] Windows interactive foreground: Task Scheduler Interactive token session 1
- [x] user-verified: signal click → Rust callback → terminal clicked!

### P0.2 — Qt-style facade + signals/slots — DONE (2026-12-26)
- [x] Q-prefixed widget/layout classes and Qt-style method names
- [x] closure slot registry + signal trampolines (thread-local, GUI thread)
- [x] QApplication / QTimer facade; public API has no unsafe
- [x] smoke rewritten with facade
- [x] theme_demo + full theme.qss on both macOS/Windows
- [x] combo popup: arrow, radius, shadow, hover, capsule scrollbar, open/close animation, global speed + opt-out
- [x] user-verified visually on both platforms (P0.2 accepted: "两个都好了")

### P1 — Common widgets / dialogs — ✅ DONE (0.0.1)
- QDialog, QMessageBox, QInputDialog, QFileDialog, QColorDialog, QFontDialog
- QMainWindow, QMenuBar, QMenu, QAction, QToolBar, QStatusBar
- QFormLayout, QSplitter, QGroupBox, QRadioButton, QSlider, QProgressBar, QDialogButtonBox
- QTextEdit/QTextBrowser, QListWidget/QTableWidget/QTreeWidget
- value types: QColor/QFont/QPoint/QSize/QRect/QKeySequence
- QSettings, QShortcut

### P2 — Painting / events / animation — ✅ development complete (0.0.2 unreleased)
- QPainter, QPen, QBrush, QPainterPath, QPixmap, QImage, QIcon
- paintEvent / mouse / key / focus / resize / wheel / event filter hooks
- QPropertyAnimation, QEasingCurve

### Cross-cutting — rq-gen (Qt 7/8/9 readiness)
- Qt metatypes JSON + libclang AST → model → generate cpp/*.inc + Rust
- golden snapshot; Qt 6.8 LTS / 6.11 / 6.12 compile matrix

### Cross-cutting — Packaging / CI
- GitHub Actions macOS arm64 + Windows x64
- Cargo crate primary; JQt-style per-platform release packets
- LGPL dynamic-link compliance

## Working rules

- Every change gets a macOS run AND a Windows x64 run before it is "done".
- Public API safe; `unsafe` stays inside the binding crate.
- Qt APIs and naming first; Rust idioms only where they do not fight Qt.
- Feedback protocol: same commit's same example on both systems side-by-side; Windows via Task Scheduler Interactive token session 1 — never offscreen.
- WYSIWYG bounds: painted shape = layout box = hit box (no invisible B).
- Qt QSS pitfalls: see DESIGN.md.

## Next three actions

1. Publish 0.0.2 (waiting for explicit owner approval; P2 / code review / build detection done)
2. Linux verification (before 0.1.0)
3. rq-gen and packaging (0.1.0)
