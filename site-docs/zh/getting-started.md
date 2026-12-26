# 安装与第一个窗口

> [English](/Rust-Qt/en/getting-started/) · [返回首页](index.md)

## 要求

- **Rust** 1.85+（MSRV 未定）
- **Qt 6 开发套件**
  - macOS：Qt 6.11.2 `macos`（framework）
  - Windows：Qt 6.11.2 `msvc2022_64` + MSVC（VS 18 Insiders / vcvars64）
  - Linux：include + lib 分支已写，等 Ubuntu VM 验证
- 已有 Qt 6 SDK 的目录（`RUST_QT_DIR`）

## 作为依赖

Rust-Qt 还没发 crates.io，用 git dependency：

```toml
[dependencies]
rust-qt = { git = "https://github.com/Silent-Studio-CN/Rust-Qt" }
```

或在 clone 后本地开发：`rust-qt = { path = "../Rust-Qt" }`。

## 设置 Qt 路径

`build.rs` 读 `RUST_QT_DIR`（旧 `WEBTOOL_QT_DIR` 也认）：

```bash
export RUST_QT_DIR="$HOME/Qt/6.11.2/macos"      # macOS
# Windows: 默认 D:/Qt/6.11.2/msvc2022_64
```

- macOS 默认：`~/Qt/6.11.2/macos`
- Windows 默认：`D:/Qt/6.11.2/msvc2022_64`

## 构建

```bash
cargo build --example smoke
cargo run --example smoke        # 点一下按钮：终端会打印 clicked!
cargo run --example theme_demo   # 完整 QSS / combo 示例
```

Windows 需要先进入 MSVC 环境（`vcvars64.bat`）：

```bat
call "C:/Program Files/Microsoft Visual Studio/18/Insiders/VC/Auxiliary/Build/vcvars64.bat"
set RUST_QT_DIR=D:/Qt/6.11.2/msvc2022_64
set PATH=D:/Qt/6.11.2/msvc2022_64/bin;%PATH%
cargo run --example theme_demo
```

`build.rs` 会编译 `cpp/qtshim.cpp` 并链接 QtCore / QtGui / QtWidgets / QtSvg。Qt 6.11.2 的一个已知坑：MSVC 必须加 `/Zc:__cplusplus`（build.rs 已处理）。

## 第一个窗口

```rust
use rust_qt::*;

fn main() {
    QApplication::init();
    QApplication::set_style("Fusion");       // 全平台同 QStyle

    let mut win = QWidget::new();
    win.set_window_title("Hello Rust-Qt");
    win.resize(480, 240);

    let root = QVBoxLayout::new();
    root.set_margins(20, 20, 20, 20);
    root.set_spacing(10);

    root.add_widget(&QLabel::new("你好，Qt"));
    let mut btn = QPushButton::new("点我");
    btn.on_clicked(|| println!("clicked!"));
    root.add_widget(&btn);

    win.set_layout(&root);
    win.show();
    QApplication::exec();
}
```

接下来看 [核心概念](concepts.md)。
