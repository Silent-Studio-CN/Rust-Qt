# 安装与第一个窗口

> [English](/Rust-Qt/en/getting-started/) · [返回首页](index.md)

> **版本说明**：本页依赖安装示例使用 crates.io 当前发布版 **0.0.1**；Qt 自动发现 / 支持清单 / 强制编译是 main（**0.0.2 开发版**）的新逻辑，见 [编译与 Qt 版本](build-and-test/qt-version.md)。

## 要求

- **Rust** 1.85+（MSRV 未定）
- **Qt 6 开发套件**
  - macOS：Qt 6.11.2 `macos`（framework）
  - Windows：Qt 6.11.2 `msvc2022_64` + MSVC（VS 18 Insiders / vcvars64）
  - Linux：include + lib 分支已写，等 Ubuntu VM 验证
- 已有 Qt 6 SDK 的目录（`RUST_QT_DIR`）

## 作为依赖

```bash
cargo add rust-qt@0.0.1
```

或在 Cargo.toml：

```toml
[dependencies]
rust-qt = "0.0.1"
```

源码 / 本地开发也可用 git 或 path 依赖。

## 让构建找到 Qt

Qt 6 开发套件是编译前提。`build.rs` 会优先读 `RUST_QT_DIR`（也认旧 `WEBTOOL_QT_DIR` / `QTDIR`），否则自动扫描常见 Qt 安装目录，并对照已验证版本清单；只找到未验证版本时会拒绝编译并提示用 `RUST_QT_ALLOW_UNTESTED=1` 强制编译。

完整规则、支持清单、强制编译开关和 Windows / macOS 步骤见 **[编译与 Qt 版本](build-and-test/qt-version.md)**。

> crates.io 当前发布的 **0.0.1** 还没有自动发现 / 支持清单 / 强制编译逻辑，只能手动设置 `RUST_QT_DIR`。

## 构建

更完整的构建要求与报错处理见 [编译与 Qt 版本](build-and-test/qt-version.md)。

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
