#![cfg_attr(windows, windows_subsystem = "windows")]

use rust_qt::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Clone, Copy)]
struct Gesture {
    mode: i32, // 0 = none, 1 = move, 2 = resize (bottom-right)
    start_gx: f64,
    start_gy: f64,
    win_x: i32,
    win_y: i32,
    start_w: i32,
    start_h: i32,
}

fn main() {
    QApplication::init();
    QApplication::set_application_name("Rust-Qt Frameless Demo");

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt · Frameless");
    win.resize(560, 360);
    #[cfg(target_os = "macos")]
    {
        // Keep the native titled NSWindow (system rounded corners, shadow, native resize edges)
        // and let our content extend into the titlebar area.
        win.set_window_flag(WINDOW_FLAG_EXPANDED_CLIENT_AREA, true);
        win.set_window_flag(WINDOW_FLAG_NO_TITLEBAR_BACKGROUND, true);
    }
    #[cfg(not(target_os = "macos"))]
    {
        win.set_window_flag(WINDOW_FLAG_FRAMELESS, true);
    }
    win.set_mouse_tracking(true);
    win.set_focus_policy(FocusPolicy::StrongFocus);

    let cw = Rc::new(Cell::new(560i32));
    let ch = Rc::new(Cell::new(360i32));
    let w1 = Rc::clone(&cw);
    let h1 = Rc::clone(&ch);
    win.on_resize(move |e| { w1.set(e.width); h1.set(e.height); });

    let gesture = Rc::new(RefCell::new(Gesture { mode: 0, start_gx: 0.0, start_gy: 0.0, win_x: 0, win_y: 0, start_w: 0, start_h: 0 }));
    let close_hover = Rc::new(Cell::new(false));
    let win_ptr = &mut win as *mut QWidget as usize;

    let g2 = Rc::clone(&gesture);
    let chv = Rc::clone(&close_hover);
    let cw2 = Rc::clone(&cw);
    let ch2 = Rc::clone(&ch);
    win.on_mouse_move(move |e| {
        let g = g2.borrow_mut();
        if g.mode == 1 {
            let nx = g.win_x + (e.global_x - g.start_gx).round() as i32;
            let ny = g.win_y + (e.global_y - g.start_gy).round() as i32;
            let wref: &mut QWidget = unsafe { &mut *(win_ptr as *mut QWidget) };
            wref.move_to(nx, ny);
        } else if g.mode == 2 {
            let nw = (g.start_w as f64 + (e.global_x - g.start_gx)).round().max(380.0) as i32;
            let nh = (g.start_h as f64 + (e.global_y - g.start_gy)).round().max(260.0) as i32;
            let wref: &mut QWidget = unsafe { &mut *(win_ptr as *mut QWidget) };
            wref.resize(nw, nh);
        } else {
            chv.set(e.x > (cw2.get() - 52) as f64 && e.y < 52.0);
            let _ = (ch2.get(), chv.get());
        }
    });

    let g3 = Rc::clone(&gesture);
    let cw3 = Rc::clone(&cw);
    let ch3 = Rc::clone(&ch);
    let chv3 = Rc::clone(&close_hover);
    win.on_mouse_press(move |e| {
        let ww = cw3.get() as f64;
        let hh = ch3.get() as f64;
        if e.x > ww - 52.0 && e.y < 52.0 {
            QApplication::quit();
            return;
        }
        let mut g = g3.borrow_mut();
        g.start_gx = e.global_x;
        g.start_gy = e.global_y;
        g.win_x = (e.global_x - e.x).round() as i32;
        g.win_y = (e.global_y - e.y).round() as i32;
        g.start_w = cw3.get();
        g.start_h = ch3.get();
        if e.x > ww - 22.0 && e.y > hh - 22.0 {
            g.mode = 2;
            chv3.set(false);
        } else if e.y < 70.0 {
            g.mode = 1;
            chv3.set(false);
        }
    });

    let g4 = Rc::clone(&gesture);
    win.on_mouse_release(move |_| { g4.borrow_mut().mode = 0; });

    let cw4 = Rc::clone(&cw);
    let ch4 = Rc::clone(&ch);
    let chv2 = Rc::clone(&close_hover);
    win.on_paint(move |p| {
        let w = cw4.get();
        let h = ch4.get();
        p.set_antialiasing(true);

        // Let the OS own the window shape: fill the whole widget rect.
        // The native window mask clips the corners; we do not draw our own rounded outline.
        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#F3F6FA").unwrap()));
        p.draw_rect(&QRect::new(0, 0, w, h));

        // header band, flush to the native top edge
        p.set_brush(&QBrush::solid(QColor::from_hex("#FFFFFF").unwrap()));
        p.draw_rect(&QRect::new(0, 0, w, 68));
        p.set_pen(&QPen::new(QColor::from_hex("#E2E6EC").unwrap()).width(1.0));
        p.draw_line(0.0, 68.0, w as f64, 68.0);

        p.set_pen(&QPen::new(QColor::from_hex("#1B1B1B").unwrap()).width(1.0));
        p.draw_text(22.0, 32.0, "Rust-Qt · 无边框窗口");
        p.set_pen(&QPen::new(QColor::from_hex("#68707C").unwrap()));
        p.draw_text(22.0, 52.0, "按住标题栏拖动 · 拖右下角缩放 · 点右上角 × 关闭");

        let rx = w - 56;
        if chv2.get() {
            p.set_no_pen();
            p.set_brush(&QBrush::solid(QColor::from_hex("#FDE7E7").unwrap()));
            p.draw_rounded_rect(&QRect::new(rx, 12, 40, 40), 8.0);
        }
        p.set_pen(&QPen::new(QColor::from_hex("#1B1B1B").unwrap()).width(1.6));
        p.draw_text_center(&QRect::new(rx, 12, 40, 40), "×");

        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#F2F6FA").unwrap()));
        p.draw_rounded_rect(&QRect::new(22, 86, w - 44, 120), 10.0);
        p.set_pen(&QPen::new(QColor::from_hex("#0067C0").unwrap()));
        p.draw_text(38.0, 116.0, if cfg!(target_os = "macos") { "原生标题栏区域 + 系统圆角（ExpandedClientAreaHint）" } else { "FramelessWindowHint（Windows 直角边框）" });
        p.set_pen(&QPen::new(QColor::from_hex("#4E5660").unwrap()));
        p.draw_text(38.0, 144.0, "标题栏：on_mouse_move → move_to()（手动拖）");
        p.draw_text(38.0, 168.0, "右下角：on_mouse_move → resize()（手动缩）");

        p.set_pen(&QPen::new(QColor::from_hex("#94A3B8").unwrap()));
        p.draw_text(22.0, h as f64 - 20.0, "↘ 拖这里可以缩放窗口");
    });

    win.show();
    #[cfg(target_os = "macos")]
    win.hide_macos_titlebar_chrome();
    QApplication::exec();
}
