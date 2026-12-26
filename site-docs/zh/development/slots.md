# Rust-Qt 的信号 / 槽模型

> 源文件： [docs/SLOTS.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/SLOTS.md)

Rust-Qt 的 facade 保留 Qt 的心智模型：信号连到 Rust 闭包。

```rust
let mut button = QPushButton::new("开始分析");
button.on_clicked(|| { ... });

let mut edit = QLineEdit::new();
edit.on_text_edited(|text: &str| { ... });
```

- 槽是存在 thread-local、按信号分类的注册表里的闭包（widget 指针为 key）。
- Qt 信号只连一次到 Rust 的 `extern "C"` trampoline，在 GUI 线程调用所有槽。
- 槽用 `Fn`（可变状态用 `Rc<RefCell<...>>`）。
- 每个槽包 `catch_unwind`，panic 不穿越 C ABI。
- 当前有：clicked、textEdited、textChanged、toggled、valueChanged、currentIndexChanged、currentChanged。
- 公共 API 不使用 `unsafe`。
