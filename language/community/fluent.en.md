<div align="center">

[简体中文](../../community/fluent/README.md) · English

</div>

# Fluent theme

Rust-Qt's Fluent-style QSS theme, used by theme_demo and community projects.

![preview](preview.png)

## Files

- `theme.qss` — the theme QSS (contains a `__ASSET_DIR__` placeholder)
- `assets/` — SVGs referenced by theme.qss (chevron-down/up, check, logo, gear, app-icon)
- `preview.png` — theme_demo screenshot

## Usage

```rust
QApplication::set_style("Fusion");
let asset_dir = std::path::Path::new("path/to/community/fluent/assets")
    .canonicalize().unwrap().to_string_lossy().replace('\\', "/");
let css = include_str!("community/fluent/theme.qss").replace("__ASSET_DIR__", &asset_dir);
QApplication::set_style_sheet(&css);
```

Note: the capsule scrollbar/Combo popup rules in this theme rely on `combobox-popup: 0` and border-radius <= half the short side (see docs/DESIGN.md).

## Origin and license

- Community asset maintained by Rust-Qt; design inspired by Microsoft Fluent UI, not an official Microsoft release
- License: **MIT OR Apache-2.0**, free for production use
