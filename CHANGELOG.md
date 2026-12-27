# Changelog

## 0.0.2 — 2026-12-27

- P2：QPainter 自绘、事件、QPropertyAnimation/QEasingCurve、QPainterPath、QLinearGradient、QImage/QPixmap/QIcon、拖放
- 无边框窗口：macOS 原生圆角 + 系统阴影；标题栏拖动 / 右下角缩放；Windows 直角 FramelessWindowHint
- Qt 构建：已验证版本清单 qt-support.txt + 自动扫描 + RUST_QT_ALLOW_UNTESTED 强制开关 + RUST_QT_SUPPORT_FILE
- Code review：raw FFI 收为 pub(crate)、QObject 析构清槽表、QTreeWidgetItem 生命周期、timer panic 边界、字体/颜色输入校验
- 验证：macOS arm64 + Windows 10 x64，Qt 6.11.2
- 详见 [docs/releases/v0.0.2.md](docs/releases/v0.0.2.md)

## 0.0.1 — 2026-12-26

首个公开发行版（首发）。

- P0 基础：C++ shim + Rust FFI、Q 前缀 facade、闭包槽、macOS/Windows 构建
- P1 常用面：对话框、窗口壳、常用控件、文本/视图、值类型、QSettings、QShortcut、剪贴板
- 257 FFI wrappers / 277 facade methods / 55 pub structs
- 详见 [docs/releases/v0.0.1.md](docs/releases/v0.0.1.md)
