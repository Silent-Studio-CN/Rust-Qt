# API Reference

> [简体中文](/Rust-Qt/api/) · [Back to index](index.md)

Public methods of the current **0.0.2** facade (376 methods in `src/facade.rs`). This page lists the P0 core; P1 additions are below; P2 additions are at the very end. Every widget type implements `Deref<Target=QWidget>`; only widget-specific methods are listed; QWidget methods are available on all widgets.

> Source: https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/src/facade.rs

## QApplication

[Qt docs](https://doc.qt.io/qt-6/qapplication.html)

| Method | Notes |
|---|---|
| `QApplication::init()` | initialize QApplication (first, once) |
| `QApplication::exec() -> i32` | enter the event loop |
| `QApplication::quit()` | quit the event loop |
| `set_application_name(&str)` / `set_organization_name(&str)` | application names |
| `set_style(&str)` | e.g. "Fusion" |
| `set_style_sheet(&str)` | app-wide QSS |
| `set_window_icon(&str)` | window icon path |
| `clipboard_set_text(&str)` | set clipboard text |

## QTimer

[Qt docs](https://doc.qt.io/qt-6/qtimer.html)

| Method | Notes |
|---|---|
| `QTimer::single_shot(ms: i32, f: FnOnce() + 'static)` | delayed callback once, GUI thread |

## QWidget

[Qt docs](https://doc.qt.io/qt-6/qwidget.html)

| Method | Notes |
|---|---|
| `QWidget::new()` | new top-level/container widget |
| `set_object_name(&str)` | QSS #object name (returns &mut Self) |
| `set_style_sheet(&str)` / `set_window_title(&str)` | QSS / window title |
| `resize(w,h)` / `move_to(x,y)` | size / position |
| `set_enabled(bool)` | enable/disable |
| `set_fixed_width(i32)` / `set_fixed_height` / `set_min_width` / `set_min_height` / `set_max_width` | size constraints |
| `set_tooltip(&str)` | tooltip |
| `set_property_bool(name, bool)` | dynamic QSS property |
| `show()` / `hide()` | show / hide |
| `set_layout(&layout)` | set layout (any QLayoutLike) |

## QLabel

[Qt docs](https://doc.qt.io/qt-6/qlabel.html)

`new(text)` · `set_text(&str)` · `text() -> String` · `set_word_wrap(bool)` · `set_alignment_center(bool)` · `set_pixmap(path, w, h)`

## QPushButton

[Qt docs](https://doc.qt.io/qt-6/qpushbutton.html)

`new(text)` · `set_text(&str)` · `set_icon(path, size)` · `on_clicked(Fn())`

## QLineEdit

[Qt docs](https://doc.qt.io/qt-6/qlineedit.html)

`new()` · `set_text(&str)` · `text() -> String` · `set_placeholder_text(&str)` · `select_all()` · `clear()` · `on_text_edited(Fn(&str))` · `on_text_changed(Fn(&str))`

## QPlainTextEdit

[Qt docs](https://doc.qt.io/qt-6/qplaintextedit.html)

`new()` · `set_plain_text(&str)` · `append_plain_text(&str)` · `to_plain_text() -> String` · `set_read_only(bool)` · `set_max_block_count(i32)` · `scroll_to_bottom()`

## QCheckBox

[Qt docs](https://doc.qt.io/qt-6/qcheckbox.html)

`new(text)` · `is_checked() -> bool` · `set_checked(bool)` · `set_text(&str)` · `on_toggled(Fn(bool))`

## QSpinBox

[Qt docs](https://doc.qt.io/qt-6/qspinbox.html)

`new(lo, hi, value)` · `value() -> i32` · `set_value(i32)` · `on_value_changed(Fn(i32))`

## QComboBox

[Qt docs](https://doc.qt.io/qt-6/qcombobox.html) · [guide](combo.md)

`new()` · `add_item(&str)` · `clear()` · `count()` · `current_index()` · `set_current_index(i32)` · `current_text()` · `set_editable(bool)` · `on_current_index_changed(Fn(i32))`

Rust-Qt extensions:

`set_popup_animation(PopupAnimation)` · `set_popup_close_animation(PopupAnimation)` · `set_use_global_animation(bool)` · `set_item_hover_effect(bool)` · `set_popup_max_visible_items(i32)` · `set_popup_scrollbar_policy(ScrollBarPolicy)`

## QTabWidget

[Qt docs](https://doc.qt.io/qt-6/qtabwidget.html)

`new()` · `add_tab(&QWidget, title) -> i32` · `current_index()` · `set_current_index(i32)` · `on_current_changed(Fn(i32))`

## QStackedWidget

[Qt docs](https://doc.qt.io/qt-6/qstackedwidget.html)

`new()` · `add_widget(&QWidget) -> i32` · `set_current_index(i32)` · `current_index()`

## QScrollArea

[Qt docs](https://doc.qt.io/qt-6/qscrollarea.html)

`new()` · `set_widget(&QWidget)`

## QFrame

[Qt docs](https://doc.qt.io/qt-6/qframe.html)

`new()` (borderless; use set_object_name("Card") with QSS for a card)

## Layouts

`QVBoxLayout` · `QHBoxLayout` · `QGridLayout`

Common: `new()` · `set_margins(l, t, r, b)` · `set_spacing(s)` · `add_widget(&QWidget)` · `add_layout(&L)` · `add_stretch()` · `add_spacing(s)`
QGridLayout extras: `add_widget(w, row, col, row_span, col_span)` · `set_column_stretch(col, stretch)` · `set_row_stretch(row, stretch)`

## Enums and Animation

```rust
pub enum PopupAnimation { Instant, SlideDown }
pub enum ScrollBarPolicy { AsNeeded, AlwaysOff, AlwaysOn }

Animation::set_speed(speed: f32)     // 1.0 = normal, 2.0 = 2x
Animation::duration(base_ms: i32) -> i32
```

There is also a lower-level **free-function layer** (`src/lib.rs`, 103 functions) such as `widget_new()` and `app_exec()`; it uses raw `*mut c_void` handles. The facade is the recommended entry point.

## P1 additions (0.0.1)

- Dialogs: QDialog (exec / accept / reject / result / set_modal), QMessageBox (information / warning / critical / question), QInputDialog::get_text, QFileDialog (get_open_file_name / get_save_file_name / get_existing_directory), QColorDialog::get_color, QFontDialog::get_font
- Window shell: QMainWindow, QMenuBar, QMenu, QAction (on_triggered / set_shortcut / set_checkable / is_checked), QToolBar, QStatusBar, QSystemTrayIcon
- Controls: QRadioButton, QSlider, QProgressBar, QGroupBox, QSplitter, QDialogButtonBox, QFormLayout, QDoubleSpinBox, QDateTimeEdit, QScrollBar
- Text/views: QTextEdit, QTextBrowser, QListWidget, QTableWidget, QTreeWidget (with QTreeWidgetItem)
- Value types: QPoint, QSize, QRect, QColor, QFont, QKeySequence
- Services: QSettings, QShortcut, clipboard_text / clipboard_clear / clipboard_has_text

Full signatures and slot APIs: see `src/facade.rs` (or `cargo doc --open`).

## P2 additions (0.0.2, in development)

- Custom painting: QWidget::on_paint, QPainter, QPen, QBrush, QColor::argb/from_argb
- QPainter: set_antialiasing / save / restore / set_pen / set_brush / set_no_pen / set_no_brush / draw_line / draw_rect / draw_rounded_rect / draw_ellipse / draw_text / draw_text_center / draw_image / set_opacity
- Events: on_mouse_press / on_mouse_release / on_mouse_move / on_double_click / on_wheel / on_key_press / on_key_release / on_focus_in / on_focus_out / on_resize / on_enter / on_leave; MouseEvent · WheelEvent · KeyEvent · ResizeEvent
- QWidget: update / set_mouse_tracking / set_parent
- Animation: QPropertyAnimation (geometry / double / windowOpacity, set_easing, set_loop_count, on_finished); Easing enum

### P2-3 additions

- QPainterPath: new / move_to / line_to / quad_to / cubic_to / close_subpath / add_rect / add_rounded_rect / add_ellipse; QPainter::draw_path / fill_path
- QLinearGradient: new / set_color_at; QPainter::set_brush_gradient
- FocusPolicy: NoFocus / TabFocus / ClickFocus / StrongFocus / WheelFocus; QWidget::set_focus_policy / set_focus / has_focus
- QGraphicsOpacityEffect: set_opacity_effect / clear_opacity_effect

### P2-4 additions

- QImage: from_file / new(width,height) / width / height / is_null / fill / scaled / save
- QPixmap: from_file / from_image / width / height / is_null / scaled / save
- QIcon: from_file / is_null; QWidget::set_window_icon_obj
- QPainter::draw_qimage / draw_pixmap

### P2-5 additions (drag and drop)

- QWidget::set_accept_drops(bool), QWidget::start_drag_text(&str) → i32
- on_drag_enter / on_drag_move / on_drop → DropEvent { x, y, text }
- Events: QEvent::DragEnter(13) / DragMove(14) / Drop(15); auto acceptProposedAction and consume the event

### Frameless windows / locale / global mouse

- Window flags: WINDOW_FLAG_FRAMELESS / STAYS_ON_TOP / TRANSPARENT_FOR_INPUT / DOES_NOT_ACCEPT_FOCUS / NO_DROP_SHADOW / EXPANDED_CLIENT_AREA / NO_TITLEBAR_BACKGROUND
- QWidget: set_window_flag / set_frameless / set_translucent_background / start_system_move / start_system_resize (EDGE_TOP/LEFT/RIGHT/BOTTOM) / hide_macos_titlebar_chrome
- MouseEvent gains global_x / global_y (for manual window move/resize)
- QApplication: system_language / color_scheme → ColorScheme / current_hour
