# 当前版本

> [English](/Rust-Qt/en/future/current/) · [返回首页](../index.md) · [下一次更新](next.md)

## 已发布：0.0.1（2026-12-26）

- crates.io 当前最新版本是 **0.0.1**；GitHub Release 只挂源码 zip + 校验和
- 覆盖 P0 / P1：Qt 6 Widgets facade、常用控件、对话框、窗口壳、QSS、Combo 动画等
- 0.0.1 **不包含** P2（自绘 / 事件 / 动画）、macOS 原生圆角无边框、Qt 版本自动检测等后续改动

## 开发中：0.0.2（未发布）

- `Cargo.toml` 已经是 `0.0.2`，但还没有 tag、crates.io 发布或 GitHub Release
- P2 功能开发完成：QPainter 自绘、事件、QPropertyAnimation、QPainterPath、渐变、QImage/QPixmap/QIcon、拖放、无边框窗口
- macOS 无边框改为系统原生圆角 + 系统阴影，隐藏原生标题/按钮，标题栏拖动与右下角缩放手动实现
- Qt 版本自动扫描 + `qt-support.txt` 已验证清单 + `RUST_QT_ALLOW_UNTESTED=1` 强制编译
- Code review 修复：raw FFI 收为 `pub(crate)`、QObject 析构清槽表、QTreeWidgetItem 生命周期、字体/属性校验、timer panic 边界等
- Fluent light starter（`starter/`）源码在仓库里；basic/full zip 尚未打包/上传

**0.0.2 的发布需要项目所有者明确放行。** 发布前必须走 [发布前检查清单](../development/release-checklist.md)。

## 相关

- [下一次更新](next.md)
- [规划](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/PLAN.md) · [绑定计划](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/BINDING-PLAN.md)
