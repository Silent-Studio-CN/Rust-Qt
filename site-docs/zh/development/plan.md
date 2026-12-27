# Rust-Qt 规划 — 2026-12-27（状态更新）

> 源文件：[docs/PLAN.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/PLAN.md)

## 快照（0.0.2 已发布 · 2026-12-27）

- 仓库：https://github.com/Silent-Studio-CN/Rust-Qt
- 代码：src/lib.rs 917 行 · src/facade.rs 1402 · cpp/qtshim.cpp 958
- 公共面：376 个 facade 方法（69 个 pub struct）；内部 raw FFI wrapper 362 个（pub(crate)，不对外）
- Facade 类型：55 个 Q 前缀类型（窗口、布局、控件、对话框、菜单、值类型、QSettings、QShortcut…）
- 信号/槽：on_clicked、on_text_edited、on_text_changed、on_toggled、on_value_changed、on_current_index_changed、on_current_changed、on_triggered、on_current_row_changed、on_cell_clicked、on_date_time_changed、on_accepted、on_rejected、on_activated
- QSS：community/fluent/theme.qss + Fluent 主题；theme_demo 是视觉基准
- 动画 API：Animation::set_speed；PopupAnimation Instant/SlideDown；popup 关闭反向动画；单控件 set_use_global_animation
- Combo：无阴影 popup（NoDropShadowWindowHint）、combobox-popup:0（list 式）、胶囊滚动条、item:hover 高亮 + set_item_hover_effect、max visible/滚动策略、200ms InOutCubic 关闭
- 已验证：macOS arm64 Qt 6.11.2 + Windows 10 x64 Qt 6.11.2 msvc2022_64，同 commit；Windows 通过 session 1 前台显示
- WebTool Rust-Qt demo 是第一个消费者，目前在 Rust-Qt 本身聚焦期间暂停。

## 阶段完成情况（与 BINDING-PLAN 的 P 阶段对齐）

### P0.1 — 双平台基线 — ✅ 完成（2026-12-26）
- [x] OS 感知 build.rs：macOS frameworks；Windows include + Qt6Core/Gui/Widgets/Svg.lib；Linux 分支
- [x] RUST_QT_DIR 环境变量；MSVC 的 /Zc:__cplusplus + /permissive-
- [x] Windows x64 smoke 编译 + 运行；macOS arm64 smoke
- [x] Windows 前台：Task Scheduler Interactive token session 1
- [x] 用户实测：点按钮 → Rust 回调 → 终端 clicked!

### P0.2 — Qt 风格 facade + 信号/槽 — ✅ 完成（2026-12-26）
- [x] Q 前缀控件/布局类 + Qt 风格方法名
- [x] 闭包槽注册表 + signal trampoline（thread-local，GUI 线程）
- [x] QApplication / QTimer facade；公共 API 无 unsafe
- [x] smoke 改用 facade 重写
- [x] theme_demo + 完整 theme.qss，macOS/Windows 双平台
- [x] Combo popup：箭头、圆角、阴影、hover、胶囊滚动条、开/关动画、全局速度 + 豁免
- [x] 用户双平台目测验收（P0.2 “两个都好了”）

### P1 — 常用控件 / 对话框 — ✅ 已完成（0.0.1）
- QDialog、QMessageBox、QInputDialog、QFileDialog、QColorDialog、QFontDialog
- QMainWindow、QMenuBar、QMenu、QAction、QToolBar、QStatusBar
- QFormLayout、QSplitter、QGroupBox、QRadioButton、QSlider、QProgressBar、QDialogButtonBox
- QTextEdit/QTextBrowser、QListWidget/QTableWidget/QTreeWidget
- 值类型：QColor/QFont/QPoint/QSize/QRect/QKeySequence
- QSettings、QShortcut

### P2 — 绘制 / 事件 / 动画 — ✅ 已发布（0.0.2）
- [x] QPainter、QPen、QBrush、QPainterPath、QPixmap、QImage、QIcon
- [x] paintEvent / mouse / key / focus / resize / wheel / event filter 钩子
- [x] QPropertyAnimation、QEasingCurve（focus underline / 按压手感）
- [x] 原生 macOS 圆角无边框（ExpandedClientAreaHint）、手动拖动/缩放
- [x] Qt 版本自动检测、qt-support.txt 支持清单、RUST_QT_ALLOW_UNTESTED 强制开关

### 横切 — rq-gen（Qt 7/8/9 就绪）
- Qt metatypes JSON + libclang AST → model → 生成 cpp/*.inc + Rust
- golden 快照；Qt 6.8 LTS / 6.11 / 6.12 编译矩阵

### 横切 — 打包 / CI
- GitHub Actions macOS arm64 + Windows x64
- Cargo crate 为主；JQt 式 per-platform 发布包
- LGPL 动态链接合规

## 工作规则

- 每次改动都在 macOS 和 Windows x64 各跑一遍才算 done。
- 公共 API 安全；`unsafe` 留在绑定 crate 内部。
- Qt API 和命名优先；Rust 惯用法只在它不和 Qt 打架时用。
- 反馈协议：同 commit 同一个 example 在双平台并排起；Windows 用 Task Scheduler Interactive token session 1，永不 offscreen。
- WYSIWYG：painted shape = layout box = hit box（不许有看不见的 B）。
- Qt QSS 坑：见 DESIGN.md。

## 接下来三步

1. 0.0.2 已发布（2026-12-27）；下一步 0.0.3 / 0.0.4（Starter 示例精调）
2. Linux 验证（0.1.0 之前）
3. rq-gen 与打包 (0.1.0)
