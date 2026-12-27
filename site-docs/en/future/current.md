# Current version

> [简体中文](/Rust-Qt/future/current/) · [Back to index](../index.md) · [Next update](next.md)

## Released: 0.0.1 (2026-12-26)

- The latest crates.io release is **0.0.1**; the GitHub Release carries only the source zip + checksums
- Covers P0 / P1: Qt 6 Widgets facade, common widgets, dialogs, window shell, QSS, Combo animation, etc.
- 0.0.1 does **not** include P2 (painting / events / animation), native macOS rounded frameless windows, Qt version auto-detection and later changes

## In development: 0.0.2 (unreleased)

- `Cargo.toml` is already `0.0.2`, but there is no tag, crates.io publish or GitHub Release yet
- P2 implementation complete: QPainter painting, events, QPropertyAnimation, QPainterPath, gradients, QImage/QPixmap/QIcon, drag & drop, frameless windows
- macOS frameless uses native rounded corners + system shadow with native title/buttons hidden; manual titlebar drag and bottom-right resize
- Qt version auto-discovery + `qt-support.txt` verified list + `RUST_QT_ALLOW_UNTESTED=1` forced builds
- Code-review fixes: raw FFI is `pub(crate)`, slot registries cleared on QObject destruction, QTreeWidgetItem lifetime, font/property guards, timer panic boundary, etc.
- Fluent light starter (`starter/`) source is in the repo; basic/full zips are not packaged or uploaded yet

**Publishing 0.0.2 requires explicit approval from the project owner.** The [pre-release checklist](../development/release-checklist.md) is mandatory.

## Related

- [Next update](next.md)
- [Plan](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/language/docs/PLAN.en.md) · [Binding plan](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/language/docs/BINDING-PLAN.en.md)
