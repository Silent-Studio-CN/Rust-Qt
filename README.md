<div align="center">

简体中文 · [English](language/README.en.md)

</div>

**文档站：** https://silent-studio-cn.github.io/Rust-Qt/ · [English](https://silent-studio-cn.github.io/Rust-Qt/en/)

# Rust-Qt

**Rust-Qt —— Rust 的 Qt 绑定。** 让 Rust 开发者用最优雅的方式写出漂亮的 Qt 桌面应用。

Rust-Qt 是面向 **Qt 6 Widgets** 的 Rust 绑定。它要补上 QML-first 的 Rust/Qt 项目留下的空档：Rust 用户应该能一等一地使用经典 Qt Widgets 工具包——Q 前缀控件、Qt 风格信号/槽，以及你已经熟悉的同一套 QSS。

Rust-Qt 在开放中开发，并由 **WebTool 8.0** 吃自己的狗粮——一个用 Rust 编写、使用 Qt Widgets 界面的网络诊断桌面工具。我们做 Rust-Qt，是因为 WebTool 必须用 Rust 写，同时保留真正的 Qt Widgets UI，并且对每一个像素有完全控制。绑定的每一部分都被这个真实应用检验：从窗口外壳到 QSS 主题和后台工作。

> 状态：**0.0.2 · 已发布（2026-12-27）**。面向 Qt 6 Widgets 的 Rust 绑定——P2：自定义绘制、事件、属性动画 + 原生 macOS 圆角无边框 + Qt 构建检测。

> Rust-Qt 是独立的社区项目，与 Qt Group 无隶属或背书关系。Qt 是 The Qt Company Ltd. 的注册商标。

## 下载

- crates.io（推荐）：[rust-qt 0.0.2](https://crates.io/crates/rust-qt) → `cargo add rust-qt@0.0.2`
- [GitHub Release v0.0.2](https://github.com/Silent-Studio-CN/Rust-Qt/releases/tag/v0.0.2)：`rust-qt-0.0.2.zip` 源码包；解压后可用 `rust-qt = { path = "../rust-qt-0.0.2" }`
- 示例源码在 `examples/`，不再发布 demo 二进制包。

## 空档

成熟的 Rust/Qt 项目都是 QML-first：

- **cxx-qt** —— QObject/QML/CMake 集成很好，但没有 QWidgets API
- **qmetaobject-rs** —— 面向 QML
- **qtrs** —— 社区年轻的 Qt6 Widgets 绑定（builder 风格 API）；一个相关实验
- **qt_widgets / rust-qt-binding-generator** —— Qt5 时代，已经死了

Qt 官方有 C++ 和 Python (PySide) 绑定；Rust 侧，官方的 **Qt Bridge for Rust** 目前提供的是 Qt Quick/QML 后端的 **Technology Preview**（Qt 6.10+，[官方博客](https://www.qt.io/blog/qt-bridges-technology-preview-rust-csharp)），它不是完整 Qt API 绑定，也不暴露 QWidget。这里仍有 **Qt 6 Widgets-first**、支持 QSS、围绕 Qt 信号/槽模型构建的 Rust 绑定的空档。Rust-Qt 就是那个项目。

## 原则

- **Qt 要像 Qt**：`QPushButton`、`QLabel`、`QLineEdit`、`QVBoxLayout`、object name、QSS、信号/槽。
- **槽是一等公民**：用 Qt 风格 `on_clicked`、`on_text_edited`、`on_toggled` 把 Rust 闭包/方法接到信号上。
- **外面安全，里面是裸的**：公共 API 不暴露 `unsafe`，FFI 留在绑定 crate 内部。
- **只做 Qt 6** —— 盯一个受支持的 Qt 版本，不做博物馆展品。
- **需求驱动**：WebTool 是第一个消费者；从它需要的东西开始，再为生态扩绑定。

## 当前覆盖（0.0.2）

- 应用：QApplication、QTimer、样式表、窗口图标、剪贴板
- 窗口壳：QMainWindow、QMenuBar、QMenu、QAction、QToolBar、QStatusBar、QSystemTrayIcon
- 控件：QWidget、QFrame、QLabel、QPushButton、QLineEdit、QPlainTextEdit、QCheckBox、QSpinBox、QDoubleSpinBox、QComboBox、QTabWidget、QStackedWidget、QScrollArea、QRadioButton、QSlider、QProgressBar、QGroupBox、QSplitter、QDialogButtonBox、QFormLayout、QDateTimeEdit、QScrollBar、QTextEdit、QTextBrowser、QListWidget、QTableWidget、QTreeWidget
- 对话框：QDialog、QMessageBox、QInputDialog、QFileDialog、QColorDialog、QFontDialog
- 布局：QVBoxLayout、QHBoxLayout、QGridLayout、QFormLayout
- 值类型：QPoint、QSize、QRect、QColor、QFont、QKeySequence
- 其它：QSettings、QShortcut、剪贴板读取/写入/清空
- 信号 / 槽：on_clicked、on_text_edited、on_text_changed、on_toggled、on_value_changed、on_current_index_changed、on_current_changed、on_triggered、on_current_row_changed、on_cell_clicked、on_date_time_changed、on_accepted、on_rejected、on_activated
- QSS：community/fluent/theme.qss（Fluent 主题，10.7KB）
- Combo：SlideDown 开/反向关动画、全局动画速度 + 单控件豁免、胶囊滚动条、hover 高亮、无阴影 popup
- P2-1 / P2-2（0.0.2）：`on_paint(|p: &QPainter| ...)`、QPainter / QPen / QBrush、mouse/key/wheel/focus/resize 事件、`QPropertyAnimation` + Easing、QPainterPath、QLinearGradient、QImage、QPixmap、QIcon、FocusPolicy、opacity effect、拖放/QMimeData、无边框窗口（原生 macOS 圆角 + 手动拖动/缩放）、`set_mouse_tracking`、`update`、`set_parent`
- 已验证：macOS arm64 与 Windows 10 x64，Qt 6.11.2

## 要求

- Rust 1.85+（MSRV 未定）
- 带开发头文件/框架的 Qt 6
- macOS arm64 与 Windows x64 已实测（Qt 6.11.2）
- **Linux：计划在 0.1.0 之前发布；之后每次更新都会继续包含 Linux**

`build.rs` 通过 `RUST_QT_DIR`（兼容旧 `WEBTOOL_QT_DIR` 和 `QTDIR`）找 Qt；否则自动扫描 macOS 的 `~/Qt/*/macos`、`~/.local/Qt/*/macos` 或 Windows 的 `D:/Qt/*`、`C:/Qt/*`、`%USERPROFILE%/Qt/*`（需要 MSVC + `vcvars64.bat`，并检查 `Qt6Core/Gui/Widgets/Svg.lib` 是否存在）。

- 已验证版本清单：仓库根 `qt-support.txt`（当前 `6.11.2`）
- 扫描到清单里的版本 → 直接编译
- 只扫描到清单外版本 → 报错并列出检测到的 Qt 版本；确认风险后设 `RUST_QT_ALLOW_UNTESTED=1` 强制编译（会输出 `cargo:warning` 提示该版本未实测）
- 用户自定义支持清单：`RUST_QT_SUPPORT_FILE=/path/to/qt-support.txt`（升级不覆盖，改坏自负）
- 详细说明：[编译与 Qt 版本](https://silent-studio-cn.github.io/Rust-Qt/build-and-test/qt-version/) · [测试与验收](https://silent-studio-cn.github.io/Rust-Qt/build-and-test/testing/)

```bash
RUST_QT_DIR="$HOME/Qt/6.11.2/macos" cargo run --example theme_demo
```

## 示例

```rust
use rust_qt::*;

fn main() {
    QApplication::init();
    QApplication::set_style("Fusion"); // 所有平台统一 QStyle
    QApplication::set_style_sheet("QPushButton { border-radius: 4px; }");

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt");
    win.resize(420, 220);

    let root = QVBoxLayout::new();
    let mut btn = QPushButton::new("Click me");
    btn.on_clicked(|| println!("clicked!"));
    root.add_widget(&btn);

    win.set_layout(&root);
    win.show();
    QTimer::single_shot(1500, QApplication::quit);
    QApplication::exec();
}
```

Q 前缀的控件/槽 facade（P0）已经实现：`QWidget` / `QLabel` / `QPushButton` / `QLineEdit` / ...，以及 `on_clicked(|| ...)` 这样的闭包槽（见 `docs/DESIGN.md`）。

## 路线图

完整绑定计划见 **[docs/BINDING-PLAN.md](docs/BINDING-PLAN.md)**（L1/L2/L3 分级、P0–P4 批次、工业模块）。当前状态见 **[docs/PLAN.md](docs/PLAN.md)**。

### 阶段总览（0.0.2 已发布）

| 阶段 | 内容 | 状态 |
|---|---|---|
| **P0** | 地基：C++ shim / FFI / 双平台 build / Q facade + 槽 / theme | ✅ 已完成 |
| **P1** | 常用控件、对话框、窗口壳 | ✅ 已完成（0.0.1） |
| **P2** | 绘制 / 事件 / 动画 | ✅ 已发布（0.0.2） |
| **P3** | 异步 / 线程 / 系统 | ⬜ |
| **P4** | 工业模块 | ⬜ |

- [x] P0：最小 Qt 6 Widgets C++ shim + FFI + Q facade + 闭包槽 + theme（macOS arm64 + Windows x64 已验证）
- [x] P1：对话框、窗口壳、常用控件、文本/视图、值类型、QSettings/QShortcut（0.0.1 完成）
- [x] API 文档站：GitHub Pages 中英双语
- [x] P2：绘制 / 事件 / 动画（0.0.2 已发布）
- [ ] 句柄注册表 + 安全所有权模型 / 线程感知信号
- [ ] Linux build 说明（Ubuntu VM 待验证；计划 0.1.0 之前）
- [x] 自定义绘制钩子（QPainter）

所有文档：

- [0.0.2 发布说明](docs/releases/v0.0.2.md)
- [0.0.1 发布说明](docs/releases/v0.0.1.md)

- [规划](docs/PLAN.md) · [绑定计划](docs/BINDING-PLAN.md) · [设计](docs/DESIGN.md) · [生成器](docs/GENERATOR.md) · [槽](docs/SLOTS.md)

## 社区素材

- [community/fluent](community/README.md) — Fluent QSS 主题（MIT OR Apache-2.0，可免费商用）

## 许可证

MIT OR Apache-2.0。

Rust-Qt 是 SilentStudio 让 Qt 在别的语言里成为一等公民的实验之一（另见 **JQt**，Java 版）。
