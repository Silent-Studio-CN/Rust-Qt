# 版本策略

> 源文件： [docs/VERSIONING.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/VERSIONING.md)

Rust-Qt 的版本号是 `MAJOR.MINOR.PATCH`（SemVer）。

## 0.0.x：补全期

0.0.x 是补全期。每次发版把 Rust-Qt 向“Qt 几乎零翻译损耗”推进：类名、方法名、信号槽和 QSS 行为尽量直接对应 Qt，让懂 Qt 的人几乎不用重新学 Rust-Qt。

**0.1.0 是这条线的终点**：在 0.1.0 之前，要把 Qt Widgets 的日常使用面补到几乎零翻译损耗。

## 0.1.0 之后：首位的 0 是守卫位

0.1.0 以后，第一位的 0 默认不动：

- 日常更新只动后两位：0.1.0 → 0.1.1 → 0.2.0 …
- 只有当我们开始修改 Qt 本身（例如为了 Rust 的性能、安全需要 patch Qt），或发生同等量级的基础变化，才会把第一位变成 1。

## 明确不做

- 自研 QPainter 替代渲染器：不进入当前路线图；至少在 0.1.x 之后才可能单独立项讨论。
