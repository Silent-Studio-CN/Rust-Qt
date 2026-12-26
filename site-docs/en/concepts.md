# Core concepts

> [简体中文](/Rust-Qt/concepts/) · [Back to index](index.md)

## Q-prefixed: the API is Qt

Facade types are named `Q…`: `QWidget`, `QLabel`, `QPushButton`, `QLineEdit`, `QLayout`. Method names also follow Qt (`set_object_name`, `set_window_title`, `set_style_sheet`):

- Qt `QWidget` → Rust [QWidget](api.md#qwidget) ([Qt docs](https://doc.qt.io/qt-6/qwidget.html))
- Qt `QPushButton::clicked` → `on_clicked(slot)` ([Qt docs](https://doc.qt.io/qt-6/qpushbutton.html))
- Qt object name → `set_object_name("OrangeButton")` → QSS `#OrangeButton`

## What a wrapper is

`QWidget`, `QLabel` and similar types are numeric handles to real Qt objects (internally `*mut c_void`; no `unsafe` in the public API).

- They do **not** own the Qt object. After `add_widget(&widget)` / `set_layout(&layout)`, Qt's parent ownership applies.
- This alpha has no Clone/Drop lifetime management. Keep the Rust locals in scope until `QApplication::exec()` returns.
- A handle registry with generation counters is planned (safety follow-up in the plan).

Typical usage:

```rust
let mut label = QLabel::new("hi");
label.set_object_name("PageTitle");   // returns &mut Self, chainable
label.set_word_wrap(true);
```

Every widget type implements `Deref<Target = QWidget>` and `DerefMut`; QWidget methods work on all of them.

## QApplication

`QApplication::init()` comes first and is called once per process; use `QApplication::exec()` to start the event loop.

```rust
QApplication::init();
QApplication::set_application_name("My App");
QApplication::set_style("Fusion");  // consistent QStyle, see [Qt QStyle](https://doc.qt.io/qt-6/qstyle.html)
QApplication::set_style_sheet(css);  // app-wide QSS, see [Qt Style Sheets](https://doc.qt.io/qt-6/stylesheet.html)
QApplication::exec();
```

## Object names and QSS

QSS uses object names and dynamic properties:

```rust
btn.set_object_name("OrangeButton");   // QSS: QPushButton#OrangeButton { ... }
btn.set_property_bool("active", true); // QSS: QPushButton[active="true"] { ... }
```

Qt references: [Style Sheets](https://doc.qt.io/qt-6/stylesheet.html) · [syntax](https://doc.qt.io/qt-6/stylesheet-syntax.html) · [reference](https://doc.qt.io/qt-6/stylesheet-reference.html).

## Differences from Qt

| Qt | Rust-Qt |
|---|---|
| `QObject::connect(btn, &QPushButton::clicked, …)` | `btn.on_clicked(|| …)` |
| `setObjectName()` | `set_object_name()` (snake_case) |
| `setParent()` manual parent | usually `layout.add_widget()`; parent is set automatically |
| subclassing + event override | facade methods now; custom paint/event in P2 |
| pointers / implicit sharing | raw pointer wrappers in this alpha; handle registry later |
