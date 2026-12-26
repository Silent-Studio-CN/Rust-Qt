# Signals and slots

> [简体中文](/Rust-Qt/signals-slots/) · [Back to index](index.md)

Rust-Qt keeps Qt's [signals and slots](https://doc.qt.io/qt-6/signalsandslots.html) model: a signal is connected to a Rust closure.

## One connection

```rust
let mut btn = QPushButton::new("Run");
btn.on_clicked(|| println!("clicked!"));

let mut edit = QLineEdit::new();
edit.on_text_edited(|text| println!("edit: {text}"));

let mut check = QCheckBox::new("Allow diagnostics");
check.on_toggled(|on| println!("toggled: {on}"));

let mut spin = QSpinBox::new(1, 600, 12);
spin.on_value_changed(|v| println!("{v}"));
```

## Supported signals

| Rust method | Qt signal | Closure type |
|---|---|---|
| `QPushButton::on_clicked` | [QAbstractButton::clicked](https://doc.qt.io/qt-6/qabstractbutton.html#clicked) | `Fn()` |
| `QLineEdit::on_text_edited` | [QLineEdit::textEdited](https://doc.qt.io/qt-6/qlineedit.html#textEdited-prop) | `Fn(&str)` |
| `QLineEdit::on_text_changed` | [textChanged](https://doc.qt.io/qt-6/qlineedit.html#textChanged-prop) | `Fn(&str)` |
| `QCheckBox::on_toggled` | [QAbstractButton::toggled](https://doc.qt.io/qt-6/qabstractbutton.html#toggled) | `Fn(bool)` |
| `QSpinBox::on_value_changed` | [QSpinBox::valueChanged](https://doc.qt.io/qt-6/qspinbox.html#valueChanged-prop) | `Fn(i32)` |
| `QComboBox::on_current_index_changed` | [currentIndexChanged](https://doc.qt.io/qt-6/qcombobox.html#currentIndexChanged-prop) | `Fn(i32)` |
| `QTabWidget::on_current_changed` | [currentChanged](https://doc.qt.io/qt-6/qtabwidget.html#currentChanged-prop) | `Fn(i32)` |

## Capturing mutable state

Slots are `Fn`. For shared mutable state use `Rc<RefCell<...>>`:

```rust
use std::cell::RefCell;
use std::rc::Rc;

let log = Rc::new(RefCell::new(QPlainTextEdit::new()));
let log2 = Rc::clone(&log);
btn.on_clicked(move || {
    log2.borrow_mut().append_plain_text("clicked!\n");
});
```

## How it works

- Slots live in a thread-local, per-signal registry keyed by widget pointer.
- Each Qt signal is connected once to an `extern "C"` trampoline that calls all registered slots.
- Multiple slots can be attached to the same signal.
- Each slot is wrapped in `catch_unwind`, so a panic does not cross the C ABI.
- Callbacks run on the GUI thread. Do not touch UI from other threads.
- There is no disconnect API yet.
