# Styling and QSS

> [简体中文](/Rust-Qt/styling/) · [Back to index](index.md)

Rust-Qt uses Qt's official [Qt Style Sheets](https://doc.qt.io/qt-6/stylesheet.html) (QSS) directly. There is no new syntax to learn.

## 1. Unified QStyle: Fusion

Default QStyle behaviour differs by platform (for example, the macOS combo popup adds a check mark and extra indent for the current item). For consistency, theme_demo switches to Fusion at startup:

```rust
QApplication::init();
QApplication::set_style("Fusion");
```

See [QApplication::setStyle](https://doc.qt.io/qt-6/qapplication.html#style-prop) and [QStyle](https://doc.qt.io/qt-6/qstyle.html).

## 2. Applying QSS

```rust
let css = include_str!("assets/theme.qss");
QApplication::set_style_sheet(css);
```

theme_demo uses a 10.7 KB Fluent theme ([community/fluent/theme.qss](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/community/fluent/theme.qss)). You can also style one widget:

```rust
widget.set_style_sheet("QLineEdit { border: 1px solid #ccc; border-radius: 4px; }");
```

See [QWidget::setStyleSheet](https://doc.qt.io/qt-6/qwidget.html#styleSheet-prop).

## 3. Object names and dynamic properties

```rust
btn.set_object_name("OrangeButton");       // QSS: QPushButton#OrangeButton {...}
btn.set_property_bool("active", true);     // QSS: QPushButton[active="true"] {...}
```

The selector syntax is identical to Qt ([syntax](https://doc.qt.io/qt-6/stylesheet-syntax.html), [reference](https://doc.qt.io/qt-6/stylesheet-reference.html)).

## 4. Pitfalls

These are real issues encountered while building Rust-Qt on macOS and Windows; see [docs/DESIGN.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/DESIGN.md) for details:

1. **QComboBox maxVisibleItems is ignored with Fusion/macOS**: with `QStyle::SH_ComboBox_Popup=true`, non-editable combos ignore it. Add `QComboBox { combobox-popup: 0; }` (list-style).
2. **The ▼ scroll-indicator of a menu-style combo has its own background rectangle**: same color on macOS, black on Windows. Use list-style plus our capsule scrollbar.
3. **border-radius cannot exceed half the short side**: a 6 px-wide handle with radius 4 becomes square. For a capsule use width 8, margin 0, radius 4.
4. **Popup shadow**: set `Qt::NoDropShadowWindowHint` on the popup top-level window (Rust-Qt does this).
5. **Read geometry after layout settles**: animate after `QTimer::singleShot(0, ...)`.
6. **Unstyled QSS subcontrols still paint their native background**: style scrollbar add-line / sub-line / add-page / page too.

**WYSIWYG rule**: painted shape = layout box = hit box. Do not leave an invisible B that occupies space.

## 5. Animation-related styling

The `:pressed` state can shift padding for a pressed feel (theme_demo's OrangeButton/GrayButton do this). For property animation and the global animation speed, see [QComboBox](combo.md).

```rust
Animation::set_speed(2.0);   // global 2x (duration / speed)
```
