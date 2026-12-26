# 样式与 QSS

> [English](/Rust-Qt/en/styling/) · [返回首页](index.md)

Rust-Qt 直接使用 Qt 官方 [Qt Style Sheets](https://doc.qt.io/qt-6/stylesheet.html)（QSS）。不需要学新语法。

## 1. 统一 QStyle：Fusion

不同系统默认的 QStyle 行为不同（例：macOS 的 combo popup 会在当前项画 ✓、带额外缩进）。为了让双平台一致，theme_demo 在启动时切到 Fusion：

```rust
QApplication::init();
QApplication::set_style("Fusion");
```

（对应 [QApplication::setStyle](https://doc.qt.io/qt-6/qapplication.html#style-prop) / [QStyle](https://doc.qt.io/qt-6/qstyle.html)。）

## 2. 应用 QSS

```rust
let css = include_str!("assets/theme.qss");
QApplication::set_style_sheet(css);
```

theme_demo 用的是 10.7KB 的 Fluent 主题（[community/fluent/theme.qss](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/community/fluent/theme.qss)）。也可以用

```rust
widget.set_style_sheet("QLineEdit { border: 1px solid #ccc; border-radius: 4px; }");
```

给单个控件加更局部的样式（对应 [QWidget::setStyleSheet](https://doc.qt.io/qt-6/qwidget.html#styleSheet-prop)）。

## 3. 对象名与动态属性

```rust
btn.set_object_name("OrangeButton");       // QSS: QPushButton#OrangeButton {...}
btn.set_property_bool("active", true);     // QSS: QPushButton[active="true"] {...}
```

选择器语法与 Qt 完全一致（[样式表语法](https://doc.qt.io/qt-6/stylesheet-syntax.html)、[样式表参考](https://doc.qt.io/qt-6/stylesheet-reference.html)）。

## 4. 常见坑（务必看）

这些是 Rust-Qt 在双平台踩过的真实问题，完整版见 [docs/DESIGN.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/DESIGN.md)：

1. **QComboBox 的 maxVisibleItems 在 Fusion/macOS 不生效**：`QStyle::SH_ComboBox_Popup=true` 时对非可编辑 combo 会被忽略。加 `QComboBox { combobox-popup: 0; }`（list 式）。
2. **menu 式 combo 的 ▼ 滚动指示器自带背景矩形**：Mac 同色、Windows 露黑。用 list 式 + 自绘胶囊滚动条消除。
3. **border-radius 不能超过短边一半**：6px 宽 handle + radius 4 → Qt 会无视圆角变直角。胶囊要做 width 8 / margin 0 / radius 4。
4. **popup 阴影**：给 popup 顶层窗口设 `Qt::NoDropShadowWindowHint`（Rust-Qt 已处理）。
5. **geometry 要等 layout settle**：动画要在 `QTimer::singleShot(0, ...)` 后再读。
6. **未写的 QSS subcontrol 仍会画原生背景**：scrollbar 的 add-line / sub-line / add-page / page 都要写。

**WYSIWYG 规则**：painted shape = layout box = hit box。不要留下看不见但占空间的 B。

## 5. 动画相关的 QSS

`:pressed` 可以用 padding 变化做「下压」；按下的手感由 QSS 的 `:pressed` 状态决定（theme_demo 的 OrangeButton/GrayButton 就是）。属性动画（SlideDown、全局动画速度）见 [QComboBox 专页](combo.md)。

关键全局 API：

```rust
Animation::set_speed(2.0);   // 全局动画 2×（duration / speed）
```
