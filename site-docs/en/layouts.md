# Layouts

> [简体中文](/Rust-Qt/layouts/) · [Back to index](index.md)

Layouts use Qt's [QLayout](https://doc.qt.io/qt-6/qlayout.html) family. Three types are bound:

| Type | Qt docs | Purpose |
|---|---|---|
| `QVBoxLayout` | [QVBoxLayout](https://doc.qt.io/qt-6/qvboxlayout.html) | vertical layout |
| `QHBoxLayout` | [QHBoxLayout](https://doc.qt.io/qt-6/qhboxlayout.html) | horizontal layout |
| `QGridLayout` | [QGridLayout](https://doc.qt.io/qt-6/qgridlayout.html) | grid layout |

## Basic usage

```rust
let root = QVBoxLayout::new();
root.set_margins(16, 16, 16, 16);
root.set_spacing(8);

root.add_widget(&QLabel::new("Title"));

let row = QHBoxLayout::new();
row.set_spacing(8);
let mut btn = QPushButton::new("OK");
btn.on_clicked(|| println!("ok"));
row.add_widget(&btn);
row.add_stretch();

root.add_layout(&row);
win.set_layout(&root);
```

- `add_widget(&widget)`: add a widget (Qt sets its parent)
- `add_layout(&sublayout)`: nest a layout (QBoxLayout)
- `add_stretch()`: flexible space
- `add_spacing(n)`: fixed spacing
- `set_margins(l, t, r, b)` / `set_spacing(s)`

The Rust layout variable is just a handle. After `widget.set_layout(&layout)`, Qt owns it; keep it in scope.

## QGridLayout

```rust
let grid = QGridLayout::new();
grid.add_widget(&label, 0, 0, 1, 1);   // widget, row, col, rowspan, colspan
grid.add_widget(&edit, 0, 1, 1, 1);
grid.set_column_stretch(1, 1);        // column 1 expands
grid.set_row_stretch(0, 0);
win.set_layout(&grid);
```

Methods: `add_widget(w, row, col, row_span, col_span)`, `set_column_stretch(col, stretch)`, `set_row_stretch(row, stretch)`.

## Notes

- `add_layout` takes any `QLayoutLike` (QVBoxLayout, QHBoxLayout or QGridLayout).
- Let Qt calculate sizes; avoid over-constraining child widgets.
- Add `add_stretch()` when content should stay at the top.
- Qt references: [Layout management](https://doc.qt.io/qt-6/layout.html) and [QBoxLayout](https://doc.qt.io/qt-6/qboxlayout.html).
