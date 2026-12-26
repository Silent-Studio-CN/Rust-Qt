#![cfg_attr(windows, windows_subsystem = "windows")]

use rust_qt::*;
use std::cell::Cell;
use std::rc::Rc;

fn main() {
    QApplication::init();
    QApplication::set_application_name("Rust-Qt P2 Paint Demo");

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt · P2 Paint");
    win.set_fixed_size(QSize::new(520, 300));
    win.set_mouse_tracking(true);

    let hover = Rc::new(Cell::new(false));
    let pointer_x = Rc::new(Cell::new(0.0f64));
    let clicks = Rc::new(Cell::new(0u32));

    let h = Rc::clone(&hover);
    let px = Rc::clone(&pointer_x);
    win.on_mouse_move(move |e| { h.set(true); px.set(e.x); });

    let h = Rc::clone(&hover);
    win.on_leave(move || h.set(false));

    let c = Rc::clone(&clicks);
    win.on_mouse_press(move |e| { c.set(c.get() + 1); println!("press at {} {} button {}", e.x, e.y, e.button); });

    let h = Rc::clone(&hover);
    let px = Rc::clone(&pointer_x);
    let c = Rc::clone(&clicks);
    win.on_paint(move |p| {
        let w = 520.0f64;
        let hh = 300.0f64;
        let hovered = h.get();

        p.set_antialiasing(true);
        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#0F172A").unwrap()));
        p.draw_rect(&QRect::new(0, 0, 520, 300));

        let card = QRect::new(24, 24, 472, 252);
        let fill = if hovered { QColor::from_hex("#2563EB").unwrap() } else { QColor::from_hex("#1E293B").unwrap() };
        let border = QColor::from_hex("#60A5FA").unwrap();
        p.set_brush(&QBrush::solid(fill));
        p.set_pen(&QPen::new(border).width(2.0));
        p.draw_rounded_rect(&card, 18.0);

        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#94A3B8").unwrap()));
        p.draw_text(46.0, 68.0, "RUST-QT · P2 CUSTOM PAINT");

        p.set_brush(&QBrush::solid(QColor::from_hex("#F8FAFC").unwrap()));
        p.draw_text(46.0, 106.0, "Rust 写的 QWidget，QPainter 画的圆角卡片");

        let bar = QRect::new(46, 134, 428, 10);
        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#334155").unwrap()));
        p.draw_rounded_rect(&bar, 5.0);

        let frac = (pointer_x.get() / w).clamp(0.0, 1.0);
        let mut filled = bar;
        filled.width = ((bar.width as f64) * frac).round() as i32;
        p.set_brush(&QBrush::solid(QColor::from_hex("#60A5FA").unwrap()));
        if filled.width > 0 { p.draw_rounded_rect(&filled, 5.0); }

        p.set_brush(&QBrush::solid(QColor::from_hex("#F8FAFC").unwrap()));
        p.draw_text_center(&QRect::new(46, 160, 428, 40), &format!("hover = {}   clicks = {}", hovered, c.get()));
        p.draw_text_center(&QRect::new(46, 210, 428, 40), "鼠标移动看 hover 变色 / 进度条；点击计数");

        // pointer glyph
        let x = pointer_x.get().clamp(0.0, w);
        p.set_brush(&QBrush::solid(QColor::from_hex("#FBBF24").unwrap()));
        p.draw_ellipse(&QRect::new((x - 4.0) as i32, 284, 8, 8));
        let _ = hh;
    });

    win.show();
    QApplication::exec();
}
