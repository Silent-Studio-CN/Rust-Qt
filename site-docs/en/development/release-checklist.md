# Release checklist

> Source: [language/docs/RELEASE-CHECKLIST.en.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/language/docs/RELEASE-CHECKLIST.en.md)

Run before every 0.0.x release; no tag and no publish until done.

## 1. Independent code review (at least one round)

Focus on:

- **FFI safety boundary**: raw pointers / `unsafe` must not be reachable from safe public API (raw wrappers stay `pub(crate)`)
- **Event type safety**: check the event kind before downcasting QEvent
- **Callback lifetime**: clear Rust slot registries when a QObject is destroyed; no address-reuse ghost slots
- **Ownership**: handles after setParent / setLayout die with the parent/widget; QTreeWidgetItem is bound to the tree by a lifetime
- **String ownership**: C++ `to_utf8` uses `malloc`; Rust `take_string` always frees with `rq_free`
- **Input validation**: font point size, empty property names, null pointers
- **Performance**: per-frame `draw_image(path)` re-reads the disk; cache QImage / QPixmap

Record what is real vs false positive; fix only real and worthwhile findings; mention them in the commit message.

## 2. Build and regression

- `cargo build --examples` passes
- Run key examples: p2_paint, p2_anim, p2_shapes, p2_image, p2_dnd, p2_frameless, starter
- macOS and Windows; state untested platforms in the release notes
- Platform-specific: macOS native rounded corners; Windows frameless square corners are acceptable

- Only add verified Qt versions to `qt-support.txt`; record the tested platforms in the commit/release notes

## 3. Documentation site

- `mkdocs build --strict` passes for both languages
- API counts, version, new APIs, known limitations and official Qt + Rust status (Qt Bridge for Rust is a Qt Quick/QML Technology Preview, not a full binding) are current

## 4. Release artifacts

- **No demo binary packages on GitHub Release**
- Attach only the source zip / `.crate` / checksums and release notes
- crates.io is the main channel; follow VERSIONING.md

## 5. Legal / brand

- README states: independent community project, not affiliated with or endorsed by Qt Group
- Do not use the Qt logo; do not imply an official product name
- When bundling Qt runtime, check LGPL license text, notices and relinking obligations
