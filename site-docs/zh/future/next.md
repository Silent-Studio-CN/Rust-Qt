# 下一次更新

> [English](/Rust-Qt/en/future/next/) · [返回首页](../index.md) · [当前版本](current.md)

> 计划不是承诺；实际发布内容以 release notes 和 `git tag` 为准。

## 下一次发布：0.0.2

0.0.2 目前是**开发中、未发布**状态，也是下一次发布。预计包含：

- **P2 绘制 / 事件 / 动画**：QPainter、QPen/QBrush、QPainterPath、QLinearGradient、QImage/QPixmap/QIcon、QPropertyAnimation/Easing、焦点/透明度、拖放、事件钩子
- **无边框窗口**：macOS `ExpandedClientAreaHint | NoTitleBarBackgroundHint` + 原生圆角/阴影 + 自定义标题栏；手动拖动、右下角缩放；`MouseEvent.global_x/global_y`
- **Qt 构建体验**：扫描多个 Qt 版本、`qt-support.txt` 支持清单、`RUST_QT_ALLOW_UNTESTED=1` 强制编译 + warning、`RUST_QT_SUPPORT_FILE`、正确 Windows 路径提示
- **Starter**：`starter/` 源码（Fluent light 欢迎页 + 内置教程 + 中英自动切换）；basic/full zip 是否随 0.0.2 一起发**待定**
- **Code review 修复**：raw FFI 私有化、QObject 析构清理槽表、QTreeWidgetItem 生命周期、timer panic 边界、字体/颜色参数校验、发布前审查清单
- **文档**：编译 & 测试分组、当前版本 / 未来文档、官方 Qt Bridge for Rust 状态说明、独立社区声明

发布前置条件：

- 项目所有者明确同意发布
- 完成 [发布前检查清单](../development/release-checklist.md)
- 决定 starter zip 是否随该版本发布

## 0.0.2 之后（计划中）

- **Linux 验证**（目标：0.1.0 之前）
- **自动化测试**：目前只有 examples 与手工验收，没有 `#[test]`
- 代码健壮性：单个槽 `disconnect`、更多句柄生命周期/所有权模型
- starter basic / full zip（full 自带 Qt 环境）
- rq-gen、CI、0.1.0 里程碑（Qt 使用几乎零翻译损耗）

完整长期规划见 [绑定计划](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/BINDING-PLAN.md)。
