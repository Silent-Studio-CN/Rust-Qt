<div align="center">

简体中文 · [English](../../language/community/fluent.en.md)

</div>

# Fluent 主题

Rust-Qt 的 Fluent 风格 QSS 主题，供 theme_demo 与社区项目使用。

![preview](preview.png)

## 文件

- `theme.qss` — 主题 QSS（包含 `__ASSET_DIR__` 占位符）
- `assets/` — theme.qss 引用的 SVG（chevron-down/up、check、logo、gear、app-icon）
- `preview.png` — theme_demo 截图

## 用法

```rust
QApplication::set_style("Fusion");
let asset_dir = std::path::Path::new("path/to/community/fluent/assets")
    .canonicalize().unwrap().to_string_lossy().replace('\\', "/");
let css = include_str!("community/fluent/theme.qss").replace("__ASSET_DIR__", &asset_dir);
QApplication::set_style_sheet(&css);
```

注意：主题里的胶囊滚动条/Combo popup 依赖 `combobox-popup: 0` 与 `border-radius` 不超过短边一半的规则，详见 docs/DESIGN.md。

## 来源与许可

- 由 Rust-Qt 维护的社区素材；设计参考 Microsoft Fluent UI，非 Microsoft 官方发行物
- 许可：**MIT OR Apache-2.0**，可免费用于生产项目
