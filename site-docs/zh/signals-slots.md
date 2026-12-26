# 信号与槽

> [English](/Rust-Qt/en/signals-slots/) · [返回首页](index.md)

Rust-Qt 保留 Qt 的 [信号与槽](https://doc.qt.io/qt-6/signalsandslots.html) 心智模型：信号连到 Rust 闭包。

## 一条连接

```rust
let mut btn = QPushButton::new("开始分析");
btn.on_clicked(|| println!("clicked!"));

let mut edit = QLineEdit::new();
edit.on_text_edited(|text| println!("edit: {text}"));

let mut check = QCheckBox::new("允许执行诊断");
check.on_toggled(|on| println!("toggled: {on}"));

let mut spin = QSpinBox::new(1, 600, 12);
spin.on_value_changed(|v| println!("{v}"));
```

## 支持的信号

| Rust 方法 | 对应 Qt 信号 | 闭包签名 |
|---|---|---|
| `QPushButton::on_clicked` | [QAbstractButton::clicked](https://doc.qt.io/qt-6/qabstractbutton.html#clicked) | `Fn()` |
| `QLineEdit::on_text_edited` | [QLineEdit::textEdited](https://doc.qt.io/qt-6/qlineedit.html#textEdited-prop) | `Fn(&str)` |
| `QLineEdit::on_text_changed` | [textChanged](https://doc.qt.io/qt-6/qlineedit.html#textChanged-prop) | `Fn(&str)` |
| `QCheckBox::on_toggled` | [QAbstractButton::toggled](https://doc.qt.io/qt-6/qabstractbutton.html#toggled) | `Fn(bool)` |
| `QSpinBox::on_value_changed` | [QSpinBox::valueChanged](https://doc.qt.io/qt-6/qspinbox.html#valueChanged-prop) | `Fn(i32)` |
| `QComboBox::on_current_index_changed` | [currentIndexChanged](https://doc.qt.io/qt-6/qcombobox.html#currentIndexChanged-prop) | `Fn(i32)` |
| `QTabWidget::on_current_changed` | [currentChanged](https://doc.qt.io/qt-6/qtabwidget.html#currentChanged-prop) | `Fn(i32)` |

## 捕获可变状态

槽是 `Fn`。要改共享状态，用 `Rc<RefCell<...>>`：

```rust
use std::cell::RefCell;
use std::rc::Rc;

let log = Rc::new(RefCell::new(QPlainTextEdit::new()));
let log2 = Rc::clone(&log);
btn.on_clicked(move || {
    log2.borrow_mut().append_plain_text("clicked!\n");
});
```

## 机制

- 槽存进 thread-local、按信号分类的注册表（widget 指针为 key）
- 每个 widget 的 Qt 信号只连一次到一个 `extern "C"` trampoline；trampoline 调所有已注册的槽
- 同一 signal 可挂多个槽
- 每个槽包 `catch_unwind`，panic 不跨 C ABI
- 回调在 GUI 线程触发（不要从别的线程直接操作 UI）
- 现在没有 disconnect API（后续可加）
