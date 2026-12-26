#![cfg_attr(windows, windows_subsystem = "windows")]

use rust_qt::*;
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    QApplication::init();
    QApplication::set_application_name("Rust-Qt P2 Animation Demo");

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt · P2 Animation");
    win.set_fixed_size(QSize::new(560, 280));
    win.on_paint(|p| {
        p.set_antialiasing(true);
        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#0F172A").unwrap()));
        p.draw_rect(&QRect::new(0, 0, 560, 280));
        p.set_pen(&QPen::new(QColor::from_hex("#94A3B8").unwrap()));
        p.draw_text(24.0, 42.0, "QPropertyAnimation · geometry · InOutCubic");
        p.draw_text(24.0, 250.0, "0.9s round trip, restarted from on_finished");
    });

    let mut square = QWidget::new();
    square.set_parent(&win);
    square.set_geometry(QRect::new(24, 110, 120, 90));
    square.on_paint(|p| {
        p.set_antialiasing(true);
        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#38BDF8").unwrap()));
        p.draw_rounded_rect(&QRect::new(0, 0, 120, 90), 16.0);
        p.set_pen(&QPen::new(QColor::from_hex("#0B1220").unwrap()).width(2.0));
        p.draw_text_center(&QRect::new(0, 0, 120, 90), "moving");
    });

    let mut anim = QPropertyAnimation::new(&square, "geometry");
    anim.set_duration(900).set_easing(Easing::InOutCubic);
    anim.set_start_geometry(&QRect::new(24, 110, 120, 90));
    anim.set_end_geometry(&QRect::new(416, 110, 120, 90));

    let anim = Rc::new(RefCell::new(anim));
    let a2 = Rc::clone(&anim);
    let t0 = std::time::Instant::now();
    anim.borrow().on_finished(move || {
        println!("anim finished at {}ms", t0.elapsed().as_millis());
        a2.borrow_mut().start();
    });
    anim.borrow_mut().start();

    win.show();
    QApplication::exec();
}
