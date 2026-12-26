#![cfg_attr(windows, windows_subsystem = "windows")]

use rust_qt::*;

fn main() {
    QApplication::init();
    QApplication::set_application_name("Rust-Qt P1-3 Views");

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt · P1-3 Views");
    win.set_geometry(QRect::new(360, 160, 980, 680));
    win.set_minimum_size(QSize::new(820, 560));

    let root = QVBoxLayout::new();
    root.set_margins(16, 14, 16, 14);
    root.set_spacing(8);

    let top_row = QHBoxLayout::new();
    let mut text_edit = QTextEdit::new();
    text_edit.set_placeholder_text("QTextEdit：输入一点东西…");
    text_edit.set_html("<p><b>QTextEdit</b> — editable rich text</p>");
    text_edit.on_text_changed(|| println!("textedit changed"));
    top_row.add_widget(&text_edit);

    let mut browser = QTextBrowser::new();
    browser.set_open_external_links(false);
    browser.set_html("<h2>QTextBrowser</h2><p>只读 HTML，可带 <a href=\"https://doc.qt.io/qt-6/qtextbrowser.html\">Qt 文档链接</a>。</p>");
    top_row.add_widget(&browser);
    root.add_layout(&top_row);

    let mut splitter = QSplitter::new();

    let mut list = QListWidget::new();
    list.add_item("HTTP");
    list.add_item("HTTPS");
    list.add_item("TCP");
    list.set_current_row(0);
    list.on_current_row_changed(|row| println!("list row changed: {row}"));
    list.set_fixed_width(180);
    splitter.add_widget(&list);

    let mut table = QTableWidget::new(3, 3);
    table.set_horizontal_header_labels(&["Name", "Type", "Status"]);
    table.set_item(0, 0, "nginx");   table.set_item(0, 1, "server"); table.set_item(0, 2, "200");
    table.set_item(1, 0, "postgres"); table.set_item(1, 1, "db");     table.set_item(1, 2, "5433");
    table.set_item(2, 0, "redis");   table.set_item(2, 1, "cache");  table.set_item(2, 2, "6379");
    table.set_current_cell(0, 0);
    table.on_cell_clicked(|r, c| println!("cell clicked: {r},{c}"));
    splitter.add_widget(&table);

    let mut tree = QTreeWidget::new();
    tree.set_header_labels(&["Name", "Value"]);
    let mut http = tree.add_top_level_item("HTTP");
    http.set_text(1, "200 OK");
    let mut get = http.add_child("GET /");
    get.set_text(1, "0.4 ms");
    let mut post = http.add_child("POST /api");
    post.set_text(1, "12.6 ms");
    let mut tcp = tree.add_top_level_item("TCP");
    tcp.set_text(1, "connected");
    let mut conn = tcp.add_child("192.168.1.10:443");
    conn.set_text(1, "TLS");
    tree.expand_all();
    splitter.add_widget(&tree);

    splitter.set_sizes(&[180, 330, 400]);
    root.add_widget(&splitter);

    root.add_stretch();
    win.set_layout(&root);
    win.show();
    QApplication::exec();
}
