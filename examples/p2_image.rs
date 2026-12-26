#![cfg_attr(windows, windows_subsystem = "windows")]

use rust_qt::*;

fn main() {
    QApplication::init();
    QApplication::set_application_name("Rust-Qt P2 Image Demo");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/community/fluent/preview.png");

    let img = QImage::from_file(path).expect("preview.png");
    println!("image {}x{} null={}", img.width(), img.height(), img.is_null());
    let small = img.scaled(260, 188, true);
    let pm = QPixmap::from_image(&small).expect("pixmap");
    let icon = QIcon::from_file(path);
    println!("icon null={}", icon.is_null());

    let mut tile = QImage::new(64, 40);
    tile.fill(QColor::from_hex("#38BDF8").unwrap());
    let savepath = std::env::temp_dir().join("rq_p2_image_saved.png");
    let savepath_s = savepath.to_string_lossy().to_string();
    let saved = small.save(&savepath_s);
    println!("saved={saved} {savepath_s}");
    let saved_line = format!("saved to {savepath_s}");

    let mut win = QWidget::new();
    win.set_window_title("Rust-Qt · P2 Image");
    win.set_fixed_size(QSize::new(760, 470));
    win.set_window_icon_obj(&icon);

    let dims = format!("QImage {}×{} → scaled 260×188 · QPixmap::from_image · QImage::new(64,40).fill()", img.width(), img.height());
    win.on_paint(move |p| {
        p.set_antialiasing(true);
        p.set_no_pen();
        p.set_brush(&QBrush::solid(QColor::from_hex("#0F172A").unwrap()));
        p.draw_rect(&QRect::new(0, 0, 760, 470));
        p.set_pen(&QPen::new(QColor::from_hex("#F8FAFC").unwrap()));
        p.draw_text(28.0, 44.0, "QImage / QPixmap / QIcon");
        p.set_pen(&QPen::new(QColor::from_hex("#94A3B8").unwrap()));
        p.draw_text(28.0, 70.0, &dims);

        p.draw_qimage(&small, &QRect::new(28, 90, 260, 188));
        p.draw_pixmap(&pm, &QRect::new(300, 90, 260, 188));
        p.draw_qimage(&tile, &QRect::new(590, 90, 64, 40));
        p.set_pen(&QPen::new(QColor::from_hex("#F8FAFC").unwrap()));
        p.draw_text_center(&QRect::new(570, 88, 104, 48), "new + fill");
        p.set_pen(&QPen::new(QColor::from_hex("#94A3B8").unwrap()));
        p.draw_text(590.0, 160.0, "tile 64×40");
        p.draw_text(28.0, 320.0, "left: QImage scaled (draw_qimage) · middle: QPixmap::from_image (draw_pixmap)");
        p.draw_text(28.0, 350.0, &saved_line);
    });

    win.show();
    QApplication::exec();
}
