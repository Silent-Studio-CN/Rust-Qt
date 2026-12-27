# Next update

> [简体中文](/Rust-Qt/future/next/) · [Back to index](../index.md) · [Current version](current.md)

> Plans are not promises; the actual release is defined by release notes and `git tag`.

## Next release: 0.0.2

0.0.2 is **in development and unreleased**, and is the next release. Expected contents:

- **P2 painting / events / animation**: QPainter, QPen/QBrush, QPainterPath, QLinearGradient, QImage/QPixmap/QIcon, QPropertyAnimation/Easing, focus/opacity, drag & drop, event hooks
- **Frameless windows**: macOS `ExpandedClientAreaHint | NoTitleBarBackgroundHint` + native rounded corners/shadow + custom titlebar; manual move and bottom-right resize; `MouseEvent.global_x/global_y`
- **Qt build experience**: multi-version scanning, `qt-support.txt` verified list, `RUST_QT_ALLOW_UNTESTED=1` forced build + warning, `RUST_QT_SUPPORT_FILE`, correct Windows path guidance
- **Starter**: `starter/` source (Fluent light welcome page, built-in tutorials, zh/en auto-switch); whether basic/full zips ship with 0.0.2 is **to be decided**
- **Code-review fixes**: raw FFI private, slot cleanup on QObject destruction, QTreeWidgetItem lifetime, timer panic boundary, font/color validation, pre-release checklist
- **Docs**: Build & test section, current/future pages, official Qt Bridge for Rust status, independent-community disclaimer

Preconditions for release:

- Explicit approval from the project owner
- Complete the [pre-release checklist](../development/release-checklist.md)
- Decide whether starter zips ship in this release

## After 0.0.2 (planned)

- **Linux verification** (target: before 0.1.0)
- **Automated tests**: currently only examples and manual checks, no `#[test]`
- Robustness: per-slot `disconnect`, more handle lifetime/ownership modeling
- Starter basic / full zips (full bundles Qt)
- rq-gen, CI, 0.1.0 milestone (near-zero-translation-loss Qt usage)

See the [binding plan](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/language/docs/BINDING-PLAN.en.md) for the long-term plan.
