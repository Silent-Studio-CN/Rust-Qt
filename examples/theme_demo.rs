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
    QApplication::set_application_name("Rust-Qt Theme Demo");
    QApplication::set_style("Fusion");

    let asset_dir = find_asset_dir();
    let css = include_str!("../community/fluent/theme.qss").replace("__ASSET_DIR__", &asset_dir);
    QApplication::set_style_sheet(&css);

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt · Theme Demo");
    win.resize(1100, 760);
    win.set_object_name("Root");

    let root = QVBoxLayout::new();
    root.set_margins(18, 16, 18, 16);
    root.set_spacing(10);

    let mut title = QLabel::new("Rust-Qt · Theme Demo");
    title.set_object_name("PageTitle");
    root.add_widget(&title);
    let mut sub = QLabel::new("同一个 theme.qss · 圆角 / 阴影 / :pressed 下压 —— 不依赖 Win11 DWM");
    sub.set_object_name("Subtle");
    root.add_widget(&sub);

    let mut card = QFrame::new();
    card.set_object_name("Card");
    let cl = QVBoxLayout::new();
    cl.set_margins(14, 12, 14, 12);
    cl.set_spacing(8);
    let mut ct = QLabel::new("Card / QFrame#Card · border-radius: 8px");
    ct.set_object_name("CardTitle");
    cl.add_widget(&ct);

    let row = QHBoxLayout::new();
    row.set_spacing(8);
    let mut orange = QPushButton::new("▶ 开始分析");
    orange.set_object_name("OrangeButton");
    let log = Rc::new(RefCell::new(QPlainTextEdit::new()));
    log.borrow_mut().set_object_name("LogView");
    log.borrow_mut().set_read_only(true);
    log.borrow_mut().set_plain_text("Ready.\n");
    let log2 = Rc::clone(&log);
    orange.on_clicked(move || {
        log2.borrow_mut().append_plain_text("clicked!  OrangeButton · :pressed 下压\n");
    });
    row.add_widget(&orange);

    let mut gray = QPushButton::new("清空日志");
    gray.set_object_name("GrayButton");
    let log3 = Rc::clone(&log);
    gray.on_clicked(move || { log3.borrow_mut().set_plain_text(""); });
    row.add_widget(&gray);

    let mut plain = QPushButton::new("普通按钮");
    plain.on_clicked(|| println!("plain button clicked"));
    row.add_widget(&plain);
    row.add_stretch();
    cl.add_layout(&row);

    let mut edit = QLineEdit::new();
    edit.set_placeholder_text("输入 Server 响应头字符串 — on_text_edited slot");
    edit.on_text_edited(|t| println!("text edited: {t}"));
    cl.add_widget(&edit);

    let mut check = QCheckBox::new("允许执行诊断");
    check.set_checked(true);
    check.on_toggled(|b| println!("toggled: {b}"));
    cl.add_widget(&check);

    let mut speed_check = QCheckBox::new("全局动画 2×");
    speed_check.on_toggled(|on| Animation::set_speed(if on { 2.0 } else { 1.0 }));
    cl.add_widget(&speed_check);

    let row2 = QHBoxLayout::new();
    row2.set_spacing(8);
    let mut combo = QComboBox::new();
    combo.add_item("HTTP").add_item("HTTPS").add_item("TCP");
    combo.on_current_index_changed(|i| println!("combo index: {i}"));
    row2.add_widget(&combo);
    let mut anim_combo = QComboBox::new();
    for i in 1..=8 { anim_combo.add_item(&format!("向下延伸动画 {i}")); }
    anim_combo.set_popup_max_visible_items(5);
    anim_combo.set_popup_animation(PopupAnimation::SlideDown);
    anim_combo.set_popup_close_animation(PopupAnimation::SlideDown);
    row2.add_widget(&anim_combo);
    let mut spin = QSpinBox::new(1, 600, 12);
    spin.on_value_changed(|v| println!("spin value: {v}"));
    row2.add_widget(&spin);
    row2.add_stretch();
    cl.add_layout(&row2);

    cl.add_widget(&log.borrow());
    card.set_layout(&cl);
    root.add_widget(&card);

    win.set_layout(&root);
    win.show();
    if let Ok(ms) = std::env::var("RUST_QT_DEMO_MS") {
        if let Ok(ms) = ms.parse::<i32>() { QTimer::single_shot(ms, QApplication::quit); }
    }
    QApplication::exec();
}