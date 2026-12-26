# Rust-Qt 生成器计划

> 源文件： [docs/GENERATOR.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/GENERATOR.md)

每个绑定都手写只是 bootstrap，不是长期计划。Qt 7/8/9 必须是 regenerate 的活儿，不是重写。

## jqt-gen 做什么（以及我们借什么）

JQt 的 `tools/jqt-gen`（Rust）路子是对的：

```
jqt-gen fetch <classes>   # Qt members doc -> JSON model
jqt-gen plan <class>      # compare model with current implementation -> gaps
jqt-gen generate <class>  # emit pass-through method skeletons
```

核心思想是 **精调的生成器 + golden 样例** —— 生成无聊的 95%，只在语义层需要人类决定的地方手写。我们保留这个思想，但改输入源：Qt 文档 HTML 很脆。

## Rust-Qt：rq-gen

```
cargo run -p rq-gen -- fetch <classes>     # from local Qt headers/metatypes
cargo run -p rq-gen -- plan  <class>       # model vs current bindings
cargo run -p rq-gen -- generate <class>    # emit cpp/*.inc + src/generated/*.rs
cargo run -p rq-gen -- verify              # golden diff + compile checks
```

### 数据源（优先级）

1. **Qt metatype JSON**（Qt 安装自带，`QT_DIR/metatypes/*.json`）
2. **clang AST**（对已安装的 Qt 头文件，libclang），拿准确签名 / 默认参数 / 重载
3. Qt 在线文档仅作兜底

能避免就别爬 HTML。

### 生成器分层

- **L1 — 稳定手写核心（写一次）**：QApplication、对象生命周期、事件循环、QSS、callback trampoline、C ABI。
- **L2 — 策略/语义文件（手改，小）**：类型映射（QString ↔ Rust String、QList…）、所有权（parent vs owned）、skip list、信号名、void* 安全。
- **L3 — 生成面（100% 生成器）**：每类 C++ shim 函数与 Rust wrapper。

Qt7/Qt8/Qt9：跑 rq-gen 读新头文件即可；Qt 对象模型变了才调 L1/L2。不再逐类手写。

### 验证

- 生成输出确定性 + golden 快照
- 编译 + smoke 矩阵：Qt 6.8 LTS、6.11、6.12；先 macOS arm64，再 Windows/Linux
- 每次发布带一个 sample app，链接每个生成的家族

## 打包

### Rust 优先（主）

```toml
[dependencies]
rust-qt = "0.0.1"
```

标准 Cargo 源码 crate：用户有 Qt 6 SDK；build.rs 找 Qt 头文件/框架并链接 QtCore/QtGui/QtWidgets（需要时加 QtSvg）。

### JQt 式分系统发布包（次）

也沿用 JQt 的发版习惯，让非 Cargo 用户能消费：

```
rust-qt-<ver>-macos-arm64.zip      # librust_qt.dylib + headers + licenses + Qt frameworks/plugins (LGPL notices)
rust-qt-<ver>-windows-x64.zip      # rust_qt.dll + headers + Qt6*.dll + platforms/ + qt.conf
rust-qt-<ver>-linux-x64.tar.gz     # librust_qt.so + headers + licenses
```

说明：
- 动态库暴露 C ABI（稳定）；Rust 用户通常用 crate，不用预编 dylib
- Qt 是 LGPLv3：动态链接，带许可证/声明，别把 Qt 静态塞进 release dylib
- rpath/plugin path 细节照 JQt 的打包经验（Qt DLL 放 exe 旁、qt.conf Plugins=.、plugin path env 兜底）
- CI 矩阵：OS × arch（macOS arm64/x64、Windows x64、Linux x64）× Qt（6.8 LTS + 当前）
