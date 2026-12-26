# 控件

> [English](/Rust-Qt/en/widgets/) · [返回首页](index.md)

当前绑定覆盖的控件。每个类型都 `Deref<Target = QWidget>` / `DerefMut`，所以 [QWidget 的通用方法](https://doc.qt.io/qt-6/qwidget.html)（如 `set_object_name`、`set_fixed_width`、`show`）都可以直接用。

## 一览

| 类型 | Qt 类文档 | 用途 |
|---|---|---|
| [QWidget](api.md#qwidget) | [QWidget](https://doc.qt.io/qt-6/qwidget.html) | 窗口/容器基类 |
| [QFrame](api.md#qframe) | [QFrame](https://doc.qt.io/qt-6/qframe.html) | 无边框容器（可配 QSS 当卡片） |
| [QLabel](api.md#qlabel) | [QLabel](https://doc.qt.io/qt-6/qlabel.html) | 文本/图片标签 |
| [QPushButton](api.md#qpushbutton) | [QPushButton](https://doc.qt.io/qt-6/qpushbutton.html) | 按钮 |
| [QLineEdit](api.md#qlineedit) | [QLineEdit](https://doc.qt.io/qt-6/qlineedit.html) | 单行输入 |
| [QPlainTextEdit](api.md#qplaintextedit) | [QPlainTextEdit](https://doc.qt.io/qt-6/qplaintextedit.html) | 多行纯文本 / 日志 |
| [QCheckBox](api.md#qcheckbox) | [QCheckBox](https://doc.qt.io/qt-6/qcheckbox.html) | 勾选框 |
| [QSpinBox](api.md#qspinbox) | [QSpinBox](https://doc.qt.io/qt-6/qspinbox.html) | 整数输入 |
| [QComboBox](api.md#qcombobox) | [QComboBox](https://doc.qt.io/qt-6/qcombobox.html) | 下拉选择（见 [专页](combo.md)） |
| [QTabWidget](api.md#qtabwidget) | [QTabWidget](https://doc.qt.io/qt-6/qtabwidget.html) | 多页标签 |
| [QStackedWidget](api.md#qstackedwidget) | [QStackedWidget](https://doc.qt.io/qt-6/qstackedwidget.html) | 堆叠页面 |
| [QScrollArea](api.md#qscrollarea) | [QScrollArea](https://doc.qt.io/qt-6/qscrollarea.html) | 滚动容器 |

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
let mut btn = QPushButton::new("开始分析");
btn.set_object_name("OrangeButton");
btn.set_icon("assets/play.svg", 16);
btn.on_clicked(|| println!("clicked!"));
```

对应 Qt 的 [QPushButton](https://doc.qt.io/qt-6/qpushbutton.html)；`on_clicked` 对应 `clicked()` 信号——见 [信号与槽](signals-slots.md)。

## QLineEdit

```rust
let mut edit = QLineEdit::new();
edit.set_placeholder_text("例如 nginx/1.25.3");
edit.on_text_edited(|text| println!("{text}"));
edit.select_all();
```

方法：`set_text / text`、`set_placeholder_text`、`select_all`、`clear`、`on_text_edited`、`on_text_changed`。
对应 [QLineEdit](https://doc.qt.io/qt-6/qlineedit.html)。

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

方法：`set_plain_text / append_plain_text / to_plain_text / set_read_only / set_max_block_count / scroll_to_bottom`。
对应 [QPlainTextEdit](https://doc.qt.io/qt-6/qplaintextedit.html)。

## QCheckBox

```rust
let mut check = QCheckBox::new("允许执行诊断");
check.set_checked(true);
check.on_toggled(|on| println!("{on}"));
let on = check.is_checked();
```

对应 [QCheckBox](https://doc.qt.io/qt-6/qcheckbox.html)。

## QSpinBox

```rust
let mut spin = QSpinBox::new(1, 600, 12);   // min, max, value
spin.on_value_changed(|v| println!("{v}"));
let v = spin.value();
```

对应 [QSpinBox](https://doc.qt.io/qt-6/qspinbox.html)。

## QTabWidget / QStackedWidget

```rust
let mut tabs = QTabWidget::new();
let page = QWidget::new();
tabs.add_tab(&page, "分析日志");
tabs.set_current_index(0);
tabs.on_current_changed(|i| println!("tab {i}"));

let mut stack = QStackedWidget::new();
stack.add_widget(&page);
stack.set_current_index(0);
```

对应 [QTabWidget](https://doc.qt.io/qt-6/qtabwidget.html) / [QStackedWidget](https://doc.qt.io/qt-6/qstackedwidget.html)。

## QScrollArea / QFrame

```rust
let mut area = QScrollArea::new();
area.set_widget(&content);

let mut card = QFrame::new();
card.set_object_name("Card");   // QSS: QFrame#Card { border-radius: 8px; }
```

对应 [QScrollArea](https://doc.qt.io/qt-6/qscrollarea.html) / [QFrame](https://doc.qt.io/qt-6/qframe.html)。
