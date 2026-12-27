# Testing and verification

> [简体中文](/Rust-Qt/build-and-test/testing/) · [Back to index](../index.md) · [Compiling and Qt versions](qt-version.md)

## Current verification matrix

- **macOS arm64**: Qt 6.11.2
- **Windows 10 x64**: Qt 6.11.2 `msvc2022_64`
- **Linux**: untested (planned before 0.1.0)

Verification is currently **manual**; the repo has no automated Rust unit/integration tests (`#[test]`). Before any release, follow the [pre-release checklist](../development/release-checklist.md) for independent code review and regression.

## Build and run examples

From the repo root:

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

- `theme_demo`: visual baseline for Fluent QSS / ComboBox / animation
- `p2_frameless`: native macOS rounded corners + custom titlebar, titlebar drag and bottom-right resize; square frameless path on Windows
- On macOS, also check frameless windows with a real mouse drag (titlebar drag, bottom-right resize) and confirm content fills the new size

## Before adding a Qt version to the list

1. Install that Qt version and point `RUST_QT_DIR` at it
2. Run the relevant examples, on macOS and Windows at minimum
3. Fix incompatibilities before touching [`qt-support.txt`](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/qt-support.txt) / release notes
4. Update the docs site and [FAQ](../faq.md)

## Before a release

- Complete all five sections of the [pre-release checklist](../development/release-checklist.md): independent code review, build regression, docs site, release artifacts, legal/brand
- Strict-build both language docs:

```bash
python3 -m mkdocs build --strict -f mkdocs.yml
python3 -m mkdocs build --strict -f mkdocs.en.yml
```
