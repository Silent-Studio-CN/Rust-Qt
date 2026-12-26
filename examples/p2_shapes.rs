#![cfg_attr(windows, windows_subsystem = "windows")]

use rust_qt::*;
use std::cell::Cell;
use std::rc::Rc;

fn main() {
    QApplication::init();
    QApplication::set_application_name("Rust-Qt P2 Shapes Demo");

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt · P2 Path & Gradient");
    win.set_fixed_size(QSize::new(520, 300));
    win.set_focus_policy(FocusPolicy::StrongFocus);

    let focused = Rc::new(Cell::new(false));
    let f = Rc::clone(&focused);
    win.on_focus_in(move || f.set(true));
    let f = Rc::clone(&focused);
    win.on_focus_out(move || f.set(false));

    win.on_paint(move |p| {
        p.set_antialiasing(true);

        let mut bg = QLinearGradient::new(0.0, 0.0, 520.0, 300.0);
        bg.set_color_at(0.0, QColor::from_hex("#0F172A").unwrap());
        bg.set_color_at(1.0, QColor::from_hex("#312E81").unwrap());
        p.set_no_pen();
        p.set_brush_gradient(&bg);
        p.draw_rect(&QRect::new(0, 0, 520, 300));

        let mut path = QPainterPath::new();
        path.move_to(80.0, 190.0);
        path.cubic_to(80.0, 90.0, 190.0, 70.0, 260.0, 150.0);
        path.cubic_to(330.0, 70.0, 440.0, 90.0, 440.0, 190.0);
        path.cubic_to(440.0, 235.0, 260.0, 280.0, 260.0, 280.0);
        path.cubic_to(260.0, 280.0, 80.0, 235.0, 80.0, 190.0);
        path.close_subpath();

        let mut g = QLinearGradient::new(80.0, 80.0, 440.0, 280.0);
        g.set_color_at(0.0, QColor::from_hex("#F472B6").unwrap());
        g.set_color_at(1.0, QColor::from_hex("#38BDF8").unwrap());
        p.set_brush_gradient(&g);
        p.set_pen(&QPen::new(QColor::from_hex("#E0E7FF").unwrap()).width(3.0));
        p.draw_path(&path);

        p.set_no_brush();
        p.set_pen(&QPen::new(QColor::from_hex("#F8FAFC").unwrap()));
        p.draw_text_center(&QRect::new(140, 120, 240, 60), "QPainterPath + Gradient");
        p.draw_text_center(&QRect::new(140, 160, 240, 30), &format!("focused = {}", focused.get()));
    });

    let mut ghost = QWidget::new();
    ghost.set_parent(&win);
    ghost.set_geometry(QRect::new(440, 250, 50, 30));
    ghost.set_opacity_effect(0.4);
    ghost.on_paint(|p| {
        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#FBBF24").unwrap()));
        p.draw_rounded_rect(&QRect::new(0, 0, 50, 30), 8.0);
    });

    win.show();
    win.set_focus();
    QApplication::exec();
}
