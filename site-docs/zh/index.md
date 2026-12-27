# Rust-Qt 使用文档

**Rust-Qt** 是 Qt 6 Widgets 的 Rust 绑定。用 Qt 的类名、Qt 的方法名、Qt 的 QSS 和 Qt 的信号/槽习惯，在 Rust 里写桌面界面。

> 本文档 ↔ [English](/Rust-Qt/en/) · [GitHub 仓库](https://github.com/Silent-Studio-CN/Rust-Qt)

![Rust-Qt theme_demo](assets/theme_demo.png)

## 先看一小段

```rust
use rust_qt::*;

fn main() {
    QApplication::init();
    QApplication::set_style("Fusion");
    QApplication::set_style_sheet(include_str!("theme.qss"));

    let mut win = QWidget::new();
    win.set_window_title("Hello Rust-Qt");
    win.resize(480, 240);

    let root = QVBoxLayout::new();
    let mut label = QLabel::new("你好，Qt");
    root.add_widget(&label);

    let mut btn = QPushButton::new("点我");
    btn.set_object_name("OrangeButton");
    btn.on_clicked(|| println!("clicked!"));
    root.add_widget(&btn);

    win.set_layout(&root);
    win.show();
    QApplication::exec();
}
```

## 文档地图

| 页面 | 内容 |
|---|---|
| [安装与第一个窗口](getting-started.md) | 依赖、构建、Qt 路径、运行示例 |
| [核心概念](concepts.md) | Q 前缀、wrapper 生命周期、应用对象、Deref |
| [控件](widgets.md) | 所有已绑定控件 + 每种控件的常用方法 |
| [布局](layouts.md) | QVBoxLayout、QHBoxLayout、QGridLayout |
| [信号与槽](signals-slots.md) | 闭包槽、on_clicked/on_text_edited… |
| [样式与 QSS](styling.md) | Fusion、QSS、theme.qss、对象名 |
| [QComboBox 下拉菜单](combo.md) | 动画、全局速度、滚动条、hover |
| [编译与 Qt 版本](build-and-test/qt-version.md) | Qt 自动发现、支持清单、强制编译 |
| [测试与验收](build-and-test/testing.md) | 验证矩阵、examples、发布前检查 |
| [API Reference](api.md) | 当前 facade 的完整方法表 |
| [常见问题 (FAQ)](faq.md) | Qt QSS 坑 / Windows 构建问题 |
| [开发文档](https://github.com/Silent-Studio-CN/Rust-Qt/tree/main/docs) | 规划、绑定计划、设计、rq-gen |

## 当前状态

- 版本：**0.0.2 · 已发布（2026-12-27）**
- 已验证：macOS arm64 + Windows 10 x64，**Qt 6.11.2**
- Qt 6 only。当前验证版本：Qt 6.11.2；Qt 6.12 LTS 已发布（2026-09-30，最新 6.12.1），尚未纳入验证矩阵
- 公共 API 不暴露 `unsafe`；FFI 留在 crate 内部
- 下载 0.0.2：crates.io 的 [rust-qt](https://crates.io/crates/rust-qt)（`cargo add rust-qt@0.0.2`）· [GitHub Release](https://github.com/Silent-Studio-CN/Rust-Qt/releases/tag/v0.0.2) 的 `rust-qt-0.0.2.zip` 源码包（可作 path dependency）

## 与 Qt 官方文档的关系

Rust-Qt 不是另一套 UI 框架。它的类名、方法名、对象名、QSS 选择器都直接映射 Qt：

- [Qt Widgets 总览](https://doc.qt.io/qt-6/qtwidgets-index.html)
- [Qt 信号与槽](https://doc.qt.io/qt-6/signalsandslots.html)
- [Qt 样式表](https://doc.qt.io/qt-6/stylesheet.html)
- [Qt 对象模型](https://doc.qt.io/qt-6/object.html)

看这些 Qt 文档时，类名本来就是 Q 前缀，用法基本一致；本文档只解释 Rust 侧的偏差点。
