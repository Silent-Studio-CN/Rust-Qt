#![cfg_attr(windows, windows_subsystem = "windows")]

use rust_qt::*;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

const PAGE_CSS: &str = r##"
body { font-size: 14px; color: #24282E; }
h1 { font-size: 30px; color: #1B1B1B; font-weight: 700; }
h2 { font-size: 22px; color: #1B1B1B; font-weight: 700; }
h3 { font-size: 16px; color: #1B1B1B; }
p { margin: 6px 0; }
li { margin: 4px 0; }
pre { background-color: #F2F6FA; border: 1px solid #E1E5EA; padding: 10px; color: #1B1B1B; font-family: "Menlo", "Consolas", "Courier New", monospace; font-size: 12px; }
a { color: #0067C0; text-decoration: none; }
hr { color: #E1E5EA; }
"##;

const LESSONS_ZH: [(&str, &str); 6] = [
    ("欢迎", r##"
<h1>欢迎使用 Rust-Qt</h1>
<p>一个以 Q 为先、信号槽友好的 Qt 6 Widgets Rust 绑定。</p>
<p>这就是你的起步工程：这份欢迎页本身就是用 Rust-Qt 写的。</p>
<pre>cargo run</pre>
<p>文档站：<a href="https://silent-studio-cn.github.io/Rust-Qt/">silent-studio-cn.github.io/Rust-Qt</a></p>
<hr>
<h3>从这里开始</h3>
<ul>
<li>左侧六篇短教程：从第一个窗口到 QPainter 自绘。</li>
<li>这个项目在 Cargo.toml 里已经依赖 rust-qt。</li>
<li>改 src/main.rs，再运行一次 cargo run。</li>
</ul>
"##),
    ("1 · 第一个窗口", r##"
<h2>1 · 第一个窗口</h2>
<pre>QApplication::init();

let mut win = QWidget::new();
win.set_window_title("Hello, Rust-Qt");
win.set_fixed_size(QSize::new(480, 280));
win.show();

QApplication::exec();</pre>
<ul>
<li><b>QApplication::init()</b>：整个程序只调一次，初始化 Qt。</li>
<li><b>QWidget::new()</b>：创建一个窗口（底层其实是 RqWidget 子类）。</li>
<li><b>show()</b> 之后 <b>exec()</b> 进入事件循环，窗口才会留在屏幕上。</li>
</ul>
<p>试试：把 set_window_title 里的字改成你喜欢的。</p>
"##),
    ("2 · 布局", r##"
<h2>2 · 用布局摆放控件</h2>
<p>窗口大小变化时，布局会自动排好控件，不用自己算坐标。</p>
<pre>let root = QVBoxLayout::new();
root.set_margins(24, 24, 24, 24);
root.set_spacing(12);

let mut label = QLabel::new("你好，Rust-Qt");
let mut button = QPushButton::new("点我");
root.add_widget(&label);
root.add_widget(&button);
root.add_stretch();
win.set_layout(&root);</pre>
<ul>
<li>QVBoxLayout 竖着排，QHBoxLayout 横着排，QGridLayout 按格子排。</li>
<li>add_stretch() 把剩余空间留白，控件就不会被拉满。</li>
<li>Rust 这边要保证 widget 变量活到用完（还没有 handle registry）。</li>
</ul>
"##),
    ("3 · 信号与槽", r##"
<h2>3 · 信号与槽</h2>
<p>在 Rust 里，Qt 的信号用闭包接收。可改的状态通常包在 Rc&lt;Cell&gt; 或 Rc&lt;RefCell&gt; 里：</p>
<pre>use std::cell::Cell;
use std::rc::Rc;

let count = Rc::new(Cell::new(0));
let c = Rc::clone(&count);

let mut button = QPushButton::new("点我");
button.on_clicked(move || {
    c.set(c.get() + 1);
    println!("clicked {} times", c.get());
});</pre>
<p>其它常用信号：on_text_edited、on_text_changed、on_value_changed、on_current_row_changed。</p>
"##),
    ("4 · QSS 样式", r##"
<h2>4 · QSS 样式</h2>
<p>Qt Style Sheet 和 CSS 很像，可以给整个应用、单个窗口或一个控件设置：</p>
<pre>QApplication::set_style_sheet(
    "QPushButton { background: #2563EB; color: white; border: none; border-radius: 8px; padding: 8px 14px; }"
);

win.set_style_sheet("QLabel { color: #93C5FD; }");</pre>
<p>类名选择器、ID 选择器（set_object_name）和 :hover 之类都能用。</p>
<p>这个 starter 用的就是 community/fluent/theme.qss：按钮深浅、:pressed 下压、卡片和输入框都是它。</p>
"##),
    ("5 · 自定义绘制", r##"
<h2>5 · 自定义绘制：QPainter</h2>
<p>QWidget::new() 返回的其实是 RqWidget：注册 on_paint 后，每次重绘都会把 QPainter 交给你的闭包。</p>
<pre>w.on_paint(|p| {
    p.set_antialiasing(true);
    p.set_brush(&QBrush::solid(QColor::from_hex("#2563EB").unwrap()));
    p.set_pen(&QPen::new(QColor::from_hex("#93C5FD").unwrap()).width(2.0));
    p.draw_rounded_rect(&QRect::new(20, 20, 240, 120), 16.0);
    p.set_pen(&QPen::new(QColor::from_hex("#FFFFFF").unwrap()));
    p.draw_text(40.0, 60.0, "Hello, painter");
});</pre>
<ul>
<li>pen 用来描边、写字；brush 用来填色。</li>
<li>状态变了以后，调 w.update() 才会重画。</li>
</ul>
<p>下一步：看看 examples/ 里的 p2_paint.rs 和 p2_anim.rs。</p>
"##),
];

const LESSONS_EN: [(&str, &str); 6] = [
    ("Welcome", r##"
<h1>Welcome to Rust-Qt</h1>
<p>A Q-first, signal/slot-friendly Rust binding for Qt 6 Widgets.</p>
<p>This is your starter project — this welcome page itself is written with Rust-Qt.</p>
<pre>cargo run</pre>
<p>Docs: <a href="https://silent-studio-cn.github.io/Rust-Qt/en/">silent-studio-cn.github.io/Rust-Qt/en</a></p>
<hr>
<h3>Start here</h3>
<ul>
<li>Six short lessons on the left: from your first window to custom QPainter drawing.</li>
<li>This project already depends on rust-qt from Cargo.toml.</li>
<li>Edit src/main.rs, then run cargo run again.</li>
</ul>
"##),
    ("1 · First window", r##"
<h2>1 · Your first window</h2>
<pre>QApplication::init();

let mut win = QWidget::new();
win.set_window_title("Hello, Rust-Qt");
win.set_fixed_size(QSize::new(480, 280));
win.show();

QApplication::exec();</pre>
<ul>
<li><b>QApplication::init()</b>: call once per process to initialize Qt.</li>
<li><b>QWidget::new()</b>: create a window (it is actually an RqWidget subclass).</li>
<li>After <b>show()</b>, <b>exec()</b> enters the event loop and keeps the window on screen.</li>
</ul>
<p>Try: change the title in set_window_title.</p>
"##),
    ("2 · Layouts", r##"
<h2>2 · Lay out widgets</h2>
<p>Layouts arrange widgets automatically as the window is resized.</p>
<pre>let root = QVBoxLayout::new();
root.set_margins(24, 24, 24, 24);
root.set_spacing(12);

let mut label = QLabel::new("Hello, Rust-Qt");
let mut button = QPushButton::new("Click me");
root.add_widget(&label);
root.add_widget(&button);
root.add_stretch();
win.set_layout(&root);</pre>
<ul>
<li>QVBoxLayout stacks, QHBoxLayout lines up, QGridLayout uses a grid.</li>
<li>add_stretch() leaves the extra space empty so widgets keep their natural size.</li>
<li>Keep widget variables alive until you are done with them (there is no handle registry yet).</li>
</ul>
"##),
    ("3 · Signals & slots", r##"
<h2>3 · Signals and slots</h2>
<p>In Rust, Qt signals are received by closures. Mutable state usually lives in Rc&lt;Cell&gt; or Rc&lt;RefCell&gt;:</p>
<pre>use std::cell::Cell;
use std::rc::Rc;

let count = Rc::new(Cell::new(0));
let c = Rc::clone(&count);

let mut button = QPushButton::new("Click me");
button.on_clicked(move || {
    c.set(c.get() + 1);
    println!("clicked {} times", c.get());
});</pre>
<p>Other common signals: on_text_edited, on_text_changed, on_value_changed, on_current_row_changed.</p>
"##),
    ("4 · QSS styling", r##"
<h2>4 · QSS styling</h2>
<p>Qt Style Sheet looks a lot like CSS. Set it for the whole application, a window, or a widget:</p>
<pre>QApplication::set_style_sheet(
    "QPushButton { background: #2563EB; color: white; border: none; border-radius: 8px; padding: 8px 14px; }"
);

win.set_style_sheet("QLabel { color: #93C5FD; }");</pre>
<p>Class selectors, object-name selectors (set_object_name) and :hover all work.</p>
<p>This starter uses community/fluent/theme.qss: button depth, :pressed motion, cards and inputs all come from it.</p>
"##),
    ("5 · Custom paint", r##"
<h2>5 · Custom painting: QPainter</h2>
<p>The QWidget from QWidget::new() is actually an RqWidget: register on_paint and Qt hands a QPainter to your closure on every repaint.</p>
<pre>w.on_paint(|p| {
    p.set_antialiasing(true);
    p.set_brush(&QBrush::solid(QColor::from_hex("#2563EB").unwrap()));
    p.set_pen(&QPen::new(QColor::from_hex("#93C5FD").unwrap()).width(2.0));
    p.draw_rounded_rect(&QRect::new(20, 20, 240, 120), 16.0);
    p.set_pen(&QPen::new(QColor::from_hex("#FFFFFF").unwrap()));
    p.draw_text(40.0, 60.0, "Hello, painter");
});</pre>
<ul>
<li>pen outlines and writes text; brush fills shapes.</li>
<li>call w.update() after state changes to repaint.</li>
</ul>
<p>Next: look at examples/p2_paint.rs and p2_anim.rs.</p>
"##),
];

fn asset_dir() -> String {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            candidates.push(d.join("assets"));
            candidates.push(d.join("../Resources/assets"));
        }
    }
    candidates.push(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"));
    for c in candidates {
        if c.exists() {
            return c.canonicalize().unwrap_or(c).to_string_lossy().replace('\\', "/");
        }
    }
    panic!("assets not found: add assets/ next to the executable or in CARGO_MANIFEST_DIR");
}

fn html_page(zh: bool, i: usize) -> String {
    let lessons: &[(&str, &str)] = if zh { &LESSONS_ZH } else { &LESSONS_EN };
    format!("<html><head><style>{}</style></head><body>{}</body></html>", PAGE_CSS, lessons[i].1)
}

fn update_status(label: &Rc<RefCell<QLabel>>, clicks: u32, chars: usize, fast: bool) {
    label.borrow_mut().set_text(&format!(
        "clicks {} · chars {} · speed {}",
        clicks, chars, if fast { "2x" } else { "1x" }
    ));
}

fn detect_chinese() -> bool {
    if let Ok(v) = std::env::var("RUST_QT_LANG") {
        let v = v.to_lowercase();
        if !v.is_empty() { return v.starts_with("zh"); }
    }
    QApplication::system_language().to_lowercase().starts_with("zh")
}

fn prefers_dark() -> bool {
    match QApplication::color_scheme() {
        ColorScheme::Dark => true,
        ColorScheme::Light => false,
        ColorScheme::Unknown => {
            let h = QApplication::current_hour();
            h < 7 || h >= 19
        }
    }
}

fn main() {
    QApplication::init();
    QApplication::set_application_name("Rust-Qt Starter");
    QApplication::set_style("Fusion");

    let zh = detect_chinese();
    let system_scheme = QApplication::color_scheme();
    let hour = QApplication::current_hour();
    let want_dark = prefers_dark();
    // dark theme ships later; single main.rs entry point is ready for it.
    let theme_name = "light";
    println!("locale={} color_scheme={:?} hour={} prefers_dark={} theme={}",
        QApplication::system_language(), system_scheme, hour, want_dark, theme_name);

    let ad = asset_dir();
    let css = include_str!("../assets/theme.qss").replace("__ASSET_DIR__", &ad);
    let css = format!("{}\nQPushButton#NavButton {{ text-align: left; }}\n", css);
    QApplication::set_style_sheet(&css);

    let mut win = QWidget::new();
    win.set_window_title(if zh { "Rust-Qt · 起步工程" } else { "Rust-Qt · Starter" });
    win.set_object_name("Root");
    win.resize(1120, 740);

    let root = QVBoxLayout::new();
    root.set_margins(0, 0, 0, 0);
    root.set_spacing(0);

    let mut top = QFrame::new();
    top.set_object_name("TopChrome");
    top.set_fixed_height(50);
    let tl = QHBoxLayout::new();
    tl.set_margins(16, 8, 16, 8);
    tl.set_spacing(8);
    let mut brand = QLabel::new("Rust-Qt");
    brand.set_object_name("Brand");
    let mut top_sub = QLabel::new(if zh { "Qt 6 Widgets · 起步工程" } else { "Qt 6 Widgets · Starter" });
    top_sub.set_object_name("Subtle");
    tl.add_widget(&brand);
    tl.add_widget(&top_sub);
    tl.add_stretch();
    let mut ver = QLabel::new("0.0.2 · Qt 6.11.2");
    ver.set_object_name("Subtle");
    tl.add_widget(&ver);
    top.set_layout(&tl);
    root.add_widget(&top);

    let body = QHBoxLayout::new();
    body.set_margins(18, 14, 18, 12);
    body.set_spacing(12);

    let mut left = QFrame::new();
    left.set_object_name("Card");
    left.set_fixed_width(246);
    let ll = QVBoxLayout::new();
    ll.set_margins(12, 12, 12, 12);
    ll.set_spacing(4);
    let mut kicker = QLabel::new(if zh { "8 分钟上手" } else { "8-minute quick start" });
    kicker.set_object_name("Subtle");
    ll.add_widget(&kicker);

    let lessons: &[(&str, &str)] = if zh { &LESSONS_ZH } else { &LESSONS_EN };
    let nav = Rc::new(RefCell::new(Vec::<QPushButton>::new()));
    let page = Rc::new(RefCell::new(QTextBrowser::new()));
    page.borrow_mut().set_object_name("WebView");
    page.borrow_mut().set_open_external_links(true);
    page.borrow_mut().set_html(&html_page(zh, 0));

    for (i, (title, _)) in lessons.iter().enumerate() {
        let mut b = QPushButton::new(title);
        b.set_object_name("NavButton");
        b.set_property_bool("active", i == 0);
        b.set_fixed_width(222);
        nav.borrow_mut().push(b);
    }
    for i in 0..nav.borrow().len() {
        let nv = Rc::clone(&nav);
        let pg = Rc::clone(&page);
        nav.borrow()[i].on_clicked(move || {
            let mut v = nv.borrow_mut();
            for (j, b) in v.iter_mut().enumerate() {
                b.set_property_bool("active", j == i);
            }
            drop(v);
            pg.borrow_mut().set_html(&html_page(zh, i));
        });
        ll.add_widget(&nav.borrow()[i]);
    }
    ll.add_stretch();
    let mut side_hint = QLabel::new(if zh { "6 篇 · 离线教程" } else { "6 lessons · offline" });
    side_hint.set_object_name("Subtle");
    ll.add_widget(&side_hint);
    left.set_layout(&ll);
    body.add_widget(&left);

    let right = QVBoxLayout::new();
    right.set_spacing(10);
    right.set_margins(0, 0, 0, 0);
    right.add_widget(&*page.borrow());

    let mut detail = QFrame::new();
    detail.set_object_name("Card");
    let dl = QVBoxLayout::new();
    dl.set_margins(14, 10, 14, 10);
    dl.set_spacing(8);

    let dh = QHBoxLayout::new();
    let mut dt = QLabel::new(if zh {
        "Fluent 细节试玩 — 输入框沿 X 轴伸展 · 按钮深浅 · 按压 · 全局动画速度"
    } else {
        "Fluent details — QLineEdit stretches on X · button depth · pressed state · global animation speed"
    });
    dt.set_object_name("CardTitle");
    let status = Rc::new(RefCell::new(QLabel::new("clicks 0 · chars 0 · speed 1x")));
    status.borrow_mut().set_object_name("Subtle");
    dh.add_widget(&dt);
    dh.add_stretch();
    dh.add_widget(&*status.borrow());
    dl.add_layout(&dh);

    let row = QHBoxLayout::new();
    row.set_spacing(8);
    let mut edit = QLineEdit::new();
    edit.set_placeholder_text(if zh {
        "在输入框里打点字 —— QHBoxLayout 会把它沿 X 轴铺满"
    } else {
        "Type here — QHBoxLayout stretches this field across X"
    });
    let clicks = Rc::new(Cell::new(0u32));
    let chars = Rc::new(Cell::new(0usize));
    let fast = Rc::new(Cell::new(false));

    let st = Rc::clone(&status);
    let ch = Rc::clone(&chars);
    let cl = Rc::clone(&clicks);
    let fa = Rc::clone(&fast);
    edit.on_text_edited(move |t| {
        ch.set(t.chars().count());
        update_status(&st, cl.get(), ch.get(), fa.get());
    });
    row.add_widget(&edit);

    let mut orange = QPushButton::new(if zh { "按一下 +1" } else { "Click +1" });
    orange.set_object_name("OrangeButton");
    let st = Rc::clone(&status);
    let ch = Rc::clone(&chars);
    let cl = Rc::clone(&clicks);
    let fa = Rc::clone(&fast);
    orange.on_clicked(move || {
        cl.set(cl.get() + 1);
        update_status(&st, cl.get(), ch.get(), fa.get());
    });
    row.add_widget(&orange);

    let mut gray = QPushButton::new(if zh { "灰按钮" } else { "Gray button" });
    gray.set_object_name("GrayButton");
    gray.on_clicked(|| println!("gray clicked"));
    row.add_widget(&gray);

    let speed = QCheckBox::new(if zh { "全局动画 2×" } else { "2× animation speed" });
    let st = Rc::clone(&status);
    let ch = Rc::clone(&chars);
    let cl = Rc::clone(&clicks);
    let fa = Rc::clone(&fast);
    speed.on_toggled(move |on| {
        fa.set(on);
        Animation::set_speed(if on { 2.0 } else { 1.0 });
        update_status(&st, cl.get(), ch.get(), fa.get());
    });
    row.add_widget(&speed);
    dl.add_layout(&row);
    detail.set_layout(&dl);
    right.add_widget(&detail);
    body.add_layout(&right);
    root.add_layout(&body);

    let foot = QHBoxLayout::new();
    foot.set_margins(18, 0, 18, 8);
    let mut f = QLabel::new(if zh {
        "文档站：https://silent-studio-cn.github.io/Rust-Qt/   ·   MIT / Apache-2.0"
    } else {
        "Docs: https://silent-studio-cn.github.io/Rust-Qt/en/   ·   MIT / Apache-2.0"
    });
    f.set_object_name("Subtle");
    foot.add_widget(&f);
    foot.add_stretch();
    root.add_layout(&foot);

    win.set_layout(&root);
    win.show();
    QApplication::exec();
}
