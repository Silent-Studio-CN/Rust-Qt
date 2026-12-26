#![cfg_attr(windows, windows_subsystem = "windows")]

use rust_qt::*;
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    QApplication::init();
    QApplication::set_application_name("Rust-Qt P1-2 Widgets");

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt · P1-2 Widgets");
    win.set_geometry(QRect::new(380, 180, 760, 600));
    win.set_minimum_size(QSize::new(640, 480));

    let root = QVBoxLayout::new();
    root.set_margins(18, 16, 18, 16);
    root.set_spacing(10);

    let form = QFormLayout::new();
    let mut name = QLineEdit::new();
    name.set_placeholder_text("your widget name");
    form.add_row("名称", &name);
    let mut dspin = QDoubleSpinBox::new(0.0, 10.0, 2.5);
    dspin.set_decimals(2);
    dspin.on_value_changed(|v| println!("double spin: {v}"));
    form.add_row("精度阈值", &dspin);
    root.add_layout(&form);

    let mut group = QGroupBox::new("模式");
    let gl = QVBoxLayout::new();
    gl.set_margins(12, 12, 12, 12);
    let mut r1 = QRadioButton::new("快速");
    let r2 = QRadioButton::new("完整");
    r1.set_checked(true);
    r1.on_toggled(|on| println!("radio fast: {on}"));
    gl.add_widget(&r1);
    gl.add_widget(&r2);
    group.set_layout(&gl);
    root.add_widget(&group);

    let mut slider = QSlider::new();
    slider.set_range(0, 100);
    slider.set_value(30);
    root.add_widget(&slider);

    let progress = Rc::new(RefCell::new(QProgressBar::new()));
    progress.borrow_mut().set_range(0, 100);
    progress.borrow_mut().set_value(30);
    let p_for_slot = Rc::clone(&progress);
    slider.on_value_changed(move |v| { p_for_slot.borrow_mut().set_value(v); });
    root.add_widget(&*progress.borrow());

    let mut splitter = QSplitter::new();
    let mut left = QLabel::new("左：拖一下 QSplitter 的分隔条");
    left.set_alignment_center(true);
    let mut right = QLabel::new("右：QSplitter");
    right.set_alignment_center(true);
    splitter.add_widget(&left);
    splitter.add_widget(&right);
    splitter.set_sizes(&[260, 420]);
    root.add_widget(&splitter);

    // value-type helpers
    let accent = QColor::from_hex("#0067C0").unwrap();
    let mut footer = QLabel::new(&format!("QColor {} · QFont {} · QKeySequence {}", accent.to_hex(), QFont::new("Segoe UI", 14.0).point_size, QKeySequence::new("Ctrl+P").text));
    footer.set_style_sheet(&format!("color: {};", accent.to_hex()));
    footer.set_font(&QFont::new("Segoe UI", 12.0));
    root.add_widget(&footer);

    root.add_stretch();
    win.set_layout(&root);
    win.show();
    QApplication::exec();
}
