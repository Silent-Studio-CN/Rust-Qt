#![cfg_attr(windows, windows_subsystem = "windows")]
use rust_qt::*;
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    QApplication::init();
    QApplication::set_application_name("Rust-Qt P1 Window Demo");
    // 默认展示：不设置 QStyle，也不加载 QSS，使用 Qt 的平台默认外观。


    let mut win = QMainWindow::new();
    win.set_window_title("Rust-Qt · P1 Window Demo");
    win.resize(1000, 620);
    win.set_object_name("Root");

    let mut central = QWidget::new();
    let root = QVBoxLayout::new();
    root.set_margins(18, 16, 18, 16);
    root.set_spacing(10);

    let mut title = QLabel::new("P1 · QMainWindow");
    title.set_object_name("PageTitle");
    root.add_widget(&title);

    let mut sub = QLabel::new("QMenuBar · QMenu · QAction · QToolBar · QStatusBar · QDialog · QMessageBox · QFileDialog · QInputDialog");
    sub.set_object_name("Subtle");
    sub.set_word_wrap(true);
    root.add_widget(&sub);

    let mut card = QFrame::new();
    card.set_object_name("Card");
    let cl = QVBoxLayout::new();
    cl.set_margins(14, 12, 14, 12);
    cl.set_spacing(8);

    let mut hint = QLabel::new("菜单和工具栏共享同一个 QAction；状态栏显示最后一次动作的结果。");
    hint.set_word_wrap(true);
    cl.add_widget(&hint);

    let mut dialog_btn = QPushButton::new("打开 QDialog…");
    dialog_btn.set_object_name("OrangeButton");
    dialog_btn.on_clicked(|| {
        let mut dlg = QDialog::new();
        dlg.set_window_title("QDialog 示例");
        dlg.resize(420, 180);

        let body = QVBoxLayout::new();
        body.set_margins(16, 16, 16, 16);
        body.set_spacing(10);
        body.add_widget(&QLabel::new("这是一个 QDialog。\n点「确定」会调用 accept()。"));
        let ok = QPushButton::new("确定");
        body.add_widget(&ok);
        dlg.set_layout(&body);

        let dlg_cell = Rc::new(RefCell::new(dlg));
        let dlg_accept = Rc::clone(&dlg_cell);
        ok.on_clicked(move || { dlg_accept.borrow().accept(); });
        let result = dlg_cell.borrow().exec();
        println!("QDialog result = {result}");
    });
    cl.add_widget(&dialog_btn);

    let mut status = QStatusBar::new();
    status.show_message("就绪", 0);
    let status_cell = Rc::new(RefCell::new(status));

    let cut = Rc::clone(&status_cell);
    dialog_btn.on_clicked(move || { cut.borrow_mut().show_message("QDialog 打开", 2500); });

    card.set_layout(&cl);
    root.add_widget(&card);
    root.add_stretch();
    central.set_layout(&root);
    win.set_central_widget(&central);

    let mut menubar = QMenuBar::new();

    let mut file_menu = menubar.add_menu("文件");
    let mut open_action = file_menu.add_action("打开文件…");
    open_action.set_shortcut("Ctrl+O");
    let mut save_action = file_menu.add_action("另存为…");
    save_action.set_shortcut("Ctrl+S");
    file_menu.add_separator();
    let mut quit_action = file_menu.add_action("退出");
    quit_action.set_shortcut("Ctrl+Q");

    let mut dialog_menu = menubar.add_menu("对话框");
    let input_action = dialog_menu.add_action("QInputDialog…");
    let color_action = dialog_menu.add_action("QColorDialog…");
    let question_action = dialog_menu.add_action("QMessageBox::question…");

    let mut help_menu = menubar.add_menu("帮助");
    let about_action = help_menu.add_action("关于 Rust-Qt");

    let st = Rc::clone(&status_cell);
    open_action.on_triggered(move || {
        if let Some(path) = QFileDialog::get_open_file_name(None, "选择文件", "", "所有文件 (*)") {
            st.borrow_mut().show_message(&format!("已选择：{path}"), 4000);
            println!("open reason: {path}");
        }
    });
    let st = Rc::clone(&status_cell);
    save_action.on_triggered(move || {
        if let Some(path) = QFileDialog::get_save_file_name(None, "另存为", "", "所有文件 (*)") {
            st.borrow_mut().show_message(&format!("保存到：{path}"), 4000);
        }
    });
    quit_action.on_triggered(|| QApplication::quit());

    let st = Rc::clone(&status_cell);
    input_action.on_triggered(move || {
        if let Some(text) = QInputDialog::get_text(None, "QInputDialog", "请输入名称：", "默认值") {
            st.borrow_mut().show_message(&format!("输入：{text}"), 4000);
            println!("input: {text}");
        }
    });
    let st = Rc::clone(&status_cell);
    color_action.on_triggered(move || {
        if let Some(c) = QColorDialog::get_color(None, "选择一个颜色", "#e6edf7") {
            st.borrow_mut().show_message(&format!("颜色：{c}"), 4000);
        }
    });
    let st = Rc::clone(&status_cell);
    question_action.on_triggered(move || {
        let yes = QMessageBox::question(None, "确认", "继续执行吗？");
        st.borrow_mut().show_message(if yes { "选择了：是" } else { "选择了：否" }, 4000);
    });
    about_action.on_triggered(|| {
        QMessageBox::information(None, "关于 Rust-Qt", "Rust-Qt 0.1\nQt 6 Widgets 的 Rust 绑定\nMIT OR Apache-2.0");
    });

    let mut toolbar = QToolBar::new("主工具栏");
    toolbar.add_action(&open_action);
    toolbar.add_action(&save_action);
    toolbar.add_separator();
    toolbar.add_action(&input_action);

    win.set_menu_bar(&menubar);
    win.set_status_bar(&status_cell.borrow());
    win.add_tool_bar(&toolbar);

    win.show();
    QApplication::exec();
}
