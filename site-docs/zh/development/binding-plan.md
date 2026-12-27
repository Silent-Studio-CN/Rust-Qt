# Rust-Qt 绑定规划 — 分级、批次与工业模块

> 源文件： [docs/BINDING-PLAN.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/docs/BINDING-PLAN.md)

状态：2026-12-27 · 0.0.2 开发完成（未发布）；P2 自绘/事件/动画已完成· 受 JQt `docs/api-tiering.md` + `docs/roadmap-v0.5.0.md` 启发

## 阶段总览（当前：P2）

| 阶段 | 主题 | 状态 |
|---|---|---|
| **P0** | 地基：C++ shim、FFI、双平台 build、Q facade + 槽、theme/QSS | ✅ 已完成（2026-12-26 用户验收） |
| **P1** | 常用控件、对话框、窗口壳 | ✅ 已完成（0.0.1） |
| **P2** | 绘制 / 事件 / 动画 | ✅ 开发完成（0.0.2 未发布） |
| **P3** | 异步 / 线程 / 系统集成 | ⬜ |
| **P4** | 工业 / 附加模块（QtNetwork、QtSql、QtSerialPort…） | ⬜ |

横切工作：**rq-gen**（生成器，为 Qt7/8/9 准备）与 **CI/打包**，不占 P 阶段编号。


## 范围

**在范围内：** Qt Core、Qt Gui、Qt Widgets，以及选定的附加（“工业”）模块。
**暂缓，不是不做：** Qt Quick / QML（另一套绑定模型——那是 cxx-qt/QML 的活）；Qt3D 和 QtGraphs 是 P5 / 按需模块，不是永远不做。

## 1. 方法分级（JQt 风格 L1 / L2 / L3）

| 级别 | 含义 | Rust API 形态 |
|---|---|---|
| **L1** | 80% 的应用 / 80% 的用法 | Q 前缀类型上的直接方法，补全友好 |
| **L2** | 特定场景，用到时重要 | 小分组访问器：`.window()`、`.style()`、`.focus()`、`.event()`、`.model()` |
| **L3** | 少用 / 低层 | `.native()` 逃生口（winId、nativeEvent、paintEngine、setMask…），标为高级 |

命名规则（沿用 JQt 的习惯）：Q 前缀类，Qt 方法名（`setObjectName`、`setWindowTitle`、`setStyleSheet`），信号 `on_clicked` / `on_text_edited` / `on_toggled`，合适的 setter 可链式，parent 参数通过布局隐含。

## 2. 构建顺序：P0 → P4

### P0 — 地基 — ✅ 已完成

- QApplication：`exec`、`quit`、`processEvents`、应用名、样式表、窗口图标、剪贴板
- QObject/QWidget 基础：object name、property、show/hide、resize/move、fixed/min 尺寸、enabled、tooltip、style sheet、layout
- 布局：QVBoxLayout、QHBoxLayout、QGridLayout、`addWidget`、`addLayout`、`addStretch`
- 核心控件：QLabel、QPushButton、QLineEdit、QPlainTextEdit、QCheckBox、QSpinBox、QComboBox、QTabWidget、QStackedWidget、QScrollArea、QFrame
- 信号：clicked、textChanged、textEdited、toggled、valueChanged、currentIndexChanged、currentTabChanged
- QTimer（single-shot）、QSS
- **状态：** 已完成；103 个公共 FFI wrapper + 110 个 facade 方法；macOS arm64 / Windows x64 smoke 均通过

### P1 — 日常应用 — ✅ 已完成（0.0.1）

- **对话框**：QDialog、QMessageBox、QInputDialog、QFileDialog、QColorDialog、QFontDialog
- **窗口外壳**：QMainWindow、QMenuBar、QMenu、QAction、QToolBar、QStatusBar、QSystemTrayIcon
- **控件**：QRadioButton、QSlider、QProgressBar、QGroupBox、QSplitter、QDialogButtonBox、QFormLayout、QDoubleSpinBox、QDateTimeEdit、QScrollBar
- **文本/视图**：QTextEdit、QTextBrowser、QListWidget、QTableWidget、QTreeWidget
- **值类型**：QColor、QFont、QPoint、QSize、QRect、QKeySequence
- **小服务**：QSettings、QShortcut、clipboard（补全）

### P2 — 绘制、事件、动画 — ✅ 开发完成（0.0.2 未发布）

- QPainter、QPen、QBrush、QPainterPath、QLinearGradient、QPixmap、QImage、QIcon
- Widget 子类钩子：paintEvent、mouse/key/focus/resize/wheel 事件、event filter
- QPropertyAnimation、QEasingCurve、QGraphicsOpacityEffect（focus underline / 按压手感）
- 焦点策略/焦点链、拖放、QMimeData

### P3 — 异步、线程、系统集成 — ⬜

- QThread、QThreadPool、queued signal delivery、主线程派发
- QProcess、QFileSystemWatcher、QFile/QDir/QFileInfo、QStandardPaths
- QJsonDocument/QJsonObject（或 serde bridge）、QSaveFile
- QDateTime、QTimer（重复）

### P4 — 工业 / 附加模块（可选 features） — ⬜

做成 Cargo feature；build.rs 只在模块存在时链接它。这些是 JQt 点名的 Qt “工业”模块，外加 network。

| 模块 | 类 | 理由 | 优先级 |
|---|---|---|---|
| QtNetwork | QNetworkAccessManager、QNetworkRequest、QNetworkReply、QSslSocket、QTcpSocket、QUdpSocket、QHostInfo | HTTP/网络工具；WebTool 的本业 | 1 |
| QtSql | QSqlDatabase、QSqlQuery、QSqlRecord、QSqlError、QSqlTableModel | SQLite 历史、本地数据 | 2 |
| QtSerialPort | QSerialPort、QSerialPortInfo | 串口设备 / 硬件 | 2 |
| QtPrintSupport | QPrinter、QPrintDialog、QPrintPreviewDialog | 报告/打印 | 3 |
| QtCharts | QChart、QChartView、QAbstractSeries | 图表 | 3 |
| QtSvg | QSvgRenderer、QSvgWidget | SVG 图标（现已为图标链接） | 3 |
| QtOpenGLWidgets | QOpenGLWidget | 自定义 GPU 视图 | 4 |
| QtBluetooth / QtWebSockets / QtMultimedia / QtWebEngine | ... | 按需 | 4/以后 |

Qt3D（Qt3DCore/Qt3DRender/Qt3DExtras/Qt3DInput/Qt3DLogic）是一整套 3D 引擎栈——放到 P5。QtGraphs 基于 Qt Quick；要图表优先做 QtCharts（QChartView 在 QWidget 里可用）。

本绑定路线不做的：QML/QtQuick 集成（另一套绑定模型）。

## 3. 最先做的几刀

1. **P0 — 已完成**：双平台 smoke + Q 前缀 facade + 槽 + theme
2. **P1 第 1 刀**：QDialog/QMessageBox/QFileDialog + QMainWindow/QMenuBar/QMenu/QAction/QToolBar/QStatusBar
3. **P1 第 2 刀**：QFormLayout/QSplitter/QGroupBox/QRadioButton/QSlider/QProgressBar + 值类型
4. **横切 rq-gen**：facade 稳定后生成机械绑定（Qt7/8/9）
5. **P4 工业**：QtNetwork 先（网络工具），然后 QtSql、QtSerialPort

## 4. 完成的定义

- macOS arm64 与 Windows x64 的 smoke 每次改动都要过
- 公共 API 无 `unsafe`；raw pointers 留在 crate 内
- Qt 命名优先；QSS object name 继续生效
- 每一批有 compile-only smoke + 可运行 demo
- 191 类 QtWidgets 表沿用 JQt 的模型：✅ 已实现 · ✍️ 手写 · 🤖 生成+手修 · ⬜ 未规划
