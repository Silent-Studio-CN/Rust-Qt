# FAQ

> [简体中文](/Rust-Qt/faq/) · [Back to index](index.md)

## Qt 6

**Which Qt version is supported?**  
Tested on **Qt 6.11.2** (macOS arm64 and Windows 10 x64). Qt 6.12 LTS has been released, but the local 6.12 kits are not complete for both platforms yet; Qt 6.8 LTS is untested. Qt 6 only.

**Windows error C1189: "Qt requires a C++17 compiler … /Zc:__cplusplus"?**  
Qt 6.11 requires `/Zc:__cplusplus` on MSVC. `build.rs` adds `/Zc:__cplusplus` and `/permissive-`; make sure you are on the recent `build.rs`.

**LNK1181 cannot open QtCore.lib?**  
On Windows the import libraries are named `Qt6Core.lib` etc. Our build.rs uses the Qt6* names. Check that `RUST_QT_DIR` points to a Qt 6 msvc kit.

**Windows cannot find cl.exe / link.exe?**  
Call `vcvars64.bat` first (VS 18 Insiders: `VC/Auxiliary/Build/vcvars64.bat`), set `RUST_QT_DIR` to `.../msvc2022_64`, and put its bin directory on PATH.

**Linux?**  
The include/lib branch in `build.rs` is written but not yet verified (Ubuntu VM is pending).

## QSS / widgets

**set_max_visible_items does nothing on QComboBox?**  
With Fusion/macOS `SH_ComboBox_Popup=true`, a non-editable combo ignores maxVisibleItems. Add `QComboBox { combobox-popup: 0; }` to the stylesheet (list-style).

**A rectangle below the list has the background colour (macOS) or black (Windows)?**  
That is the background of the menu-style combo's ▼ scroll-indicator cell (a separate subcontrol). `combobox-popup:0` removes it; QScrollBar capsule QSS takes over scrolling.

**The scrollbar handle is square although border-radius is set?**  
Qt ignores a radius larger than half the short side. Use `width 8 + margin 0 + radius 4`. Previously width 8 with 1px horizontal margin left 6 px, so radius 4 was ignored.

**There is an ugly shadow around the popup?**  
It is the QStyle/platform window shadow. Set `Qt::NoDropShadowWindowHint` on the popup top-level window (already done in showPopup).

**macOS shows a check mark and different indentation in the combo list?**  
The macOS QStyle draws a check mark for the current item. Use `QApplication::set_style("Fusion")` and `combobox-popup:0`.

**The SlideDown animation leaves a blank band / skips a frame?**  
Read geometry only after layout settles (`QTimer::singleShot(0, ...)`) and guard re-entrant hidePopup (otherwise the hide cycle runs twice). The current implementation handles this (200 ms InOutCubic close).

**Can I disable the hover highlight?**  
Yes: `combo.set_item_hover_effect(false)`. It is on by default.

**Global animation speed?**  
`Animation::set_speed(2.0)`. A single combo can opt out with `set_use_global_animation(false)`.

## Other

**Where are the development plan, design and rq-gen docs?**  
[docs/PLAN.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/PLAN.md) · [BINDING-PLAN](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/BINDING-PLAN.md) · [DESIGN](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/DESIGN.md) · [GENERATOR](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/GENERATOR.md) · [SLOTS](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/SLOTS.md)
