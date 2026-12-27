# API Reference

> [English](/Rust-Qt/en/api/) · [返回首页](index.md)

当前 **0.0.2** facade 的公共方法（`src/facade.rs` 376 个方法）。本页列出 P0 核心；P1 新增类型见 P1 小节；P2 新增见页末。每个控件类型都 `Deref<Target=QWidget>`，下表只列它自己额外的方法；QWidget 的通用方法对所有控件可用。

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

## P1 新增类型（0.0.1）

- 对话框：QDialog（exec / accept / reject / result / set_modal）、QMessageBox（information / warning / critical / question）、QInputDialog::get_text、QFileDialog（get_open_file_name / get_save_file_name / get_existing_directory）、QColorDialog::get_color、QFontDialog::get_font
- 窗口外壳：QMainWindow、QMenuBar、QMenu、QAction（on_triggered / set_shortcut / set_checkable / is_checked）、QToolBar、QStatusBar、QSystemTrayIcon
- 控件：QRadioButton、QSlider、QProgressBar、QGroupBox、QSplitter、QDialogButtonBox、QFormLayout、QDoubleSpinBox、QDateTimeEdit、QScrollBar
- 文本/视图：QTextEdit、QTextBrowser、QListWidget、QTableWidget、QTreeWidget（含 QTreeWidgetItem）
- 值类型：QPoint、QSize、QRect、QColor、QFont、QKeySequence
- 服务：QSettings、QShortcut、clipboard_text / clipboard_clear / clipboard_has_text

各类型的完整签名与槽 API 见 `src/facade.rs`（或 `cargo doc --open`）。

## P2 新增（0.0.2，开发中）

- 自绘：QWidget::on_paint、QPainter、QPen、QBrush、QColor::argb/from_argb
- QPainter：set_antialiasing / save / restore / set_pen / set_brush / set_no_pen / set_no_brush / draw_line / draw_rect / draw_rounded_rect / draw_ellipse / draw_text / draw_text_center / draw_image / set_opacity
- 事件：on_mouse_press / on_mouse_release / on_mouse_move / on_double_click / on_wheel / on_key_press / on_key_release / on_focus_in / on_focus_out / on_resize / on_enter / on_leave；MouseEvent · WheelEvent · KeyEvent · ResizeEvent
- QWidget：update / set_mouse_tracking / set_parent
- 动画：QPropertyAnimation（geometry / double / windowOpacity、set_easing、set_loop_count、on_finished）；Easing 枚举

### P2-3 补充

- QPainterPath：new / move_to / line_to / quad_to / cubic_to / close_subpath / add_rect / add_rounded_rect / add_ellipse；QPainter::draw_path / fill_path
- QLinearGradient：new / set_color_at；QPainter::set_brush_gradient
- FocusPolicy：NoFocus / TabFocus / ClickFocus / StrongFocus / WheelFocus；QWidget::set_focus_policy / set_focus / has_focus
- QGraphicsOpacityEffect：set_opacity_effect / clear_opacity_effect

### P2-4 补充

- QImage：from_file / new(width,height) / width / height / is_null / fill / scaled / save
- QPixmap：from_file / from_image / width / height / is_null / scaled / save
- QIcon：from_file / is_null；QWidget::set_window_icon_obj
- QPainter::draw_qimage / draw_pixmap

### P2-5 补充（拖放）

- QWidget::set_accept_drops(bool)、QWidget::start_drag_text(&str) → i32
- on_drag_enter / on_drag_move / on_drop → DropEvent { x, y, text }
- 事件：QEvent::DragEnter(13) / DragMove(14) / Drop(15)，自动 acceptProposedAction 并消费事件

### 无边框窗口 / 本地化 / 全局鼠标

- 窗口 flag：WINDOW_FLAG_FRAMELESS / STAYS_ON_TOP / TRANSPARENT_FOR_INPUT / DOES_NOT_ACCEPT_FOCUS / NO_DROP_SHADOW / EXPANDED_CLIENT_AREA / NO_TITLEBAR_BACKGROUND
- QWidget：set_window_flag / set_frameless / set_translucent_background / start_system_move / start_system_resize（EDGE_TOP/LEFT/RIGHT/BOTTOM）/ hide_macos_titlebar_chrome
- MouseEvent 新增 global_x / global_y（用于手动拖窗/缩放）
- QApplication：system_language / color_scheme → ColorScheme / current_hour
