use rust_qt as qt;
use std::ffi::c_void;

extern "C" fn clicked(_w: *mut c_void) { println!("clicked!"); }
extern "C" fn quit_cb(_: *mut c_void) { qt::app_quit(); }

fn main() {
    qt::app_init();
    qt::app_set_name("Rust-Qt smoke");
    qt::app_set_style_sheet(r#"
        QWidget { background: #F3F6FA; font-size: 12px; }
        QLineEdit { background: #fff; border: 1px solid #D7DCE3; border-radius: 4px; padding: 5px 8px; }
        QPushButton { background: #fff; border: 1px solid #D7DCE3; border-radius: 4px; padding: 5px 11px; }
        QPushButton#accent { background: #0067C0; color: white; }
    "#);

    let win = qt::widget_new();
    qt::widget_set_window_title(win, "Rust-Qt smoke");
    qt::widget_resize(win, 420, 220);
    qt::widget_set_object_name(win, "Root");
    let root = qt::vbox_new();
    qt::layout_set_margins(root, 20, 20, 20, 20);
    qt::layout_set_spacing(root, 10);

    qt::layout_add_widget(root, qt::label_new("Rust-Qt — Qt 6 Widgets binding for Rust"));
    let edit = qt::lineedit_new();
    qt::lineedit_set_placeholder(edit, "type something...");
    qt::layout_add_widget(root, edit);
    let btn = qt::button_new("Click me");
    qt::connect_clicked(btn, Some(clicked));
    qt::layout_add_widget(root, btn);
    qt::layout_add_widget(root, qt::label_new("ready"));
    qt::widget_set_layout(win, root);
    qt::widget_show(win);
    let duration = std::env::var("RUST_QT_SMOKE_MS")
        .ok().and_then(|v| v.parse::<i32>().ok()).unwrap_or(1500);
    qt::timer_single_shot(duration, Some(quit_cb), std::ptr::null_mut());
    qt::app_exec();
}
