#![cfg_attr(windows, windows_subsystem = "windows")]

use rust_qt::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn main() {
    QApplication::init();
    QApplication::set_application_name("Rust-Qt P2 Drag & Drop Demo");

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt · P2 Drag & Drop");
    win.set_fixed_size(QSize::new(640, 360));
    win.on_paint(|p| {
        p.set_antialiasing(true);
        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#0F172A").unwrap()));
        p.draw_rect(&QRect::new(0, 0, 640, 360));
        p.set_pen(&QPen::new(QColor::from_hex("#F8FAFC").unwrap()));
        p.draw_text(24.0, 38.0, "QDrag + QMimeData → on_drag_enter / on_drag_move / on_drop");
    });

    let mut src = QWidget::new();
    src.set_parent(&win);
    src.set_geometry(QRect::new(30, 80, 250, 230));
    src.set_mouse_tracking(true);

    let pressed = Rc::new(Cell::new(false));
    let p1 = Rc::clone(&pressed);
    src.on_mouse_press(move |_| p1.set(true));
    let p2 = Rc::clone(&pressed);
    src.on_mouse_release(move |_| p2.set(false));

    // raw pointer to the source QWidget: on_mouse_move closure needs to call start_drag_text
    let src_addr = &src as *const QWidget as usize;
    let p3 = Rc::clone(&pressed);
    src.on_mouse_move(move |e| {
        if p3.get() {
            p3.set(false);
            let src_ref: &QWidget = unsafe { &*(src_addr as *const QWidget) };
            let action = src_ref.start_drag_text("hello from Rust-Qt");
            println!("drag returned {} from ({:.0},{:.0})", action, e.x, e.y);
        }
    });

    src.on_paint(move |p| {
        p.set_antialiasing(true);
        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#1E293B").unwrap()));
        p.draw_rounded_rect(&QRect::new(0, 0, 250, 230), 16.0);
        p.set_pen(&QPen::new(QColor::from_hex("#60A5FA").unwrap()).width(2.0));
        p.draw_rounded_rect(&QRect::new(0, 0, 250, 230), 16.0);
        p.set_pen(&QPen::new(QColor::from_hex("#F8FAFC").unwrap()));
        p.draw_text_center(&QRect::new(0, 60, 250, 40), "DRAG ME");
        p.set_pen(&QPen::new(QColor::from_hex("#94A3B8").unwrap()));
        p.draw_text_center(&QRect::new(0, 100, 250, 40), "press & drag → right box");
        let st = if pressed.get() { "pressed" } else { "ready" };
        p.draw_text_center(&QRect::new(0, 170, 250, 30), st);
    });

    let mut tgt = QWidget::new();
    tgt.set_parent(&win);
    tgt.set_geometry(QRect::new(360, 80, 250, 230));
    tgt.set_accept_drops(true);
    let count = Rc::new(Cell::new(0u32));
    let last = Rc::new(RefCell::new(String::from("(nothing dropped yet)")));

    let c1 = Rc::clone(&count);
    let l1 = Rc::clone(&last);
    tgt.on_drop(move |e| {
        println!("drop text={:?} at {:.0},{:.0}", e.text, e.x, e.y);
        c1.set(c1.get() + 1);
        *l1.borrow_mut() = e.text;
    });
    tgt.on_drag_enter(|e| println!("drag enter: {:?}", e.text));
    tgt.on_drag_move(|_| println!("drag move"));

    tgt.on_paint(move |p| {
        p.set_antialiasing(true);
        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#312E81").unwrap()));
        p.draw_rounded_rect(&QRect::new(0, 0, 250, 230), 16.0);
        p.set_pen(&QPen::new(QColor::from_hex("#A5B4FC").unwrap()).width(2.0));
        p.draw_rounded_rect(&QRect::new(0, 0, 250, 230), 16.0);
        p.set_pen(&QPen::new(QColor::from_hex("#F8FAFC").unwrap()));
        p.draw_text_center(&QRect::new(0, 50, 250, 40), "DROP HERE");
        p.draw_text_center(&QRect::new(0, 110, 250, 30), &format!("drops = {}", count.get()));
        p.set_pen(&QPen::new(QColor::from_hex("#E0E7FF").unwrap()));
        p.draw_text_center(&QRect::new(10, 150, 230, 60), &last.borrow());
    });

    win.show();
    QApplication::exec();
}
