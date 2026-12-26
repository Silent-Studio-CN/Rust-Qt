# 布局

> [English](/Rust-Qt/en/layouts/) · [返回首页](index.md)

布局交给 Qt 的 [QLayout](https://doc.qt.io/qt-6/qlayout.html) 家族处理。Rust-Qt 现在绑定三种：

| 类型 | Qt 文档 | 用途 |
|---|---|---|
| `QVBoxLayout` | [QVBoxLayout](https://doc.qt.io/qt-6/qvboxlayout.html) | 竖直排列 |
| `QHBoxLayout` | [QHBoxLayout](https://doc.qt.io/qt-6/qhboxlayout.html) | 水平排列 |
| `QGridLayout` | [QGridLayout](https://doc.qt.io/qt-6/qgridlayout.html) | 网格排列 |

## 基本用法

```rust
let root = QVBoxLayout::new();
root.set_margins(16, 16, 16, 16);
root.set_spacing(8);

root.add_widget(&QLabel::new("标题"));

let row = QHBoxLayout::new();
row.set_spacing(8);
let mut btn = QPushButton::new("确定");
btn.on_clicked(|| println!("ok"));
row.add_widget(&btn);
row.add_stretch();

root.add_layout(&row);
win.set_layout(&root);
```

- `add_widget(&widget)` — 把控件加进布局（Qt 自动设置 parent）
- `add_layout(&sublayout)` — QBoxLayout 里嵌套布局
- `add_stretch()` — 弹性空白
- `add_spacing(n)` — 固定间距
- `set_margins(l, t, r, b)` / `set_spacing(s)`

布局对象的 Rust 变量只是句柄；调 `widget.set_layout(&layout)` 后由 Qt 接管。请把它保留在作用域里。

## QGridLayout

```rust
let grid = QGridLayout::new();
grid.add_widget(&label, 0, 0, 1, 1);   // widget, row, col, rowspan, colspan
grid.add_widget(&edit, 0, 1, 1, 1);
grid.set_column_stretch(1, 1);        // 第 1 列拉伸
grid.set_row_stretch(0, 0);
win.set_layout(&grid);
```

方法：`add_widget(w, row, col, row_span, col_span)`、`set_column_stretch(col, stretch)`、`set_row_stretch(row, stretch)`。

## 注意

- ⚠ `QVBoxLayout/QHBoxLayout` 的 `add_layout` 有 `QLayoutLike` 的泛型参数（QVBoxLayout / QHBoxLayout / QGridLayout 都可以）。
- 布局宽度/高度由 Qt 计算；不要手动给内部 widget 固定过多尺寸。
- 要占满可用空间，在加完 widget 后 `add_stretch()`。
- 对应 Qt 的 [布局管理](https://doc.qt.io/qt-6/layout.html) 与 [QBoxLayout](https://doc.qt.io/qt-6/qboxlayout.html) 文档。
