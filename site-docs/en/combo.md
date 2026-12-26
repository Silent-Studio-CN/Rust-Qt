# QComboBox popup

> [简体中文](/Rust-Qt/combo/) · [Back to index](index.md)

`QComboBox` wraps [Qt QComboBox](https://doc.qt.io/qt-6/qcombobox.html) and adds a configurable popup experience. By default nothing changes except through QSS.

## Basics

```rust
let mut combo = QComboBox::new();
combo.add_item("HTTP");
combo.add_item("HTTPS");
combo.add_item("TCP");
combo.set_current_index(0);
combo.on_current_index_changed(|i| println!("index = {i}"));

let text = combo.current_text();
let n = combo.count();
combo.set_editable(true);
combo.clear();
```

## Open and close animation

Default is `PopupAnimation::Instant` — it does not change Qt's default.

```rust
combo.set_popup_animation(PopupAnimation::SlideDown);        // open: expand from height 0
combo.set_popup_close_animation(PopupAnimation::SlideDown);  // close: reverse collapse
```

- Not set = Instant
- When set = 200 ms; open uses OutCubic, close uses InOutCubic
- Clicking outside and selecting an item both go through the close animation (override of hidePopup)
- Note: Esc closes the Qt popup window directly and does not go through this close animation

## Global animation speed and per-widget opt-out

```rust
Animation::set_speed(2.0);                      // global 2x
combo.set_use_global_animation(false);          // this combo is not affected
```

- Both are resettable: set speed to 1.0 to return to normal
- At present only the combo popup animation consumes the global speed; future animations should call `Animation::duration(base)`

## Scrollbar (when the list exceeds its height)

```rust
combo.set_popup_max_visible_items(5);                            // at most 5 rows, scrolls beyond
combo.set_popup_scrollbar_policy(ScrollBarPolicy::AsNeeded);     // AsNeeded / AlwaysOff / AlwaysOn
```

- The capsule scrollbar comes from theme.qss (transparent track, rounded handle, no arrow buttons)
- For max_visible_items to work, QSS must set `QComboBox { combobox-popup: 0; }`; otherwise Fusion/macOS ignores it (see [Styling and QSS](styling.md))
- Rounded scrollbar handles: `width 8 + margin 0 + border-radius 4` — Qt ignores radii larger than half the short side

## Hover highlight (optional)

On by default (`QComboBox QAbstractItemView::item:hover` paints a light blue background and border).

```rust
combo.set_item_hover_effect(false);   // developer can turn it off
```

## Other bound behaviour

- The popup is a borderless top-level window with no shadow (NoDropShadowWindowHint)
- 5-row scrolling, hover highlight, the capsule scrollbar and animation speed all come from theme.qss + the facade
- Under macOS accessibility the combo is an `AXMenuButton`; list items are `AXCell`
