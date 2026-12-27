# 当前版本

> [English](/Rust-Qt/en/current/) · [返回首页](index.md) · [下一次更新](future/next.md)

## 已发布：0.0.2（2026-12-27）

- crates.io 最新版本：**0.0.2**；GitHub Release v0.0.2 提供源码 zip、`.crate` 与 `SHA256SUMS.txt`（不提供 demo 二进制包）
- [0.0.2 发布说明](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/releases/v0.0.2.md)
- P2 自绘 / 事件 / 属性动画：QPainterPath、渐变、QImage / QPixmap / QIcon、拖放、无边框窗口
- macOS 无边框使用系统原生圆角 + 系统阴影（隐藏原生标题 / 交通灯）；Windows 走 `FramelessWindowHint` 直角路径；手动拖动 / 缩放已验证
- Qt 版本自动扫描 + `qt-support.txt` 已验证清单 + `RUST_QT_ALLOW_UNTESTED=1` 强制编译
- Code review 修复：raw FFI 收为 `pub(crate)`、QObject 析构清槽表、QTreeWidgetItem 生命周期、timer panic 边界等
- 已验证：macOS arm64 + Windows 10 x64，Qt 6.11.2
- Starter 示例从 0.0.2 中撤出，计划在 0.0.3 / 0.0.4 再精调

## 上一个版本：0.0.1（2026-12-26）

- 第一个公开版：P0 / P1（控件、对话框、窗口壳、QSS、Combo 动画等）
- 0.0.1 不包含 P2、macOS 原生圆角无边框、Qt 版本自动检测与 review 加固

## 相关

- [下一次更新](future/next.md)
- [规划](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/PLAN.md) · [绑定计划](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/BINDING-PLAN.md)
