# Widgets

> [简体中文](/Rust-Qt/widgets/) · [Back to index](index.md)

These Qt Widgets are covered by the current binding. Every widget type implements `Deref<Target = QWidget>` / `DerefMut`, so all [QWidget methods](https://doc.qt.io/qt-6/qwidget.html) (such as `set_object_name`, `set_fixed_width`, `show`) are available.

## Overview

| Type | Qt class | Purpose |
|---|---|---|
| [QWidget](api.md#qwidget) | [QWidget](https://doc.qt.io/qt-6/qwidget.html) | window / container base |
| [QFrame](api.md#qframe) | [QFrame](https://doc.qt.io/qt-6/qframe.html) | borderless container (use QSS to make a card) |
| [QLabel](api.md#qlabel) | [QLabel](https://doc.qt.io/qt-6/qlabel.html) | text / image label |
| [QPushButton](api.md#qpushbutton) | [QPushButton](https://doc.qt.io/qt-6/qpushbutton.html) | button |
| [QLineEdit](api.md#qlineedit) | [QLineEdit](https://doc.qt.io/qt-6/qlineedit.html) | single-line input |
| [QPlainTextEdit](api.md#qplaintextedit) | [QPlainTextEdit](https://doc.qt.io/qt-6/qplaintextedit.html) | multiline plain text / log |
| [QCheckBox](api.md#qcheckbox) | [QCheckBox](https://doc.qt.io/qt-6/qcheckbox.html) | checkbox |
| [QSpinBox](api.md#qspinbox) | [QSpinBox](https://doc.qt.io/qt-6/qspinbox.html) | integer input |
| [QComboBox](api.md#qcombobox) | [QComboBox](https://doc.qt.io/qt-6/qcombobox.html) | dropdown (see [dedicated page](combo.md)) |
| [QTabWidget](api.md#qtabwidget) | [QTabWidget](https://doc.qt.io/qt-6/qtabwidget.html) | tabbed pages |
| [QStackedWidget](api.md#qstackedwidget) | [QStackedWidget](https://doc.qt.io/qt-6/qstackedwidget.html) | stacked pages |
| [QScrollArea](api.md#qscrollarea) | [QScrollArea](https://doc.qt.io/qt-6/qscrollarea.html) | scroll container |

## QLabel

```rust
let mut label = QLabel::new("Hello");
label.set_object_name("PageTitle");
label.set_word_wrap(true);
label.set_alignment_center(true);
label.set_pixmap("assets/logo.svg", 24, 24);
```

- `set_text / text`
- `set_word_wrap`
- `set_alignment_center`
- `set_pixmap(path, width, height)`

## QPushButton

```rust
let mut btn = QPushButton::new("Run");
btn.set_object_name("OrangeButton");
btn.set_icon("assets/play.svg", 16);
btn.on_clicked(|| println!("clicked!"));
```

Corresponds to Qt [QPushButton](https://doc.qt.io/qt-6/qpushbutton.html); `on_clicked` corresponds to the `clicked()` signal — see [Signals and slots](signals-slots.md).

## QLineEdit

```rust
let mut edit = QLineEdit::new();
edit.set_placeholder_text("e.g. nginx/1.25.3");
edit.on_text_edited(|text| println!("{text}"));
edit.select_all();
```

Methods: `set_text / text`, `set_placeholder_text`, `select_all`, `clear`, `on_text_edited`, `on_text_changed`.
Qt class: [QLineEdit](https://doc.qt.io/qt-6/qlineedit.html).

## QPlainTextEdit

```rust
let mut log = QPlainTextEdit::new();
log.set_object_name("LogView");
log.set_read_only(true);
log.set_max_block_count(5000);
log.append_plain_text("hello");
let s = log.to_plain_text();
log.scroll_to_bottom();
```

Methods: `set_plain_text / append_plain_text / to_plain_text / set_read_only / set_max_block_count / scroll_to_bottom`.
Qt class: [QPlainTextEdit](https://doc.qt.io/qt-6/qplaintextedit.html).

## QCheckBox

```rust
let mut check = QCheckBox::new("Allow diagnostics");
check.set_checked(true);
check.on_toggled(|on| println!("{on}"));
let on = check.is_checked();
```

Qt class: [QCheckBox](https://doc.qt.io/qt-6/qcheckbox.html).

## QSpinBox

```rust
let mut spin = QSpinBox::new(1, 600, 12);   // min, max, value
spin.on_value_changed(|v| println!("{v}"));
let v = spin.value();
```

Qt class: [QSpinBox](https://doc.qt.io/qt-6/qspinbox.html).

## QTabWidget / QStackedWidget

```rust
let mut tabs = QTabWidget::new();
let page = QWidget::new();
tabs.add_tab(&page, "Analysis log");
tabs.set_current_index(0);
tabs.on_current_changed(|i| println!("tab {i}"));

let mut stack = QStackedWidget::new();
stack.add_widget(&page);
stack.set_current_index(0);
```

Qt classes: [QTabWidget](https://doc.qt.io/qt-6/qtabwidget.html) / [QStackedWidget](https://doc.qt.io/qt-6/qstackedwidget.html).

## QScrollArea / QFrame

```rust
let mut area = QScrollArea::new();
area.set_widget(&content);

let mut card = QFrame::new();
card.set_object_name("Card");   // QSS: QFrame#Card { border-radius: 8px; }
```

Qt classes: [QScrollArea](https://doc.qt.io/qt-6/qscrollarea.html) / [QFrame](https://doc.qt.io/qt-6/qframe.html).
