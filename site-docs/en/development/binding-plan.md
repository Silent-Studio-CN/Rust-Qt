# Rust-Qt Binding Plan — tiers, batches and industrial modules

> Source: [language/docs/BINDING-PLAN.en.md](https://github.com/Silent-Studio-CN/Rust-Qt/blob/main/language/docs/BINDING-PLAN.en.md)

Status: 2026-12-27 · 0.0.2 development complete (unreleased); P2 paint/events/animation done · Inspired by JQt `docs/api-tiering.md` + `docs/roadmap-v0.5.0.md`

## Phase overview (current: P2)

| Phase | Theme | Status |
|---|---|---|
| **P0** | Foundation: C++ shim, FFI, dual-platform build, Q facade + slots, theme/QSS | ✅ DONE (user-verified 2026-12-26) |
| **P1** | Common widgets, dialogs, window shell | ✅ DONE (0.0.1) |
| **P2** | Painting / events / animation | ✅ development complete (0.0.2 unreleased) |
| **P3** | Async / threads / system integration | ⬜ |
| **P4** | Industrial / add-on modules (QtNetwork, QtSql, QtSerialPort…) | ⬜ |

Cross-cutting: **rq-gen** (generator for Qt7/8/9) and **CI/packaging**; these do not get a P number.


## Scope

**In:** Qt Core, Qt Gui, Qt Widgets, and selected add-on ("industrial") modules.
**Deferred, not out:** Qt Quick / QML (separate binding model — cxx-qt/QML is the right tool); Qt3D and QtGraphs are P5 / by-demand modules, not never.

## 1. Method tiering (JQt-style L1 / L2 / L3)

| Tier | Meaning | Rust API shape |
|---|---|---|
| **L1** | 80% of apps / 80% of use | Direct methods on the Q-prefixed type, autocomplete-friendly |
| **L2** | Situational, important when needed | Small grouped accessors: `.window()`, `.style()`, `.focus()`, `.event()`, `.model()` |
| **L3** | Rare / low-level | `.native()` escape hatch (winId, nativeEvent, paintEngine, setMask, …), documented as advanced |

Naming rules (same as JQt's habit): Q-prefixed classes, Qt method names (`setObjectName`, `setWindowTitle`, `setStyleSheet`), signals `on_clicked` / `on_text_edited` / `on_toggled`, setters chainable where sensible, parent arguments implicit via layouts.

## 2. Build order: P0 → P4

### P0 — Foundation — ✅ DONE

- QApplication: `exec`, `quit`, `processEvents`, application name, style sheet, window icon, clipboard
- QObject/QWidget base: object name, property, show/hide, resize/move, fixed/min sizes, enabled, tooltip, style sheet, layout
- Layouts: QVBoxLayout, QHBoxLayout, QGridLayout, `addWidget`, `addLayout`, `addStretch`
- Core widgets: QLabel, QPushButton, QLineEdit, QPlainTextEdit, QCheckBox, QSpinBox, QComboBox, QTabWidget, QStackedWidget, QScrollArea, QFrame
- Signals: clicked, textChanged, textEdited, toggled, valueChanged, currentIndexChanged, currentTabChanged
- QTimer (single-shot), QSS
- **Status:** done; 103 public FFI wrappers + 110 facade methods; macOS arm64 and Windows x64 smoke both pass

### P1 — Everyday application — ✅ DONE (0.0.1)

- **Dialogs**: QDialog, QMessageBox, QInputDialog, QFileDialog, QColorDialog, QFontDialog
- **Window shell**: QMainWindow, QMenuBar, QMenu, QAction, QToolBar, QStatusBar, QSystemTrayIcon
- **Controls**: QRadioButton, QSlider, QProgressBar, QGroupBox, QSplitter, QDialogButtonBox, QFormLayout, QDoubleSpinBox, QDateTimeEdit, QScrollBar
- **Simple text/views**: QTextEdit, QTextBrowser, QListWidget, QTableWidget, QTreeWidget
- **Value types**: QColor, QFont, QPoint, QSize, QRect, QKeySequence
- **Small services**: QSettings, QShortcut, clipboard (complete)

### P2 — Painting, events, animation — ✅ development complete (0.0.2 unreleased)

- QPainter, QPen, QBrush, QPainterPath, QLinearGradient, QPixmap, QImage, QIcon
- Widget subclass hooks: paintEvent, mouse/key/focus/resize/wheel events, event filter
- QPropertyAnimation, QEasingCurve, QGraphicsOpacityEffect (focus underline / press feel)
- Focus policy/chains, drag & drop, QMimeData

### P3 — Async, threads, system integration — ⬜

- QThread, QThreadPool, queued signal delivery, main-thread dispatch
- QProcess, QFileSystemWatcher, QFile/QDir/QFileInfo, QStandardPaths
- QJsonDocument/QJsonObject (or serde bridge), QSaveFile
- QDateTime, QTimer (repeating)

### P4 — Industrial / add-on modules (opt-in features) — ⬜

Built as optional Cargo features; build.rs links the module only if present. These are the Qt "industrial" modules JQt calls out, plus network.

| Module | Classes | Why | Priority |
|---|---|---|---|
| QtNetwork | QNetworkAccessManager, QNetworkRequest, QNetworkReply, QSslSocket, QTcpSocket, QUdpSocket, QHostInfo | HTTP/network tools; WebTool's whole reason | 1 |
| QtSql | QSqlDatabase, QSqlQuery, QSqlRecord, QSqlError, QSqlTableModel | SQLite history, local data | 2 |
| QtSerialPort | QSerialPort, QSerialPortInfo | serial devices / hardware | 2 |
| QtPrintSupport | QPrinter, QPrintDialog, QPrintPreviewDialog | reports/printing | 3 |
| QtCharts | QChart, QChartView, QAbstractSeries | charts | 3 |
| QtSvg | QSvgRenderer, QSvgWidget | SVG icons (currently linked for icon support) | 3 |
| QtOpenGLWidgets | QOpenGLWidget | custom GPU views | 4 |
| QtBluetooth / QtWebSockets / QtMultimedia / QtWebEngine | ... | by demand | 4/later |

Qt3D (Qt3DCore/Qt3DRender/Qt3DExtras/Qt3DInput/Qt3DLogic) is a whole 3D engine stack — defer to P5. QtGraphs is Qt-Quick-based; if charts are needed first do QtCharts (QChartView works in a QWidget).

Not planned for this binding path: QML/QtQuick integration (a separate binding model).

## 3. First slices

1. **P0 — done**: dual-platform smoke + Q-prefixed facade + slots + theme
2. **P1 slice 1**: QDialog/QMessageBox/QFileDialog + QMainWindow/QMenuBar/QMenu/QAction/QToolBar/QStatusBar
3. **P1 slice 2**: QFormLayout/QSplitter/QGroupBox/QSplitter/QRadioButton/QSlider/QProgressBar + value types
4. **Cross-cutting rq-gen**: mechanical bindings generated after the facade is stable (Qt7/8/9)
5. **P4 industrial**: QtNetwork first (network tool), then QtSql, QtSerialPort

## 4. Definition of done

- macOS arm64 and Windows x64 smoke both pass for every change
- Public API has no `unsafe`; raw pointers stay inside the crate
- Qt naming first; QSS object names keep working
- Each batch gets a compile-only smoke and a runnable demo
- 191-class QtWidgets table follows JQt's model: ✅ implemented · ✍️ hand-written · 🤖 generated + hand-fixed · ⬜ not planned
