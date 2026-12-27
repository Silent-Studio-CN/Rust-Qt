# 自定义绘制、事件与动画

> [English](/Rust-Qt/en/custom-paint/) · [返回首页](index.md)

自 0.0.2 起，Rust-Qt 暴露了 Qt 的 paintEvent / QPainter 标准扩展点。

## on_paint

```rust
let mut w = QWidget::new();   // 底层是 RqWidget（QWidget 子类）
w.on_paint(|p| {
    p.set_antialiasing(true);
    p.set_brush(&QBrush::solid(QColor::from_hex("#2563EB").unwrap()));
    p.set_pen(&QPen::new(QColor::from_hex("#60A5FA").unwrap()).width(2.0));
    p.draw_rounded_rect(&QRect::new(0, 0, 300, 120), 16.0);
    p.set_pen(&QPen::new(QColor::from_hex("#F8FAFC").unwrap()));
    p.draw_text(20.0, 40.0, "hello");
});
```

- 只有 `QWidget::new()` 返回的 RqWidget 支持 `on_paint`；QLabel/QPushButton 等有它们自己的 paintEvent。
- `draw_text` 用的是 **pen**，不是 brush；画文字前要 set_pen。
- 每帧开始的 painter 状态由 Qt 提供；用 `save()` / `restore()` 保护状态。

## QPainter 已有 API

`set_antialiasing`、`save`、`restore`、`set_pen(&QPen)`、`set_brush(&QBrush)`、`set_no_pen`、`set_no_brush`、`draw_line`、`draw_rect`、`draw_rounded_rect`、`draw_ellipse`、`draw_text`、`draw_text_center`、`draw_image(path, rect)`、`set_opacity`。
`QColor` 有 `from_hex`、`rgb`、`rgba`、`argb`、`from_argb`、`to_hex`。

参考 Qt 官方：[QPainter](https://doc.qt.io/qt-6/qpainter.html)、[QPainterPath](https://doc.qt.io/qt-6/qpainterpath.html)、[QPen](https://doc.qt.io/qt-6/qpen.html)、[QBrush](https://doc.qt.io/qt-6/qbrush.html)。

## 事件

```rust
w.on_mouse_move(|e: MouseEvent| { println!("{} {}", e.x, e.y); });
w.on_mouse_press(|e| { ... });
w.on_wheel(|e: WheelEvent| { ... });
w.on_key_press(|e: KeyEvent| { ... });
w.on_resize(|e: ResizeEvent| { ... });
w.set_mouse_tracking(true);
```

事件：on_mouse_press / on_mouse_release / on_mouse_move / on_double_click、on_wheel、on_key_press / on_key_release、on_focus_in / on_focus_out、on_resize、on_enter / on_leave。
`MouseEvent { x, y, button, buttons, modifiers }`、`WheelEvent { x, y, delta, modifiers }`、`KeyEvent { key, text, modifiers, auto_repeat }`、`ResizeEvent { width, height }`。

## 属性动画

```rust
let mut anim = QPropertyAnimation::new(&child, "geometry");
anim.set_duration(900).set_easing(Easing::InOutCubic);
anim.set_start_geometry(&QRect::new(24, 110, 120, 90));
anim.set_end_geometry(&QRect::new(416, 110, 120, 90));
anim.on_finished(|| println!("done"));
anim.start();
```

支持 `geometry` 和 double 属性（如 `windowOpacity`）；`set_duration` 会经过全局 `Animation::set_speed`。Easing：Linear / InQuad / OutQuad / InOutQuad / InCubic / OutCubic / InOutCubic。

示例：`examples/p2_paint.rs`、`examples/p2_anim.rs`。

## P2-3：路径 / 渐变 / 焦点 / 透明度

- QPainterPath：move_to / line_to / quad_to / cubic_to / close_subpath / add_rect / add_rounded_rect / add_ellipse；QPainter::draw_path / fill_path
- QLinearGradient：new(x1,y1,x2,y2) + set_color_at(pos, color)；QPainter::set_brush_gradient(&grad)
- FocusPolicy：set_focus_policy(FocusPolicy::StrongFocus)、set_focus()、has_focus()；on_focus_in / on_focus_out 后自动 update
- QWidget::set_opacity_effect(0.4) / clear_opacity_effect()

## P2-4：图片对象

- QImage::from_file(path) → Option<QImage>；QImage::new(w,h).fill(color)；width/height/is_null；scaled(w,h,smooth)；save(path)
- QPixmap::from_file / from_image(&QImage)；scaled/save/width/height
- QIcon::from_file(path) → is_null()；QWidget::set_window_icon_obj(&icon)
- QPainter::draw_qimage(&QImage, rect) / draw_pixmap(&QPixmap, rect)
- 例：examples/p2_image.rs

## P2-5：拖放文本

- 目标控件：set_accept_drops(true)，注册 on_drag_enter / on_drag_move / on_drop 回调；收到 DropEvent { x, y, text }
- 源控件：在 on_mouse_move 里调 start_drag_text(&str) → QDrag + QMimeData + exec(Qt::CopyAction)；返回值是 Qt::DropAction
- 事件 filter 会在拖入/拖动/放下时自动 acceptProposedAction 并消费事件
- 例：examples/p2_dnd.rs

> 性能：`draw_image(path, rect)` 每次调用都会从磁盘重新加载图片；动画或频繁重绘请提前用 `QImage::from_file` / `QPixmap::from_file` 加载一次，然后反复调用 `draw_qimage` / `draw_pixmap`。
