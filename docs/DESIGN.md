# Rust-Qt — Design Notes

## Boundary

- `cpp/qtshim.cpp` exports a small C ABI: create Qt objects, set properties, connect signals.
- `src/lib.rs` wraps that ABI in Rust functions.
- Only the Qt classes the current consumers need are exposed (94 pub functions today).

## Qt mental model

Rust-Qt mirrors Qt rather than hiding it:

- Q-prefixed types: `QPushButton`, `QLabel`, `QLineEdit`, `QVBoxLayout` (facade layer — in progress).
- Qt-style signal/slot names: `on_clicked`, `on_text_edited`, `on_toggled`.
- Object names drive QSS — the exact same selectors as Qt.
- Single GUI thread, signal callbacks invoked on it.

## Current binding layer

The 0.1 layer is function-based (fast to bring up):

- `Widget = *mut c_void` raw handles
- `app_init / app_exec / app_set_style_sheet`
- `widget_new / widget_show / widget_resize / widget_set_object_name`
- `label_new`, `button_new`, `lineedit_new`, ...
- `connect_clicked(w, Some(extern_c_fn))`

## Next layer: Q-style facade and slots

```rust
QPushButton::new("开始分析")
    .object_name("OrangeButton")
    .on_clicked(|| { ... });
```

Slots are Rust closures stored in a thread-local slot registry and invoked on the GUI thread.
The public facade must not expose `unsafe`.

## Lifetime / handle model

Current iteration uses raw widget pointers held by the UI struct.
A future version uses a handle registry with generation counters (JQt-style) to prevent dangling widget access.

## Build

- macOS: Qt frameworks via `build.rs` (WEBTOOL_QT_DIR, default ~/Qt/6.11.2/macos).
- Windows (planned, M0): D:/Qt/6.11.2/msvc2022_64 + MSVC vcvars64; build.rs is macOS-only today.
