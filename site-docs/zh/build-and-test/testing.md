# 测试与验收

> [English](/Rust-Qt/en/build-and-test/testing/) · [返回首页](../index.md) · [编译与 Qt 版本](qt-version.md)

## 当前验证矩阵

- **macOS arm64**：Qt 6.11.2
- **Windows 10 x64**：Qt 6.11.2 `msvc2022_64`
- **Linux**：未实测（计划在 0.1.0 之前）

当前验证是 **手工验收**；仓库里还没有自动化的 Rust 单元/集成测试（`#[test]`）。发布前必须按 [发布前检查清单](../development/release-checklist.md) 做独立 code review 与回归。

## 构建与跑示例

在仓库根目录：

```bash
cargo build --examples
cargo run --example smoke
cargo run --example theme_demo
cargo run --example p1_window
cargo run --example p2_paint
cargo run --example p2_anim
cargo run --example p2_shapes
cargo run --example p2_image
cargo run --example p2_dnd
cargo run --example p2_frameless
```

- `theme_demo`：Fluent QSS / ComboBox / 动画的视觉基准
- `p2_frameless`：macOS 原生圆角 + 自定义标题栏、标题栏拖动、右下角缩放；Windows 走直角 frameless
- macOS 上也用鼠标拖拽检查无边框窗口（标题栏拖动、右下角缩放），确认内容跟随新尺寸铺满

## 新增 Qt 版本到清单前

1. 安装该 Qt 版本，`RUST_QT_DIR` 指过去
2. 跑全部相关 examples，至少在 macOS + Windows 验证
3. 如果发现不兼容，先修复再改 [`qt-support.txt`](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/qt-support.txt) / 版本说明
4. 更新文档站与 [FAQ](../faq.md)

## 发布前

- 跑 [发布前检查清单](../development/release-checklist.md) 的五段：独立 code review、构建回归、文档站、发布物、法务/品牌
- 文档站双语言严格构建：

```bash
python3 -m mkdocs build --strict -f mkdocs.yml
python3 -m mkdocs build --strict -f mkdocs.en.yml
```
