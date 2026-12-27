# Custom painting, events and animation

> [简体中文](/Rust-Qt/custom-paint/) · [Back to index](index.md)

Since 0.0.2, Rust-Qt exposes Qt's standard paintEvent / QPainter extension point.

## on_paint

```rust
let mut w = QWidget::new();   // actually RqWidget (a QWidget subclass)
w.on_paint(|p| {
    p.set_antialiasing(true);
    p.set_brush(&QBrush::solid(QColor::from_hex("#2563EB").unwrap()));
    p.set_pen(&QPen::new(QColor::from_hex("#60A5FA").unwrap()).width(2.0));
    p.draw_rounded_rect(&QRect::new(0, 0, 300, 120), 16.0);
    p.set_pen(&QPen::new(QColor::from_hex("#F8FAFC").unwrap()));
    p.draw_text(20.0, 40.0, "hello");
});
```

- Only the RqWidget returned by `QWidget::new()` supports `on_paint`; QLabel/QPushButton etc. have their own paintEvent.
- `draw_text` uses the **pen**, not the brush; set a pen before drawing text.
- Use `save()` / `restore()` to protect painter state.

## QPainter API

`set_antialiasing`, `save`, `restore`, `set_pen(&QPen)`, `set_brush(&QBrush)`, `set_no_pen`, `set_no_brush`, `draw_line`, `draw_rect`, `draw_rounded_rect`, `draw_ellipse`, `draw_text`, `draw_text_center`, `draw_image(path, rect)`, `set_opacity`.
`QColor` has `from_hex`, `rgb`, `rgba`, `argb`, `from_argb`, `to_hex`.

Qt reference: [QPainter](https://doc.qt.io/qt-6/qpainter.html), [QPainterPath](https://doc.qt.io/qt-6/qpainterpath.html), [QPen](https://doc.qt.io/qt-6/qpen.html), [QBrush](https://doc.qt.io/qt-6/qbrush.html).

## Events

```rust
w.on_mouse_move(|e: MouseEvent| { println!("{} {}", e.x, e.y); });
w.on_mouse_press(|e| { ... });
w.on_wheel(|e: WheelEvent| { ... });
w.on_key_press(|e: KeyEvent| { ... });
w.on_resize(|e: ResizeEvent| { ... });
w.set_mouse_tracking(true);
```

Events: on_mouse_press / on_mouse_release / on_mouse_move / on_double_click, on_wheel, on_key_press / on_key_release, on_focus_in / on_focus_out, on_resize, on_enter / on_leave.
`MouseEvent { x, y, button, buttons, modifiers }`, `WheelEvent { x, y, delta, modifiers }`, `KeyEvent { key, text, modifiers, auto_repeat }`, `ResizeEvent { width, height }`.

## QPropertyAnimation

```rust
let mut anim = QPropertyAnimation::new(&child, "geometry");
anim.set_duration(900).set_easing(Easing::InOutCubic);
anim.set_start_geometry(&QRect::new(24, 110, 120, 90));
anim.set_end_geometry(&QRect::new(416, 110, 120, 90));
anim.on_finished(|| println!("done"));
anim.start();
```

Supports `geometry` and double properties (e.g. `windowOpacity`); `set_duration` goes through the global `Animation::set_speed`. Easing: Linear / InQuad / OutQuad / InOutQuad / InCubic / OutCubic / InOutCubic.

Examples: `examples/p2_paint.rs`, `examples/p2_anim.rs`.

## P2-3: paths / gradients / focus / opacity

- QPainterPath: move_to / line_to / quad_to / cubic_to / close_subpath / add_rect / add_rounded_rect / add_ellipse; QPainter::draw_path / fill_path
- QLinearGradient: new(x1,y1,x2,y2) + set_color_at(pos, color); QPainter::set_brush_gradient(&grad)
- FocusPolicy: set_focus_policy(FocusPolicy::StrongFocus), set_focus(), has_focus(); focus events trigger update automatically
- QWidget::set_opacity_effect(0.4) / clear_opacity_effect()

## P2-4: image objects

- QImage::from_file(path) → Option<QImage>; QImage::new(w,h).fill(color); width/height/is_null; scaled(w,h,smooth); save(path)
- QPixmap::from_file / from_image(&QImage); scaled/save/width/height
- QIcon::from_file(path) → is_null(); QWidget::set_window_icon_obj(&icon)
- QPainter::draw_qimage(&QImage, rect) / draw_pixmap(&QPixmap, rect)
- Example: examples/p2_image.rs

## P2-5: text drag and drop

- Drop target: set_accept_drops(true), register on_drag_enter / on_drag_move / on_drop; the callback gets DropEvent { x, y, text }
- Source: in on_mouse_move call start_drag_text(&str) → QDrag + QMimeData + exec(Qt::CopyAction); returns the Qt::DropAction
- The event filter accepts the proposed action and consumes drag enter/move/drop
- Example: examples/p2_dnd.rs

> Performance: `draw_image(path, rect)` reloads the image from disk on every call. For animations or frequent repaints load once with `QImage::from_file` / `QPixmap::from_file` and call `draw_qimage` / `draw_pixmap`.
