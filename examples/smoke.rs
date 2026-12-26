use rust_qt::*;

fn main() {
    QApplication::init();
    QApplication::set_application_name("Rust-Qt smoke");
    QApplication::set_style_sheet(r#"
        QWidget { background: #F3F6FA; font-size: 12px; }
        QLineEdit { background: #fff; border: 1px solid #D7DCE3; border-radius: 4px; padding: 5px 8px; }
        QPushButton { background: #fff; border: 1px solid #D7DCE3; border-bottom: 2px solid #C3CBD6; border-radius: 4px; padding: 5px 11px; }
        QPushButton:pressed { padding-top: 6px; padding-bottom: 4px; }
        QPushButton#accent { background: #0067C0; color: white; }
    "#);

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt smoke");
    win.resize(420, 220);
    win.set_object_name("Root");
    let root = QVBoxLayout::new();
    root.set_margins(20, 20, 20, 20);
    root.set_spacing(10);

    root.add_widget(&QLabel::new("Rust-Qt — Qt 6 Widgets binding for Rust"));
    let mut edit = QLineEdit::new();
    edit.set_placeholder_text("type something...");
    edit.on_text_edited(|t| println!("text edited: {t}"));
    root.add_widget(&edit);
    let mut btn = QPushButton::new("Click me");
    btn.on_clicked(|| println!("clicked!"));
    root.add_widget(&btn);
    root.add_widget(&QLabel::new("ready"));
    win.set_layout(&root);
    win.show();

    let duration = std::env::var("RUST_QT_SMOKE_MS")
        .ok().and_then(|v| v.parse::<i32>().ok()).unwrap_or(1500);
    QTimer::single_shot(duration, QApplication::quit);
    QApplication::exec();
}
