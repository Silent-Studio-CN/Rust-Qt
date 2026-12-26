# Rust-Qt Plan — 2026-12-25

## Snapshot

- Repo: https://github.com/Silent-Studio-CN/Rust-Qt (public, main, 3 commits)
- Binding crate: 94 public functions; C++ shim ~202 lines / 95 exported C ABI functions
- Covered: QApplication, QWidget, layouts, QLabel/QPushButton/QLineEdit/QPlainTextEdit, QCheckBox, QSpinBox, QComboBox, QTabWidget, QStackedWidget, QScrollArea, QFrame; 7 signal connections; timers; QSS
- Verified: macOS arm64 + Qt 6.11.2 (smoke example)
- WebTool 8.0 Rust-Qt demo exists in a separate directory and is the first consumer; it is paused while Rust-Qt itself is the focus.
- Windows x64 test host: Windows 10 Pro 22H2, Rust 1.97.1 (x86_64-pc-windows-msvc), Qt 6.11.2 msvc2022_64, VS 18 Insiders MSVC 14.51, Win SDK 10.0.26100.0. WinRM is the test channel.
- Windows build: **not wired yet** (build.rs is macOS-framework-only).

See **[BINDING-PLAN.md](BINDING-PLAN.md)** for the per-class tiering (L1/L2/L3), P0–P4 batches, and industrial-module list.

## Gaps

1. build.rs only knows macOS frameworks; no Windows include/lib/LIBS or Linux path
2. No Q-prefixed facade; public API is free functions with raw `*mut c_void` handles
3. No slot registry for closures (`on_clicked(|| ...)`); no safe ownership/handle model
4. No CI, no GitHub release, no per-platform packages
5. No rq-gen; generator is docs-only
6. Custom paint / event filters (needed for full WebTool parity: focus underline, etc.) not bound

## Milestones

### M0 — Dual-platform baseline (NOW)
- OS-aware build.rs: macOS frameworks; Windows QT_DIR / msvc2022_64 includes + Qt6Core/Gui/Widgets/Svg.lib + DLL PATH
- scripts/test-windows.ps1 (vcvars64 → set QT env → cargo build/run smoke); WinRM driver for the Windows host
- Acceptance: `cargo run --example smoke` passes on macOS arm64 **and** Windows x64; document exact Qt/Rust versions

### M1 — Qt-style facade + signals/slots
- `QWidget` / `QLabel` / `QPushButton` / `QLineEdit` ... (Qt names, Qt method names, builder style)
- Slot API: `on_clicked(slot)`, `on_text_edited(slot)`, `on_toggled(slot)` ... closures
- Slot registry (thread-local) + Qt signal trampolines; public API no `unsafe`
- Rewrite smoke with the facade; add `docs/SLOTS.md`
- Acceptance: the README example compiles with no unsafe; signals fire on GUI thread

### M2 — Coverage for WebTool parity (demand-driven)
- QMessageBox/QFileDialog/QSettings, QPainter/event filters, QComboBox model/data, case priority
- Keep adding only what the consumer needs

### M3 — rq-gen (Qt 7/8/9 readiness)
- Parse Qt metatypes JSON + libclang AST → model JSON → generate cpp/*.inc + generated Rust
- Golden snapshot + compile-smoke matrix (Qt 6.8 LTS / 6.11 / 6.12)
- Semantic layer stays hand-written

### M4 — Packaging / CI
- GitHub Actions: macOS arm64 + Windows x64
- Cargo crate primary; JQt-style per-platform release packets (dylib/dll/so + headers + licenses)
- LGPL dynamic-link compliance

## Working rules

- Every change gets a macOS run AND a Windows x64 run before it is "done".
- Public API safe; `unsafe` stays inside the binding crate.
- Qt APIs and naming first; Rust idioms only where they do not fight Qt.
- Batch decisions in this plan; no per-Qt-version hand rewriting (rq-gen).
- Feedback protocol: when user feedback is needed, launch the **same commit's same example on macOS and Windows x64 side-by-side**. Windows runs via Task Scheduler Interactive token in the HiteVision console session 1 — never offscreen/session 0.

## Next three actions

1. Fix build.rs for Windows (M0)
2. Run smoke on Windows x64 through WinRM, record result
3. Then start the Q-style facade + slots (M1)