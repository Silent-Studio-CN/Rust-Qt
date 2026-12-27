# 编译与 Qt 版本

> [English](/Rust-Qt/en/build-and-test/qt-version/) · [返回首页](../index.md) · [测试与验收](testing.md)

> **版本说明**：本文档对应 GitHub `main`（0.0.2 开发版，**尚未发布**）。crates.io 上的 **0.0.1 没有**下面的 Qt 自动发现/支持清单/强制编译逻辑，只认 `RUST_QT_DIR`（及旧 `WEBTOOL_QT_DIR`）；找不到 Qt 时还可能打印误导性的 macOS 路径。

## 要求

- **Rust** 1.85+（MSRV 未定）
- **Qt 6 开发套件**（头文件 + 库）
  - macOS：Qt 6.11.2 `macos`（framework）
  - Windows：Qt 6.11.2 `msvc2022_64` + MSVC，需要先 `vcvars64.bat`
  - Linux：include/lib 分支已写，Ubuntu VM 上还没验证
- 需要 `Qt6Core`、`Qt6Gui`、`Qt6Widgets`、`Qt6Svg`（macOS 为 `QtSvg.framework`）

## build.rs 如何找 Qt

`build.rs` 在每次构建时按以下顺序查找：

1. **环境变量**：`RUST_QT_DIR` → `WEBTOOL_QT_DIR` → `QTDIR`。设置了就使用它（必须是包含 `lib/` 和 `include/` 的 Qt 安装根目录）
2. **扫描标准安装位置**：
   - macOS：`~/Qt/*/macos`、`~/.local/Qt/*/macos`
   - Windows：`D:/Qt/*/msvc2022_64`、`C:/Qt/*/msvc2022_64`、`%USERPROFILE%/Qt/*/msvc2022_64`
   - 目录名里的版本号会被识别；显式目录的版本还会尝试读 `mkspecs/qconfig.pri`
3. 读取**已验证版本清单** `qt-support.txt` 并作出决定

为了少踩坑，Windows 上还会检查 `lib/Qt6Core.lib`、`Qt6Gui.lib`、`Qt6Widgets.lib`、`Qt6Svg.lib` 是否存在。

## 已验证版本清单

仓库根的 [`qt-support.txt`](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/qt-support.txt) 列出实测过的版本（当前只有 `6.11.2`）：

```text
# Rust-Qt verified Qt versions (one exact version per line)
6.11.2
```

维护者只有在某个 Qt 版本经过实际测试后才把它加进去；将来加 Qt 6.12 / 8 / 9 也是改这一处。

## 命中清单 / 未命中清单

- **找到清单里的版本** → 直接编译，没有警告。装了多个版本时，选最高的已验证版本
- **只找到清单外的版本** → 默认报错，并列出检测到的所有版本，例如：

  ```text
  Found Qt installation(s), but none is in the verified list.
  Verified Qt versions: 6.11.2
  Detected:
    - Qt 6.12.0 at C:/Qt/6.12.0/msvc2022_64
  These versions have NOT been tested with Rust-Qt and may have unknown bugs.
  ```

  **build.rs 不会交互式地弹问题让用户输入**（CI / IDE 里没有可用的 stdin，问了会卡住）。确认风险后，用一个环境变量作为“确认”：

  ```bash
  # macOS / Linux
  RUST_QT_ALLOW_UNTESTED=1 cargo build
  ```

  ```powershell
  # Windows PowerShell
  $env:RUST_QT_ALLOW_UNTESTED = "1"
  cargo build
  ```

  强制编译会用检测到的最高版本，并输出：

  ```text
  cargo:warning=Using UNTESTED Qt 6.12.0 at C:/Qt/6.12.0/msvc2022_64 — not in the verified list (6.11.2); unknown bugs are possible.
  ```

- **显式指定了 `RUST_QT_DIR` 但它不在清单里** → 同样默认报错；加 `RUST_QT_ALLOW_UNTESTED=1` 才会带着 warning 编译
- **完全没找到 Qt** → 报错并提示安装/设置 `RUST_QT_DIR`

### 用户自己的支持清单

升级依赖时不想改仓库文件，可以用 `RUST_QT_SUPPORT_FILE` 指向自己的清单：

```bash
RUST_QT_SUPPORT_FILE=/path/to/my-qt-support.txt cargo build
```

格式相同（一行一个精确版本号，`#` 注释）。这不会被升级覆盖；改坏了（写了没测过的版本）后果由修改者承担。

### 查看当前选中的版本

构建脚本会把选中的版本写进编译期环境变量 `RUST_QT_VERSION`，可以在 `build.rs` 或 `option_env!("RUST_QT_VERSION")` 里读取。

## 平台构建

```bash
cargo build                  # 编译依赖
cargo run --example theme_demo
```

- **macOS**：Qt Online Installer 安装 Qt 6.11.2 → macOS；一般自动发现 `~/Qt/6.11.2/macos`
- **Windows**：安装 Qt 6.11.2 → **MSVC 2022 64-bit**（不是 MinGW）；从 x64 MSVC 开发者命令行（已运行 `vcvars64.bat`）构建
  ```bat
  call "C:/Program Files/Microsoft Visual Studio/2022/Community/VC/Auxiliary/Build/vcvars64.bat"
  set RUST_QT_DIR=D:/Qt/6.11.2/msvc2022_64
  set PATH=D:/Qt/6.11.2/msvc2022_64/bin;%PATH%
  cargo build
  ```
- **Linux**：尚未实测；确认兼容后再把版本加入清单

## 常见构建错误

| 报错 | 含义 / 处理 |
|---|---|
| `Qt 6 development kit not found` | 没装 Qt 或不在扫描位置；安装 Qt 6 或设置 `RUST_QT_DIR` |
| `Found Qt installation(s), but none is in the verified list` | 版本未验证；用上面的 `RUST_QT_ALLOW_UNTESTED=1` 或加入支持清单 |
| `RUST_QT_DIR is set to '…', but that directory does not exist` | 路径写错；指向 Qt 安装根目录，不是 `bin/` 或 `lib/` |
| `Qt directory '…' is missing Qt6Widgets.lib in lib/` | Qt 套件不完整，或选错了 MinGW/目录 |
| `error: failed to run custom build command for rust-qt` + 往上看 | Cargo 会先打印 build script 的输出；真正原因在 `panicked at build.rs` 后面几行 |

更多 QSS/控件问题见 [FAQ](../faq.md)。
