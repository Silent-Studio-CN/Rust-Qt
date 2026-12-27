# 常见问题 (FAQ)

> [English](/Rust-Qt/en/faq/) · [返回首页](index.md)

## Qt 6 相关

**Q: 支持哪些 Qt 版本？**  
A: 已验证 **Qt 6.11.2**（macOS arm64 + Windows 10 x64）。Qt 6.12 LTS 已发布，但尚未纳入验证矩阵；6.8 LTS 同样未验证。当前仅支持 Qt 6。

main（0.0.2 开发版）的 `build.rs` 会自动扫描 Qt 版本并对照 `qt-support.txt`；只找到未验证版本时默认拒绝编译。详见 [编译与 Qt 版本](build-and-test/qt-version.md)。

**Q: Windows 报 C1189 “Qt requires a C++17 compiler … /Zc:__cplusplus”？**  
A: 这是 Qt 6.11 的 MSVC 要求。`build.rs` 已加 `/Zc:__cplusplus` + `/permissive-`；你只需确认走的是我们最新的 `build.rs`。

**Q: 链接报 LNK1181 找不到 QtCore.lib？**  
A: Windows 的 import lib 名是 `Qt6Core.lib` 之类，不是 `QtCore.lib`。我们的 build.rs 已经用 Qt6* 的 lib 名。

**Q: Windows 构建说找不到 cl.exe / link.exe？**  
A: 先 call `vcvars64.bat`（VS 18 Insiders 里 `VC/Auxiliary/Build/vcvars64.bat`），`RUST_QT_DIR` 指到 `.../msvc2022_64`，并把它的 bin 加到 PATH。没有 vcvars 的普通 shell 里 cargo 找不到链接器。

**Q: Linux 呢？**  
A: include/lib 分支在 `build.rs` 写了但还没实测（Ubuntu VM 待验证）。报问题欢迎指出。

**Q: 只装了我自己的 Qt 版本，`build.rs` 不让编译？**  
A: main（0.0.2）会扫描标准安装目录，只找到清单外版本时默认报错并列出检测到的版本。确认风险后设置 `RUST_QT_ALLOW_UNTESTED=1` 可强制编译（会输出 warning）；也可以用 `RUST_QT_SUPPORT_FILE` 指向自己的支持清单。见 [编译与 Qt 版本](build-and-test/qt-version.md)。

**Q: Qt 官方不是有 Rust 支持了吗？**  
A: 官方有 **Qt Bridge for Rust**（Technology Preview，Qt 6.10+），但它是 Qt Quick/QML 的 Rust 后端，不是完整 Qt API 绑定、不暴露 QWidget。Rust-Qt 是 Qt 6 Widgets-first 绑定，二者互补。见 [官方博客](https://www.qt.io/blog/qt-bridges-technology-preview-rust-csharp) 与 [Qt Bridges 文档](https://doc-snapshots.qt.io/qtbridges-dev/)。

## QSS / 控件

**Q: 为什么 QComboBox 的 set_max_visible_items 没有效果？**  
A: Fusion/macOS 的 `SH_ComboBox_Popup=true` 下，非可编辑 combo 会忽略 maxVisibleItems。在 stylesheet 加 `QComboBox { combobox-popup: 0; }`（list 式）即可。

**Q: 下拉菜单底部有一块与底色同色（Mac）/ 黑色（Windows）的矩形？**  
A: 那是 menu 式 combo 的 ▼ 滚动指示器 cell 的背景（独立 subcontrol）。用 `combobox-popup:0` 改 list 式就消失；滚动条交给 QScrollBar 胶囊 QSS。

**Q: 为什么滚动条 handle 是直角，明明写了 border-radius？**  
A: Qt 的 border-radius 不能超过短边的一半。`width 8 + margin 0 + radius 4` 才是胶囊。之前 width 8 但左右 margin 1 → 6px，radius 4 被无视。

**Q: 为什么会有一圈很难看的 popup 阴影？**  
A: QStyle/平台窗口的阴影。给 popup 顶层窗口设 `Qt::NoDropShadowWindowHint`（我们已在 showPopup 里）。

**Q: QComboBox 下拉时只有当前项有 ✓（mac）或缩进不同？**  
A: macOS 的 QStyle 会给当前项画 checkmark。先 `QApplication::set_style("Fusion")`，再 `combobox-popup:0`，两者都解决。

**Q: popup 的 SlideDown 动画，为什么底部会多一段空白/回弹一帧？**  
A: 1) 必须在 layout settle 后（`QTimer::singleShot(0, ...)`）再读 geometry 做动画；2) 隐藏时要挡 re-entrant hidePopup，否则会跑两次。当前实现已处理（200ms InOutCubic close）。

**Q: hover 高亮可以去掉吗？**  
A: 可以：`combo.set_item_hover_effect(false)`。默认开。

**Q: 全局动画速度影响？**  
A: `Animation::set_speed(2.0)`。单个 combo 可用 `set_use_global_animation(false)` 排除。

## 其它

**Q: 在哪里看开发计划 / 设计 / rq-gen？**  
A: [docs/PLAN.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/PLAN.md) · [BINDING-PLAN](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/BINDING-PLAN.md) · [DESIGN](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/DESIGN.md) · [GENERATOR](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/GENERATOR.md) · [SLOTS](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/SLOTS.md)
