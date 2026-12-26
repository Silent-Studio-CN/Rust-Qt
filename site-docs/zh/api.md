# API Reference

> [English](/Rust-Qt/en/api/) · [返回首页](index.md)

当前 **0.1** facade 的全部公共方法（`src/facade.rs` 110 个方法）。每个控件类型都 `Deref<Target=QWidget>`，下表只列它自己额外的方法；QWidget 的通用方法对所有控件可用。

> 完整源码：https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/src/facade.rs

## QApplication

[Qt 文档](https://doc.qt.io/qt-6/qapplication.html)

| 方法 | 说明 |
|---|---|
| `QApplication::init()` | 初始化 QApplication（必须先调，一次） |
| `QApplication::exec() -> i32` | 进入事件循环 |
| `QApplication::quit()` | 退出事件循环 |
| `set_application_name(&str)` / `set_organization_name(&str)` | 应用名 |
| `set_style(&str)` | 例如 "Fusion" |
| `set_style_sheet(&str)` | 全应用 QSS |
| `set_window_icon(&str)` | 窗口图标路径 |
| `clipboard_set_text(&str)` | 设置剪贴板文本 |

## QTimer

[Qt 文档](https://doc.qt.io/qt-6/qtimer.html)

| 方法 | 说明 |
|---|---|
| `QTimer::single_shot(ms: i32, f: FnOnce() + 'static)` | GUI 线程延迟回调一次 |

## QWidget

[Qt 文档](https://doc.qt.io/qt-6/qwidget.html)

| 方法 | 说明 |
|---|---|
| `QWidget::new()` | 新建顶层/容器 widget |
| `set_object_name(&str)` | QSS 的 #对象名（返回 &mut Self 可链式） |
| `set_style_sheet(&str)` / `set_window_title(&str)` | QSS / 窗口标题 |
| `resize(w,h)` / `move_to(x,y)` | 尺寸 / 位置 |
| `set_enabled(bool)` | 启用/禁用 |
| `set_fixed_width(i32)` / `set_fixed_height` / `set_min_width` / `set_min_height` / `set_max_width` | 尺寸约束 |
| `set_tooltip(&str)` | 工具提示 |
| `set_property_bool(name, bool)` | 动态 QSS property |
| `show()` / `hide()` | 显示/隐藏 |
| `set_layout(&layout)` | 设置布局（接受 QLayoutLike） |

QWidget 上还有 `Deref/DerefMut` 到自身的常见 trait 行为；子类通用。

## QLabel

[Qt 文档](https://doc.qt.io/qt-6/qlabel.html)

`new(text)` · `set_text(&str)` · `text() -> String` · `set_word_wrap(bool)` · `set_alignment_center(bool)` · `set_pixmap(path, w, h)`

## QPushButton

[Qt 文档](https://doc.qt.io/qt-6/qpushbutton.html)

`new(text)` · `set_text(&str)` · `set_icon(path, size)` · `on_clicked(Fn())`

## QLineEdit

[Qt 文档](https://doc.qt.io/qt-6/qlineedit.html)

`new()` · `set_text(&str)` · `text() -> String` · `set_placeholder_text(&str)` · `select_all()` · `clear()` · `on_text_edited(Fn(&str))` · `on_text_changed(Fn(&str))`

## QPlainTextEdit

[Qt 文档](https://doc.qt.io/qt-6/qplaintextedit.html)

`new()` · `set_plain_text(&str)` · `append_plain_text(&str)` · `to_plain_text() -> String` · `set_read_only(bool)` · `set_max_block_count(i32)` · `scroll_to_bottom()`

## QCheckBox

[Qt 文档](https://doc.qt.io/qt-6/qcheckbox.html)

`new(text)` · `is_checked() -> bool` · `set_checked(bool)` · `set_text(&str)` · `on_toggled(Fn(bool))`

## QSpinBox

[Qt 文档](https://doc.qt.io/qt-6/qspinbox.html)

`new(lo, hi, value)` · `value() -> i32` · `set_value(i32)` · `on_value_changed(Fn(i32))`

## QComboBox

[Qt 文档](https://doc.qt.io/qt-6/qcombobox.html) · [使用专页](combo.md)

`new()` · `add_item(&str)` · `clear()` · `count()` · `current_index()` · `set_current_index(i32)` · `current_text()` · `set_editable(bool)` · `on_current_index_changed(Fn(i32))`

扩展（Rust-Qt 自身）：

`set_popup_animation(PopupAnimation)` · `set_popup_close_animation(PopupAnimation)` · `set_use_global_animation(bool)` · `set_item_hover_effect(bool)` · `set_popup_max_visible_items(i32)` · `set_popup_scrollbar_policy(ScrollBarPolicy)`

## QTabWidget

[Qt 文档](https://doc.qt.io/qt-6/qtabwidget.html)

`new()` · `add_tab(&QWidget, title) -> i32` · `current_index()` · `set_current_index(i32)` · `on_current_changed(Fn(i32))`

## QStackedWidget

[Qt 文档](https://doc.qt.io/qt-6/qstackedwidget.html)

`new()` · `add_widget(&QWidget) -> i32` · `set_current_index(i32)` · `current_index()`

## QScrollArea

[Qt 文档](https://doc.qt.io/qt-6/qscrollarea.html)

`new()` · `set_widget(&QWidget)`

## QFrame

[Qt 文档](https://doc.qt.io/qt-6/qframe.html)

`new()`（无边框；set_object_name("Card") 配 QSS 当卡片）

## 布局

`QVBoxLayout` · `QHBoxLayout` · `QGridLayout`

公共：`new()` · `set_margins(l, t, r, b)` · `set_spacing(s)` · `add_widget(&QWidget)` · `add_layout(&L)` · `add_stretch()` · `add_spacing(s)`
QGridLayout 追加：`add_widget(w, row, col, row_span, col_span)` · `set_column_stretch(col, stretch)` · `set_row_stretch(row, stretch)`

## 枚举与 Animation

```rust
pub enum PopupAnimation { Instant, SlideDown }
pub enum ScrollBarPolicy { AsNeeded, AlwaysOff, AlwaysOn }

Animation::set_speed(speed: f32)     // 1.0 = 正常，2.0 = 2×
Animation::duration(base_ms: i32) -> i32
```

---

还有一个较低的**自由函数层**（`src/lib.rs`，103 个）例如 `widget_new()`、`app_exec()`——它直接操作 `*mut c_void` 裸指针，facade 是推荐入口。
