# 发布前检查清单

> 源文件： [docs/RELEASE-CHECKLIST.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/RELEASE-CHECKLIST.md)

每次 0.0.x 发布前都要完成；没完成不 tag、不 publish。

## 1. 独立 code review（至少一轮）

重点看：

- **FFI 安全边界**：裸指针 / `unsafe` 调用不能从 safe public API 直接到达（raw wrapper 必须 `pub(crate)`）
- **事件类型安全**：QEvent 向下转型前必须先按 kind 分支
- **回调生命周期**：QObject 销毁时清理 Rust 槽表（Rust 侧 `destroyed` 清理）；不再有地址复用幽灵槽
- **对象所有权**：setParent / setLayout 后句柄随父对象/控件析构；QTreeWidgetItem 用生命周期绑定 tree
- **字符串归属**：C++ `to_utf8` → `malloc`；Rust 统一 `take_string` → `rq_free`
- **输入校验**：字体点大小、空属性名、空指针；非法值不能进入 UB
- **性能**：逐帧 `draw_image(path)` 会反复读盘；改为缓存 QImage / QPixmap

记录：哪些问题真实、哪些是误报；只修真实且有价值的；在 commit message 里写明。

## 2. 构建与回归

- `cargo build --examples` 全量过
- 跑关键 examples：p2_paint、p2_anim、p2_shapes、p2_image、p2_dnd、p2_frameless、starter
- macOS / Windows 双平台；没实测的平台必须在 release notes 写明
- 平台相关：macOS 原生圆角 / OpenGL? / Windows frameless 方角可接受

- `qt-support.txt` 只能加入实际验证过的 Qt 版本；新增时在 commit/release notes 记录验证的平台

## 3. 文档站

- `mkdocs build --strict` 中英都过
- API 计数、版本号、新增 API、已知限制、官方 Qt + Rust 状态（Qt Bridge for Rust 是 Qt Quick/QML 的 Technology Preview，不是完整绑定）保持更新

## 4. 发布物

- **GitHub Release 不发 demo 二进制包**
- Release 只挂源码 zip / `.crate` / 校验和 + release notes
- crates.io 是正门；版本号按 VERSIONING.md

## 5. 法务 / 品牌

- README 注明：独立的社区项目，与 Qt Group 无隶属/背书关系
- 不使用 Qt Logo；不使用像官方产品名的叫法
- 随包分发 Qt 运行时时核对 LGPL 许可证文本、声明和可重新链接义务
