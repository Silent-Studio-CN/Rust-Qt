# Rust-Qt — 设计笔记

> 源文件： [docs/DESIGN.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/DESIGN.md)

## 边界

- `cpp/qtshim.cpp` 导出很小的 C ABI：建 Qt 对象、设属性、连信号。
- `src/lib.rs` 把这些 ABI 包成 Rust 函数（103 个公开 wrapper）。
- `src/facade.rs` 提供 Q 前缀 facade（110 个方法）。
- 只暴露当前消费者需要的 Qt 类。

## Qt 心智模型

Rust-Qt 像 Qt 而不是把 Qt 藏起来：

- Q 前缀类型：`QPushButton`、`QLabel`、`QLineEdit`、`QVBoxLayout`（facade 已实现）。
- Qt 风格信号/槽名：`on_clicked`、`on_text_edited`、`on_toggled`。
- object name 驱动 QSS——和 Qt 一模一样的选择器。
- GUI 单线程，信号回调在 GUI 线程调用。

## 当前绑定层

底层是函数式的：

- `Widget = *mut c_void` 裸句柄
- `app_init / app_exec / app_set_style_sheet`
- `widget_new / widget_show / widget_resize / widget_set_object_name`
- `label_new`、`button_new`、`lineedit_new`，…
- `connect_clicked(w, Some(extern_c_fn))`

## Q 风格 facade 与槽（已实现）

```rust
let mut btn = QPushButton::new("开始分析");
btn.set_object_name("OrangeButton");
btn.on_clicked(|| { ... });
```

槽是存在 thread-local 注册表里的 Rust 闭包，在 GUI 线程被调用；公共 facade 不暴露 `unsafe`。

## 生命周期 / 句柄模型

当前迭代用 UI 结构体持有的裸 widget 指针。
未来用带 generation counter 的句柄注册表（JQt 风格）防止悬空 widget。

## 构建

- macOS：通过 build.rs 找 Qt frameworks，默认 ~/Qt/6.11.2/macos。
- Windows：D:/Qt/6.11.2/msvc2022_64 + MSVC vcvars64；`/Zc:__cplusplus` 必须；链接 Qt6Core/Gui/Widgets/Svg.lib。
- Linux 分支已写（include+lib），待 Ubuntu VM 实测。
- 环境变量：`RUST_QT_DIR`（兼容旧 `WEBTOOL_QT_DIR`）。

## 踩过的 Qt QSS 坑（2026-12-26）

- **QComboBox popup 风格 vs maxVisibleItems**：Fusion/macOS 的 `QStyle::SH_ComboBox_Popup` = true 时，非可编辑 combo 会忽略 `maxVisibleItems`。修法：`QComboBox { combobox-popup: 0; }`（list 式 popup）。这个改动也去掉了 menu 式的滚动箭头。
- **滚动指示器 cell 背景（底部那个矩形）**：menu 式 combo 的 ▼ 滚动指示器是独立 subcontrol，自带背景矩形——Mac 同色、Windows 露黑。它不是动画 artifcat；用 list 式 + 给 QScrollBar subcontrol 做胶囊来消除。
- **subcontrol 是独立绘制面**：未写样的 subcontrol 仍会画原生背景。QSS 里要覆盖 scrollbar（add-line、sub-line、add-page、page）和 drop-down，或换 popup 风格。
- **Combo popup 阴影**：QStyle/平台窗口阴影会加一圈灰边。给 popup 顶层窗设 `Qt::NoDropShadowWindowHint`。
- **popup geometry 必须等布局稳定再读**：用 `QTimer::singleShot(0, popup, ...)` 后再做 SlideDown；`showPopup()` 后立刻读 geometry 是旧的 → 会留下空白带。
- **全局动画速度**：`Animation::set_speed(f32)`；单控件豁免 `QComboBox::set_use_global_animation(false)`。
- **border-radius 不能超过短边一半**：超过 Qt 会无视圆角（例：6px 宽 handle + radius 4 → 直角）。胶囊滚动条用 width 8 + margin 0 + radius 4。
- **Combo item hover 高亮**默认开（`QComboBox QAbstractItemView::item:hover`）；`QComboBox::set_item_hover_effect(false)` 用动态属性 `itemHover` 关掉。

## WYSIWYG 边界规则

**看得到多少，就占多少。** 控件的 painted shape、layout box、hit box 必须一致。
不许在可见的 A 旁边留一个看不见的 B（透明/同色 subcontrol、未写样的 scroll indicator、死 padding）。
每个 QSS subcontrol 要么有可见样式，要么去掉（height 0 / 换 popup style）。
