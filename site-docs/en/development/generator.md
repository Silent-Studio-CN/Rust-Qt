# Rust-Qt Generator Plan

> Source: [language/docs/GENERATOR.en.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/language/docs/GENERATOR.en.md)

Hand-writing every binding is only the bootstrap, not the long-term plan. Qt 7/8/9 must be a regenerate job, not a rewrite.

## What jqt-gen does (and what we borrow)

JQt's `tools/jqt-gen` (Rust) has the right shape:

```
jqt-gen fetch <classes>   # Qt members doc -> JSON model
jqt-gen plan <class>      # compare model with current implementation -> gaps
jqt-gen generate <class>  # emit pass-through method skeletons
```

The key idea is a **fine-tuned generator plus golden examples** — generate the boring 95%, hand-write only where the semantic layer requires a human decision. We keep this idea, but optimise the input: Qt docs HTML is a fragile source.

## Rust-Qt: rq-gen

```
cargo run -p rq-gen -- fetch <classes>     # from local Qt headers/metatypes
cargo run -p rq-gen -- plan  <class>       # model vs current bindings
cargo run -p rq-gen -- generate <class>    # emit cpp/*.inc + src/generated/*.rs
cargo run -p rq-gen -- verify              # golden diff + compile checks
```

### Data sources (priority)

1. **Qt metatype JSON** shipped with the Qt installation (`QT_DIR/metatypes/*.json`)
2. **clang AST** over the installed Qt headers (libclang), for exact signatures / defaults / overloads
3. Qt online docs as a fallback only

Not HTML scraping if avoidable.

### Generator layers

- **L1 — stable manual core (written once)**: QApplication, object lifetime, event loop, QSS, callback trampoline, C ABI.
- **L2 — policy/semantic file (hand-edited, small)**: type mapping (QString ↔ Rust String, QList...), ownership (parent vs owned), skip list, signal names, void* safety.
- **L3 — generated surface (100% generator)**: per-class C++ shim functions and Rust wrapper functions.

Qt7/Qt8/Qt9: rerun rq-gen against the new headers; only L1/L2 are adjusted when Qt's object model changes. No per-class hand-writing.

### Verification

- deterministic generator output + golden snapshots
- compile + smoke matrix: Qt 6.8 LTS, 6.11, 6.12, macOS arm64 first; Windows/Linux next
- one sample app per release that links every generated family

## Packaging

### Rust-first (primary)

```toml
[dependencies]
rust-qt = "0.0.1"
```

Standard Cargo source crate: user has Qt 6 SDK; build.rs locates Qt frameworks/headers and links QtCore/QtGui/QtWidgets (+ QtSvg if needed).

### JQt-style per-platform release packets (secondary)

We also mirror JQt's release habit so non-Cargo users can consume it:

```
rust-qt-<ver>-macos-arm64.zip      # librust_qt.dylib + headers + licenses + Qt frameworks/plugins (LGPL notices)
rust-qt-<ver>-windows-x64.zip      # rust_qt.dll + headers + Qt6*.dll + platforms/ + qt.conf
rust-qt-<ver>-linux-x64.tar.gz     # librust_qt.so + headers + licenses
```

Notes:
- the dynamic library exposes a C ABI (stable); Rust users should normally use the crate, not the prebuilt dylib
- Qt is LGPLv3: dynamic link, include licenses/notices, do not statically link Qt into the release dylib
- rpath/plugin-path details follow JQt's packaging lessons (Qt DLL beside exe, qt.conf Plugins = ., plugin path env fallback)
- CI matrix: OS × arch (macOS arm64/x64, Windows x64, Linux x64) × Qt (6.8 LTS + current)
