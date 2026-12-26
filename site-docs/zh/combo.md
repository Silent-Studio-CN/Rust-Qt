# QComboBox 下拉菜单

> [English](/Rust-Qt/en/combo/) · [返回首页](index.md)

`QComboBox` 是对 [Qt QComboBox](https://doc.qt.io/qt-6/qcombobox.html) 的包装，另外加了一层可配置的 popup 体验（默认都不改变 Qt 行为，除 QSS）。

## 基础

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

## 弹出动画：开与关都要开发者选

默认 `PopupAnimation::Instant`$（不改 Qt 默认）。

```rust
combo.set_popup_animation(PopupAnimation::SlideDown);        // 打开：从高度 0 向下展开
combo.set_popup_close_animation(PopupAnimation::SlideDown);  // 关闭：反向收缩
```

- 不设 = Instant（闪现）
- 设置了 = 200ms；打开 OutCubic，关闭 InOutCubic
- 点击空白、选完项都是走 close animation（override hidePopup）
- 提示：Esc 是 Qt popup 窗口级关闭，不适配这个 close 动画（Qt 自身行为）

## 全局动画速度 + 单控件豁免

```rust
Animation::set_speed(2.0);                      // 全局 2×，所有动画走这里
combo.set_use_global_animation(false);          // 这个 combo 不受全局速度管
```

- 都是按钮：`reset` 到 1.0 恢复正常
- 现阶段只有 combo popup 动画消费了这条全局设置；后续所有动画都会从 `Animation::duration(base)` 取时长

## 滚动条（列表超出高度时）

```rust
combo.set_popup_max_visible_items(5);                            // 最多显示 5 行，超出滚动
combo.set_popup_scrollbar_policy(ScrollBarPolicy::AsNeeded);     // AsNeeded / AlwaysOff / AlwaysOn
```

- 样式来自 theme.qss 的 **胶囊滚动条**（透明 track、圆角 handle、无上下箭头）
- 注意：要让 max_visible_items 生效，theme.qss 必须写 `QComboBox { combobox-popup: 0; }`；否则 Fusion/macOS 会忽略这个属性（见 [样式与 QSS](styling.md)）
- 给滚动条做圆角时：`width 8 + margin 0 + border-radius 4`（超过短边一半 Qt 就无视）

## hover 高亮（可关）

默认开启（主题里 `QComboBox QAbstractItemView::item:hover` 会画浅蓝底+浅蓝边）。

```rust
combo.set_item_hover_effect(false);   // 开发者可关掉
```

## 其他已绑定的行为

- popup 是无阴影的顶层窗口（NoDropShadowWindowHint）
- 5 行滚动、hover 高亮、胶囊滚动条、动画速度都是**默认 theme.qss + facade** 提供的
- 可访问性（macOS AX）下，combo 是 `AXMenuButton`，列表项是 `AXCell`——我们的 CUA 实测依赖这个
