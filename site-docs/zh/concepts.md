# 核心概念

> [English](/Rust-Qt/en/concepts/) · [返回首页](index.md)

## Q 前缀：API 就是 Qt

Rust-Qt 的 facade 都叫 `Q…`：`QWidget`、`QLabel`、`QPushButton`、`QLineEdit`、`QLayout`。方法名也和 Qt 一致：`set_object_name`、`set_window_title`、`set_style_sheet`。对应关系：

- Qt 的 `QWidget` → Rust 的 [QWidget](api.md#qwidget)（[Qt 文档](https://doc.qt.io/qt-6/qwidget.html)）
- Qt 的 `QPushButton::clicked` → `on_clicked(slot)`（[Qt 文档](https://doc.qt.io/qt-6/qpushbutton.html)）
- Qt 的 object name → `set_object_name("OrangeButton")` → QSS 的 `#OrangeButton`

## wrapper 是什么

`QWidget`、`QLabel` 等都是**指向真实 Qt 对象的数值句柄**（内部是 `*mut c_void`，外面没有 `unsafe`）。

- 它们**不是 Qt 对象的拥有者**：`add_widget(&widget)` / `set_layout(&layout)` 之后 Qt 用 parent 关系接管生命周期
- 当前没有 Clone / Drop 的析构管理；请让 Rust 局部变量活到 `QApplication::exec()` 结束
- 之后会加 handle registry（generation counter）做悬空保护——这是 PLAN 里剩下的安全所有权工作

访问控件常用手段：

```rust
let mut label = QLabel::new("hi");
label.set_object_name("PageTitle");   // 返回 &mut Self，可以链式
label.set_word_wrap(true);
```

每个控件类型都 `Deref<Target = QWidget>`（`DerefMut`），所以 QWidget 的方法都能直接用。

## QApplication

`QApplication::init()` 要最先调；整个进程只调一次；然后用 `QApplication::exec()` 进入事件循环。

```rust
QApplication::init();
QApplication::set_application_name("My App");
QApplication::set_style("Fusion");  // 一致 QStyle，见 [Qt QStyle](https://doc.qt.io/qt-6/qstyle.html)
QApplication::set_style_sheet(css);  // 全应用 QSS，见 [Qt 样式表](https://doc.qt.io/qt-6/stylesheet.html)
QApplication::exec();
```

## 对象命名与 QSS

QSS 只认 object name 与动态属性：

```rust
btn.set_object_name("OrangeButton");   // QSS: QPushButton#OrangeButton { ... }
btn.set_property_bool("active", true); // QSS: QPushButton[active="true"] { ... }
```

Qt QSS 文档：[Qt Style Sheets](https://doc.qt.io/qt-6/stylesheet.html) · [样式表语法](https://doc.qt.io/qt-6/stylesheet-syntax.html) · [样式表参考](https://doc.qt.io/qt-6/stylesheet-reference.html)。

## 与 Qt 的差别

| Qt | Rust-Qt |
|---|---|
| `QObject::connect(btn, &QPushButton::clicked, …)` | `btn.on_clicked(|| …)` |
| `setObjectName()` | `set_object_name()`（snake_case） |
| `setParent()` 手动 parent | 常见路径走 `layout.add_widget()`；parent 自动设置 |
| 直接子类化 + override event | 目前通过 facade 方法；自定义 paint / event 在 P2 |
| 指针 / 隐式共享 | 这个 alpha 用 raw pointer wrapper；将来 handle registry |
