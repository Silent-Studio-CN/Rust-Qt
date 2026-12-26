#![cfg_attr(windows, windows_subsystem = "windows")]

use rust_qt::*;
use std::cell::Cell;
use std::rc::Rc;

fn main() {
    QApplication::init();
    QApplication::set_application_name("Rust-Qt Frameless Demo");

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt · Frameless");
    win.resize(560, 360);
    win.set_window_flag(WINDOW_FLAG_FRAMELESS, true);
    win.set_translucent_background(true);
    win.set_mouse_tracking(true);
    win.set_focus_policy(FocusPolicy::StrongFocus);

    let cw = Rc::new(Cell::new(560i32));
    let ch = Rc::new(Cell::new(360i32));
    let w1 = Rc::clone(&cw);
    let h1 = Rc::clone(&ch);
    win.on_resize(move |e| { w1.set(e.width); h1.set(e.height); });

    let close_hover = Rc::new(Cell::new(false));
    let chv = Rc::clone(&close_hover);
    let cw2 = Rc::clone(&cw);
    win.on_mouse_move(move |e| {
        chv.set(e.x > (cw2.get() - 52) as f64 && e.y < 52.0);
    });

    let addr = &win as *const QWidget as usize;
    let cw3 = Rc::clone(&cw);
    let ch3 = Rc::clone(&ch);
    win.on_mouse_press(move |e| {
        let wref: &QWidget = unsafe { &*(addr as *const QWidget) };
        let ww = cw3.get() as f64;
        let hh = ch3.get() as f64;
        if e.x > ww - 52.0 && e.y < 52.0 {
            QApplication::quit();
        } else if e.x > ww - 22.0 && e.y > hh - 22.0 {
            let ok = wref.start_system_resize(EDGE_RIGHT | EDGE_BOTTOM);
            println!("start_system_resize -> {ok}");
        } else if e.y < 70.0 {
            let ok = wref.start_system_move();
            println!("start_system_move -> {ok}");
        }
    });

    let cw4 = Rc::clone(&cw);
    let ch4 = Rc::clone(&ch);
    let chv2 = Rc::clone(&close_hover);
    win.on_paint(move |p| {
        let w = cw4.get();
        let h = ch4.get();
        p.set_antialiasing(true);

        p.set_pen(&QPen::new(QColor::from_hex("#CBD5E1").unwrap()).width(1.0));
        p.set_brush(&QBrush::solid(QColor::from_hex("#F3F6FA").unwrap()));
        p.draw_rounded_rect(&QRect::new(0, 0, w, h), 18.0);

        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#FFFFFF").unwrap()));
        p.draw_rounded_rect(&QRect::new(1, 1, w - 2, 66), 17.0);

        p.set_pen(&QPen::new(QColor::from_hex("#1B1B1B").unwrap()).width(1.0));
        p.draw_text(22.0, 32.0, "Rust-Qt · 无边框窗口");
        p.set_pen(&QPen::new(QColor::from_hex("#68707C").unwrap()));
        p.draw_text(22.0, 52.0, "按住标题栏拖动 · 拖右下角缩放 · 点右上角 × 关闭");

        let rx = w - 56;
        if chv2.get() {
            p.set_brush(&QBrush::solid(QColor::from_hex("#FDE7E7").unwrap()));
            p.draw_rounded_rect(&QRect::new(rx, 12, 40, 40), 8.0);
        }
        p.set_pen(&QPen::new(QColor::from_hex("#1B1B1B").unwrap()).width(1.6));
        p.draw_text_center(&QRect::new(rx, 12, 40, 40), "×");

        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#F2F6FA").unwrap()));
        p.draw_rounded_rect(&QRect::new(22, 86, w - 44, 120), 10.0);
        p.set_pen(&QPen::new(QColor::from_hex("#0067C0").unwrap()));
        p.draw_text(38.0, 116.0, "FramelessWindowHint + WA_TranslucentBackground");
        p.set_pen(&QPen::new(QColor::from_hex("#4E5660").unwrap()));
        p.draw_text(38.0, 144.0, "标题栏：QWindow::startSystemMove()");
        p.draw_text(38.0, 168.0, "右下角：QWindow::startSystemResize(Right | Bottom)");

        p.set_pen(&QPen::new(QColor::from_hex("#94A3B8").unwrap()));
        p.draw_text(22.0, h as f64 - 20.0, "↘ 这里拖可以缩放窗口");
    });

    win.show();
    QApplication::exec();
}
