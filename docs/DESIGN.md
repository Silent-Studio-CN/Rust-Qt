# Rust-Qt — Design Notes

## Boundary

- `cpp/qtshim.cpp` exports a small C ABI: create Qt objects, set properties, connect signals.
- `src/lib.rs` wraps that ABI in Rust functions.
- Only the Qt classes the current consumers need are exposed (94 pub functions today).

## Qt mental model

Rust-Qt mirrors Qt rather than hiding it:

- Q-prefixed types: `QPushButton`, `QLabel`, `QLineEdit`, `QVBoxLayout` (facade layer — in progress).
- Qt-style signal/slot names: `on_clicked`, `on_text_edited`, `on_toggled`.
- Object names drive QSS — the exact same selectors as Qt.
- Single GUI thread, signal callbacks invoked on it.

## Current binding layer

The 0.1 layer is function-based (fast to bring up):

- `Widget = *mut c_void` raw handles
- `app_init / app_exec / app_set_style_sheet`
- `widget_new / widget_show / widget_resize / widget_set_object_name`
- `label_new`, `button_new`, `lineedit_new`, ...
- `connect_clicked(w, Some(extern_c_fn))`

## Next layer: Q-style facade and slots

```rust
QPushButton::new("开始分析")
    .object_name("OrangeButton")
    .on_clicked(|| { ... });
```

Slots are Rust closures stored in a thread-local slot registry and invoked on the GUI thread.
The public facade must not expose `unsafe`.

## Lifetime / handle model

Current iteration uses raw widget pointers held by the UI struct.
A future version uses a handle registry with generation counters (JQt-style) to prevent dangling widget access.

## Build

- macOS: Qt frameworks via `build.rs` (WEBTOOL_QT_DIR, default ~/Qt/6.11.2/macos).
- Windows (planned, M0): D:/Qt/6.11.2/msvc2022_64 + MSVC vcvars64; build.rs is macOS-only today.

## Qt QSS pitfalls we hit (2026-12-26)

- **QComboBox popup style vs maxVisibleItems**: with Fusion/macOS `QStyle::SH_ComboBox_Popup` = true, a non-editable combo ignores `maxVisibleItems`. Fix: `QComboBox { combobox-popup: 0; }` (list-style popup). Same change also removes the menu-style scroll arrow.
- **Scroll indicator cell background (the bottom rectangle)**: in menu-style combos, the ▼ scroll-indicator is a separate subcontrol with its own background rect — Mac shows it same-color, Windows black. It is not an animation artifact; eliminate it by list-style + style the QScrollBar subcontrols as a capsule.
- **Subcontrols are separate paint surfaces**: an unstyled subcontrol still paints its native background. Cover scrollbars (`add-line`, `sub-line`, `add-page`, `page`) and drop-downs in QSS or switch the popup style.
- **Combo popup shadow**: QStyle/platform window shadow adds a gray halo. Set `Qt::NoDropShadowWindowHint` on the popup top-level window.
- **Popup geometry must be read after layout settles**: do the SlideDown animation from `QTimer::singleShot(0, popup, ...)`; measuring right after `showPopup()` gives a stale height → reusable blank band.
- Global animation speed: `Animation::set_speed(f32)`; per-widget opt-out `QComboBox::set_use_global_animation(false)`.
## WYSIWYG bounds rule (from user feedback)

**What you see is what it occupies.** A control's painted shape, layout box and hit box must match.
Never leave an invisible B (transparent/same-color subcontrol, unstyled scroll indicator, dead padding) next to a visible A.
Every QSS subcontrol must have visible styling or be removed (e.g. map its height to 0 / switch popup style).
- **border-radius must not exceed half the short side**: Qt ignores the rounding when it does (e.g. 6px-wide handle + radius 4 → square). Use width 8 + margin 0 + radius 4 for a capsule scrollbar.
- Combo item hover highlight is on by default (`QComboBox QAbstractItemView::item:hover`); `QComboBox::set_item_hover_effect(false)` disables it via `itemHover` dynamic property.
