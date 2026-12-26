#![cfg_attr(windows, windows_subsystem = "windows")]

use rust_qt::*;
use std::cell::RefCell;
use std::rc::Rc;

fn find_asset_dir() -> String {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("community/fluent/assets"));
            candidates.push(dir.join("../Resources/community/fluent/assets"));
            candidates.push(dir.join("../community/fluent/assets"));
        }
    }
    candidates.push(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("community/fluent/assets"));
    for c in candidates {
        if c.exists() { return c.canonicalize().unwrap_or(c).to_string_lossy().replace('\\', "/"); }
    }
    panic!("community/fluent/assets not found");
}


fn main() {
    QApplication::init();
    QApplication::set_application_name("Rust-Qt P1-4 Extras");

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt · P1-4 Extras");
    win.set_geometry(QRect::new(420, 220, 700, 500));

    let root = QVBoxLayout::new();
    root.set_margins(16, 14, 16, 14);
    root.set_spacing(8);

    let form = QFormLayout::new();

    let mut scroll = QScrollBar::new(true);
    scroll.set_range(0, 100);
    scroll.set_value(20);
    let value_label = Rc::new(RefCell::new(QLabel::new("QScrollBar 20")));
    let value_label_c = Rc::clone(&value_label);
    scroll.on_value_changed(move |v| { value_label_c.borrow_mut().set_text(&format!("QScrollBar {}", v)); });
    form.add_row("QScrollBar", &scroll);

    let mut dt = QDateTimeEdit::new();
    dt.set_display_format("yyyy-MM-dd HH:mm:ss");
    dt.set_datetime_iso("2026-12-26T19:36:57");
    dt.set_calendar_popup(true);
    dt.on_date_time_changed(|| println!("datetime changed"));
    form.add_row("QDateTimeEdit", &dt);

    root.add_layout(&form);
    root.add_widget(&*value_label.borrow());

    let mut buttons = QDialogButtonBox::new();
    let _ = buttons.add_button("确定", DialogButtonRole::AcceptRole);
    let _ = buttons.add_button("取消", DialogButtonRole::RejectRole);
    let _ = buttons.add_button("帮助", DialogButtonRole::HelpRole);
    buttons.on_accepted(|| println!("buttonbox accepted"));
    buttons.on_rejected(|| println!("buttonbox rejected"));
    root.add_widget(&buttons);

    let mut settings = QSettings::new("SilentStudio", "RustQtP14Demo");
    settings.set_string("p14/hello", "world");
    settings.set_int("p14/n", 42);
    settings.sync();
    let hello = settings.string("p14/hello").unwrap_or_default();
    let n = settings.int("p14/n", 0);
    let settings_label = QLabel::new(&format!("QSettings: hello={} n={}", hello, n));
    root.add_widget(&settings_label);

    let shortcut = QShortcut::new("Ctrl+1", &win);
    shortcut.on_activated(|| println!("shortcut activated"));
    println!("clipboard has_text={} text={}", QApplication::clipboard_has_text(), QApplication::clipboard_text());

    let asset_dir = find_asset_dir();
    let icon = format!("{}/app-icon.svg", asset_dir);
    let mut tray = QSystemTrayIcon::new(&icon);
    tray.set_tooltip("Rust-Qt · P1-4 Extras");
    let mut tray_menu = QMenu::new("");
    let quit = tray_menu.add_action("退出");
    quit.on_triggered(|| QApplication::quit());
    tray.set_context_menu(&tray_menu);
    tray.show();
    println!("tray available={} visible={}", QSystemTrayIcon::is_available(), tray.is_visible());

    let font_button = QPushButton::new("QFontDialog…");
    font_button.on_clicked(|| {
        if let Some(f) = QFontDialog::get_font(None, "选择字体", &QFont::new("Sans Serif", 12.0)) {
            println!("font chosen: {} {} bold={} italic={}", f.family, f.point_size, f.bold, f.italic);
        }
    });
    root.add_widget(&font_button);

    root.add_stretch();
    win.set_layout(&root);
    win.show();
    QApplication::exec();
}
