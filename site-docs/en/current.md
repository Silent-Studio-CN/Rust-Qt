# Current version

> [简体中文](/Rust-Qt/current/) · [Back to index](index.md) · [Next update](future/next.md)

## Released: 0.0.2 (2026-12-27)

- Latest crates.io version: **0.0.2**; GitHub Release v0.0.2 provides the source zip, `.crate` and `SHA256SUMS.txt` (no demo binary packages)
- [0.0.2 release notes](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/language/releases/v0.0.2.en.md)
- P2 painting / events / property animation: QPainterPath, gradients, QImage / QPixmap / QIcon, drag & drop, frameless windows
- macOS frameless uses native rounded corners + system shadow (native title/traffic lights hidden); Windows uses the `FramelessWindowHint` square path; manual move / resize verified
- Qt version auto-discovery + `qt-support.txt` verified list + `RUST_QT_ALLOW_UNTESTED=1` forced builds
- Code-review fixes: raw FFI is `pub(crate)`, slot registries are cleared on QObject destruction, QTreeWidgetItem lifetime, timer panic boundary, etc.
- Verified: macOS arm64 + Windows 10 x64, Qt 6.11.2
- The Starter example was withdrawn from 0.0.2 and is planned for refinement in 0.0.3 / 0.0.4

## Previous version: 0.0.1 (2026-12-26)

- First public release: P0 / P1 (widgets, dialogs, window shell, QSS, Combo animation, etc.)
- 0.0.1 does not include P2, native macOS rounded frameless windows, Qt version auto-detection or the review hardening

## Related

- [Next update](future/next.md)
- [Plan](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/language/docs/PLAN.en.md) · [Binding plan](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/language/docs/BINDING-PLAN.en.md)
