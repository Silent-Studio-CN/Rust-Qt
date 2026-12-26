# Signal / slot model in Rust-Qt

> Source: [language/docs/SLOTS.en.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/language/docs/SLOTS.en.md)

Rust-Qt's facade keeps Qt's mental model: signals are connected to Rust closures.

```rust
let mut button = QPushButton::new("开始分析");
button.on_clicked(|| { ... });

let mut edit = QLineEdit::new();
edit.on_text_edited(|text: &str| { ... });
```

- Slots are closures stored in a thread-local per-signal registry (keyed by widget pointer).
- The Qt signal is connected once to a Rust `extern "C"` trampoline, which invokes all slots on the GUI thread.
- Slots take `Fn` (use `Rc<RefCell<...>>` for mutable state).
- `catch_unwind` is applied per slot so a panic doesn't cross the C ABI.
- Currently: clicked, textEdited, textChanged, toggled, valueChanged, currentIndexChanged, currentChanged.
- Public API uses no `unsafe`.
