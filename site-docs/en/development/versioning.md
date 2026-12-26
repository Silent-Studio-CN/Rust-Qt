# Versioning policy

> Source: [language/docs/VERSIONING.en.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/language/docs/VERSIONING.en.md)

Rust-Qt uses `MAJOR.MINOR.PATCH` (SemVer).

## 0.0.x: completion phase

0.0.x is the completion phase. Each release pushes Rust-Qt toward "near-zero translation loss from Qt": class names, method names, signal/slot and QSS behaviour map directly to Qt, so someone who knows Qt barely has to relearn Rust-Qt.

**0.1.0 is the end of this line**: before 0.1.0 the everyday Qt Widgets surface should be close to zero-translation-loss coverage.

## After 0.1.0: the leading 0 is a guard digit

After 0.1.0 the leading 0 does not move by default:

- normal updates change only the last two digits: 0.1.0 → 0.1.1 → 0.2.0 …
- only when we start modifying Qt itself (for example patching it for Rust performance or security), or an equally large foundational change, does the first digit become 1.

## Explicitly not planned

- A self-built QPainter replacement renderer: not on the current roadmap; it may only be discussed as a separate item after 0.1.x.
