#include <QApplication>
#include <QWidget>
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QGridLayout>
#include <QLabel>
#include <QPushButton>
#include <QLineEdit>
#include <QPlainTextEdit>
#include <QTextBrowser>
#include <QTabWidget>
#include <QStackedWidget>
#include <QCheckBox>
#include <QSpinBox>
#include <QComboBox>
#include <QAbstractItemView>
#include <QScrollArea>
#include <QFrame>
#include <QScrollBar>
#include <QDialog>
#include <QMessageBox>
#include <QInputDialog>
#include <QFileDialog>
#include <QColorDialog>
#include <QMainWindow>
#include <QMenuBar>
#include <QMenu>
#include <QAction>
#include <QToolBar>
#include <QStatusBar>
#include <QKeySequence>
#include <QFont>
#include <QRadioButton>
#include <QSlider>
#include <QProgressBar>
#include <QGroupBox>
#include <QSplitter>
#include <QFormLayout>
#include <QTextEdit>
#include <QListWidget>
#include <QTableWidget>
#include <QTreeWidget>
#include <QStringList>
#include <QDateTimeEdit>
#include <QDateTime>
#include <QDialogButtonBox>
#include <QSystemTrayIcon>
#include <QIcon>
#include <QSettings>
#include <QShortcut>
#include <QFontDialog>
#include <QClipboard>
#include <QDoubleSpinBox>
#include <QPainter>
#include <QPaintEvent>
#include <QMouseEvent>
#include <QKeyEvent>
#include <QWheelEvent>
#include <QResizeEvent>
#include <QFocusEvent>
#include <QImage>
#include <QPainterPath>
#include <QLinearGradient>
#include <QGraphicsOpacityEffect>
#include <QTime>
#include <QWindow>
#include <QStyleHints>
#include <QLocale>
#include <QDragEnterEvent>
#include <QDrag>
#include <QMimeData>
#include <QTimer>
#include <QPropertyAnimation>
#include <QStyle>
#include <QAbstractButton>
#include <QSvgRenderer>
#include <QPixmap>
#include <QColor>
#include <cstdlib>
#include <cstring>
#include <cmath>

#ifdef __APPLE__
#include <objc/message.h>
#include <objc/runtime.h>
#endif

using Cb = void (*)(void*);

static double g_rq_animation_speed = 1.0;
extern "C" void rq_animation_set_speed(double speed) {
    if (!(speed > 0.0)) speed = 1.0;
    if (speed < 0.05) speed = 0.05;
    g_rq_animation_speed = speed;
}
extern "C" int rq_animation_duration_ms(int base_ms) {
    int ms = (int)std::lround((double)base_ms / g_rq_animation_speed);
    return ms < 1 ? 1 : ms;
}

class RustQComboBox : public QComboBox {
public:
    void setPopupAnimation(bool on) { m_animatePopup = on; }
    void setUseGlobalAnimation(bool on) { m_useGlobalAnimation = on; }
    void setCloseAnimation(bool on) { m_animateClose = on; }
    void hidePopup() override {
        if (m_closing) return;
        if (!m_animateClose) { QComboBox::hidePopup(); return; }
        QWidget* pop = view() ? view()->window() : nullptr;
        if (!pop || !pop->isVisible() || pop->height() <= 0) { QComboBox::hidePopup(); return; }
        QRect r = pop->geometry();
        m_closing = true;
        int dur = m_useGlobalAnimation ? rq_animation_duration_ms(200) : 200;
        auto* anim = new QPropertyAnimation(pop, "geometry", this);
        anim->setDuration(dur);
        anim->setStartValue(r);
        anim->setEndValue(QRect(r.x(), r.y(), r.width(), 0));
        anim->setEasingCurve(QEasingCurve::InOutCubic);
        connect(anim, &QPropertyAnimation::finished, this, [this]() {
            QComboBox::hidePopup();
            m_closing = false;
        });
        anim->start(QAbstractAnimation::DeleteWhenStopped);
    }
    void showPopup() override {
        QComboBox::showPopup();
        QWidget* pop = view() ? view()->window() : nullptr;
        if (!pop) return;
        if (!(pop->windowFlags() & Qt::NoDropShadowWindowHint)) {
            pop->setWindowFlag(Qt::NoDropShadowWindowHint, true);
            pop->show();
        }
        if (!m_animatePopup) return;
        int dur = m_useGlobalAnimation ? rq_animation_duration_ms(200) : 200;
        QTimer::singleShot(0, pop, [pop, dur]() {
            if (!pop->isVisible()) return;
            QRect r = pop->geometry();
            if (r.height() <= 0) return;
            pop->setGeometry(r.x(), r.y(), r.width(), 0);
            auto* anim = new QPropertyAnimation(pop, "geometry", pop);
            anim->setDuration(dur);
            anim->setStartValue(QRect(r.x(), r.y(), r.width(), 0));
            anim->setEndValue(r);
            anim->setEasingCurve(QEasingCurve::OutCubic);
            anim->start(QAbstractAnimation::DeleteWhenStopped);
        });
    }
private:
    bool m_animatePopup = false;
    bool m_useGlobalAnimation = true;
    bool m_animateClose = false;
    bool m_closing = false;
};

static inline QWidget* W(void* p) { return static_cast<QWidget*>(p); }
static inline QLayout* L(void* p) { return static_cast<QLayout*>(p); }
static inline QBoxLayout* BL(void* p) { return static_cast<QBoxLayout*>(p); }
static inline QGridLayout* GL(void* p) { return static_cast<QGridLayout*>(p); }

static char* to_utf8(const QString& s) {
    QByteArray b = s.toUtf8();
    char* out = static_cast<char*>(std::malloc(static_cast<size_t>(b.size()) + 1));
    if (out) { std::memcpy(out, b.constData(), static_cast<size_t>(b.size())); out[b.size()] = 0; }
    return out;
}
static QString from_utf8(const char* s) { return QString::fromUtf8(s ? s : ""); }


using Cb2 = void (*)(void*, void*);

// RqWidget = QWidget + a paintEvent that calls a Rust callback with a QPainter.
class RqWidget : public QWidget {
public:
    Cb2 paint_cb = nullptr;
protected:
    void paintEvent(QPaintEvent* e) override {
        if (paint_cb) {
            QPainter p(this);
            paint_cb(this, &p);
        } else {
            QWidget::paintEvent(e);
        }
    }
};

static int rq_classify_event(QEvent* e) {
    switch (e->type()) {
    case QEvent::MouseButtonPress: return 1;
    case QEvent::MouseButtonRelease: return 2;
    case QEvent::MouseMove: return 3;
    case QEvent::MouseButtonDblClick: return 4;
    case QEvent::Wheel: return 5;
    case QEvent::KeyPress: return 6;
    case QEvent::KeyRelease: return 7;
    case QEvent::FocusIn: return 8;
    case QEvent::FocusOut: return 9;
    case QEvent::Resize: return 10;
    case QEvent::Enter: return 11;
    case QEvent::Leave: return 12;
    case QEvent::DragEnter: return 13;
    case QEvent::DragMove: return 14;
    case QEvent::Drop: return 15;
    default: return 0;
    }
}

class RqEventFilter : public QObject {
public:
    RqEventFilter(QWidget* target, Cb2 cb) : QObject(target), target_(target), cb_(cb) {}
    bool eventFilter(QObject*, QEvent* e) override {
        int kind = rq_classify_event(e);
        if (kind == 0) return false;
        if (kind == 13 || kind == 14 || kind == 15) static_cast<QDropEvent*>(e)->acceptProposedAction();
        if (cb_) cb_(target_, e);
        switch (kind) {
        case 1: case 2: case 3: case 4: case 5: case 6: case 7: case 8: case 9: case 10: case 11: case 12: case 13: case 14: case 15:
            target_->update();
            break;
        default: break;
        }
        return kind >= 13 && kind <= 15;
    }
private:
    QWidget* target_;
    Cb2 cb_;
};


extern "C" {

void rq_app_init() {
    static int argc = 1;
    static char arg0[] = "webtool";
    static char* argv[] = { arg0, nullptr };
    static QApplication* app = new QApplication(argc, argv);
    Q_UNUSED(app);
}
int rq_app_exec() { return qApp ? qApp->exec() : 0; }
void rq_app_quit() { if (qApp) qApp->quit(); }
void rq_app_set_name(const char* name) { qApp->setApplicationName(from_utf8(name)); }
void rq_app_set_org(const char* name) { qApp->setOrganizationName(from_utf8(name)); }
void rq_app_set_style_sheet(const char* css) { qApp->setStyleSheet(from_utf8(css)); }
void rq_app_set_style(const char* name) { QApplication::setStyle(from_utf8(name)); }
void rq_app_set_icon(const char* path) { qApp->setWindowIcon(QIcon(from_utf8(path))); }

void rq_free(void* p) { std::free(p); }
void rq_clipboard_set_text(const char* text) { QApplication::clipboard()->setText(from_utf8(text)); }
void rq_timer_single_shot(int ms, Cb cb, void* ctx) {
    QTimer::singleShot(ms, qApp, [cb, ctx]() { if (cb) cb(ctx); });
}

void* rq_widget_new() { return new RqWidget(); }
void rq_widget_show(void* w) { W(w)->show(); }
void rq_widget_hide(void* w) { W(w)->hide(); }
void rq_widget_resize(void* w, int ww, int hh) { W(w)->resize(ww, hh); }
void rq_widget_move(void* w, int x, int y) { W(w)->move(x, y); }
void rq_widget_set_window_title(void* w, const char* t) { W(w)->setWindowTitle(from_utf8(t)); }
void rq_widget_set_object_name(void* w, const char* n) { W(w)->setObjectName(from_utf8(n)); }
void rq_widget_set_style_sheet(void* w, const char* ss) { W(w)->setStyleSheet(from_utf8(ss)); }
void rq_widget_set_enabled(void* w, int on) { W(w)->setEnabled(on != 0); }
void rq_widget_set_fixed_width(void* w, int v) { W(w)->setFixedWidth(v); }
void rq_widget_set_fixed_height(void* w, int v) { W(w)->setFixedHeight(v); }
void rq_widget_set_min_width(void* w, int v) { W(w)->setMinimumWidth(v); }
void rq_widget_set_min_height(void* w, int v) { W(w)->setMinimumHeight(v); }
void rq_widget_set_max_width(void* w, int v) { W(w)->setMaximumWidth(v); }
void rq_widget_set_property_bool(void* w, const char* name, int value) {
    if (!name) return;
    QWidget* ww = W(w);
    ww->setProperty(name, value != 0);
    ww->style()->unpolish(ww);
    ww->style()->polish(ww);
    ww->update();
}
void rq_widget_set_font(void* w, const char* family, int point_size, int bold, int italic) {
    QFont f(from_utf8(family));
    if (point_size < 1) point_size = 1;
    f.setPointSize(point_size);
    f.setBold(bold != 0);
    f.setItalic(italic != 0);
    static_cast<QWidget*>(w)->setFont(f);
}

void rq_widget_set_tooltip(void* w, const char* t) { W(w)->setToolTip(from_utf8(t)); }
void rq_widget_set_contents_margins(void* w, int l, int t, int r, int b) { W(w)->setContentsMargins(l,t,r,b); }
void rq_widget_set_layout(void* w, void* l) { W(w)->setLayout(L(l)); }

void* rq_vbox_new() { return new QVBoxLayout(); }
void* rq_hbox_new() { return new QHBoxLayout(); }
void* rq_grid_new() { return new QGridLayout(); }
void rq_layout_set_margins(void* l, int a, int b, int c, int d) { L(l)->setContentsMargins(a,b,c,d); }
void rq_layout_set_spacing(void* l, int s) { L(l)->setSpacing(s); }
void rq_layout_add_widget(void* l, void* w) { L(l)->addWidget(W(w)); }
void rq_layout_add_layout(void* l, void* sub) {
    if (QBoxLayout* b = dynamic_cast<QBoxLayout*>(L(l))) b->addLayout(L(sub));
}
void rq_layout_add_stretch(void* l) { static_cast<QBoxLayout*>(l)->addStretch(1); }
void rq_layout_add_spacing(void* l, int s) { static_cast<QBoxLayout*>(l)->addSpacing(s); }
void rq_grid_add_widget(void* l, void* w, int row, int col, int rs, int cs) { GL(l)->addWidget(W(w), row, col, rs, cs); }
void rq_grid_set_column_stretch(void* l, int col, int stretch) { GL(l)->setColumnStretch(col, stretch); }
void rq_grid_set_row_stretch(void* l, int row, int stretch) { GL(l)->setRowStretch(row, stretch); }

void* rq_label_new(const char* text) { return new QLabel(from_utf8(text)); }
void rq_label_set_text(void* w, const char* t) { static_cast<QLabel*>(w)->setText(from_utf8(t)); }
char* rq_label_text(void* w) { return to_utf8(static_cast<QLabel*>(w)->text()); }
void rq_label_set_word_wrap(void* w, int on) { static_cast<QLabel*>(w)->setWordWrap(on != 0); }
void rq_label_set_center(void* w, int on) { static_cast<QLabel*>(w)->setAlignment(on ? Qt::AlignCenter : (Qt::AlignLeft | Qt::AlignVCenter)); }
void rq_label_set_pixmap(void* w, const char* path, int ww, int hh) {
    QPixmap pm(from_utf8(path));
    if (!pm.isNull()) static_cast<QLabel*>(w)->setPixmap(pm.scaled(ww, hh, Qt::KeepAspectRatio, Qt::SmoothTransformation));
}

void* rq_button_new(const char* text) { return new QPushButton(from_utf8(text)); }
void rq_button_set_text(void* w, const char* t) { static_cast<QPushButton*>(w)->setText(from_utf8(t)); }
void rq_button_set_icon(void* w, const char* path, int size) {
    QPixmap pm(from_utf8(path));
    if (!pm.isNull()) static_cast<QPushButton*>(w)->setIcon(QIcon(pm.scaled(size, size, Qt::KeepAspectRatio, Qt::SmoothTransformation)));
}
void rq_connect_clicked(void* w, Cb cb) {
    QAbstractButton* b = static_cast<QAbstractButton*>(w);
    QObject::connect(b, &QAbstractButton::clicked, b, [w, cb](bool) { if (cb) cb(w); });
}

void* rq_lineedit_new() { return new QLineEdit(); }
void rq_lineedit_set_text(void* w, const char* t) { static_cast<QLineEdit*>(w)->setText(from_utf8(t)); }
char* rq_lineedit_text(void* w) { return to_utf8(static_cast<QLineEdit*>(w)->text()); }
void rq_lineedit_set_placeholder(void* w, const char* t) { static_cast<QLineEdit*>(w)->setPlaceholderText(from_utf8(t)); }
void rq_lineedit_select_all(void* w) { static_cast<QLineEdit*>(w)->selectAll(); }
void rq_lineedit_clear(void* w) { static_cast<QLineEdit*>(w)->clear(); }
void rq_connect_text_edited(void* w, Cb cb) {
    QLineEdit* e = static_cast<QLineEdit*>(w);
    QObject::connect(e, &QLineEdit::textEdited, e, [w, cb](const QString&) { if (cb) cb(w); });
}
void rq_connect_text_changed(void* w, Cb cb) {
    QLineEdit* e = static_cast<QLineEdit*>(w);
    QObject::connect(e, &QLineEdit::textChanged, e, [w, cb](const QString&) { if (cb) cb(w); });
}

void* rq_plaintext_new() { return new QPlainTextEdit(); }
void rq_plaintext_set_text(void* w, const char* t) { static_cast<QPlainTextEdit*>(w)->setPlainText(from_utf8(t)); }
void rq_plaintext_append(void* w, const char* t) { static_cast<QPlainTextEdit*>(w)->appendPlainText(from_utf8(t)); }
char* rq_plaintext_text(void* w) { return to_utf8(static_cast<QPlainTextEdit*>(w)->toPlainText()); }
void rq_plaintext_set_read_only(void* w, int on) { static_cast<QPlainTextEdit*>(w)->setReadOnly(on != 0); }
void rq_plaintext_set_max_block_count(void* w, int n) { static_cast<QPlainTextEdit*>(w)->setMaximumBlockCount(n); }
void rq_plaintext_scroll_bottom(void* w) { QPlainTextEdit* e = static_cast<QPlainTextEdit*>(w); e->verticalScrollBar()->setValue(e->verticalScrollBar()->maximum()); }

void* rq_checkbox_new(const char* text) { return new QCheckBox(from_utf8(text)); }
int rq_checkbox_checked(void* w) { return static_cast<QCheckBox*>(w)->isChecked() ? 1 : 0; }
void rq_checkbox_set_checked(void* w, int on) { static_cast<QCheckBox*>(w)->setChecked(on != 0); }
void rq_checkbox_set_text(void* w, const char* t) { static_cast<QCheckBox*>(w)->setText(from_utf8(t)); }
void rq_connect_toggled(void* w, Cb cb) {
    QAbstractButton* b = static_cast<QAbstractButton*>(w);
    QObject::connect(b, &QAbstractButton::toggled, b, [w, cb](bool) { if (cb) cb(w); });
}

void* rq_spin_new(int lo, int hi, int value) {
    auto* s = new QSpinBox(); s->setRange(lo, hi); s->setValue(value); return s;
}
int rq_spin_value(void* w) { return static_cast<QSpinBox*>(w)->value(); }
void rq_spin_set_value(void* w, int v) { static_cast<QSpinBox*>(w)->setValue(v); }
void rq_connect_spin_changed(void* w, Cb cb) {
    QSpinBox* s = static_cast<QSpinBox*>(w);
    QObject::connect(s, QOverload<int>::of(&QSpinBox::valueChanged), s, [w, cb](int) { if (cb) cb(w); });
}

void* rq_combo_new() { return new RustQComboBox(); }
void rq_combo_set_popup_animation(void* w, int on) { static_cast<RustQComboBox*>(w)->setPopupAnimation(on != 0); }
void rq_combo_set_use_global_animation(void* w, int on) { static_cast<RustQComboBox*>(w)->setUseGlobalAnimation(on != 0); }
void rq_combo_set_close_animation(void* w, int on) { static_cast<RustQComboBox*>(w)->setCloseAnimation(on != 0); }
void rq_combo_set_max_visible_items(void* w, int n) { static_cast<QComboBox*>(w)->setMaxVisibleItems(n); }
void rq_combo_set_scrollbar_policy(void* w, int p) {
    if (auto* v = static_cast<QComboBox*>(w)->view()) {
        Qt::ScrollBarPolicy pol = p == 1 ? Qt::ScrollBarAlwaysOff : (p == 2 ? Qt::ScrollBarAlwaysOn : Qt::ScrollBarAsNeeded);
        v->setVerticalScrollBarPolicy(pol);
    }
}
void rq_combo_set_item_hover_effect(void* w, int on) {
    QComboBox* c = static_cast<QComboBox*>(w);
    c->setProperty("itemHover", on != 0);
    if (auto* v = c->view()) { v->style()->unpolish(v); v->style()->polish(v); v->update(); }
    c->style()->unpolish(c); c->style()->polish(c); c->update();
}
void rq_combo_add_item(void* w, const char* text) { static_cast<QComboBox*>(w)->addItem(from_utf8(text)); }
void rq_combo_clear(void* w) { static_cast<QComboBox*>(w)->clear(); }
int rq_combo_count(void* w) { return static_cast<QComboBox*>(w)->count(); }
int rq_combo_index(void* w) { return static_cast<QComboBox*>(w)->currentIndex(); }
void rq_combo_set_index(void* w, int i) { static_cast<QComboBox*>(w)->setCurrentIndex(i); }
char* rq_combo_text(void* w) { return to_utf8(static_cast<QComboBox*>(w)->currentText()); }
void rq_combo_set_editable(void* w, int on) { static_cast<QComboBox*>(w)->setEditable(on != 0); }
void rq_connect_combo_changed(void* w, Cb cb) {
    QComboBox* c = static_cast<QComboBox*>(w);
    QObject::connect(c, QOverload<int>::of(&QComboBox::currentIndexChanged), c, [w, cb](int) { if (cb) cb(w); });
}

void* rq_tabwidget_new() { return new QTabWidget(); }
int rq_tabwidget_add_tab(void* w, void* page, const char* title) { return static_cast<QTabWidget*>(w)->addTab(W(page), from_utf8(title)); }
int rq_tabwidget_index(void* w) { return static_cast<QTabWidget*>(w)->currentIndex(); }
void rq_tabwidget_set_index(void* w, int i) { static_cast<QTabWidget*>(w)->setCurrentIndex(i); }
void rq_connect_tab_changed(void* w, Cb cb) {
    QTabWidget* t = static_cast<QTabWidget*>(w);
    QObject::connect(t, &QTabWidget::currentChanged, t, [w, cb](int) { if (cb) cb(w); });
}

void* rq_stacked_new() { return new QStackedWidget(); }
int rq_stacked_add(void* w, void* page) { return static_cast<QStackedWidget*>(w)->addWidget(W(page)); }
int rq_stacked_index(void* w) { return static_cast<QStackedWidget*>(w)->currentIndex(); }
void rq_stacked_set_index(void* w, int i) { static_cast<QStackedWidget*>(w)->setCurrentIndex(i); }

void* rq_scroll_new() { auto* s = new QScrollArea(); s->setFrameShape(QFrame::NoFrame); s->setWidgetResizable(true); return s; }
void rq_scroll_set_widget(void* s, void* w) { static_cast<QScrollArea*>(s)->setWidget(W(w)); }

void* rq_frame_new() { auto* f = new QFrame(); f->setFrameShape(QFrame::NoFrame); return f; }


// ---------------------------------------------------------------------------
// P1: dialogs, main window, menus, toolbar, status bar
// ---------------------------------------------------------------------------

void* rq_dialog_new() { return new QDialog(); }
int rq_dialog_exec(void* w) { return static_cast<QDialog*>(w)->exec(); }
void rq_dialog_accept(void* w) { static_cast<QDialog*>(w)->accept(); }
void rq_dialog_reject(void* w) { static_cast<QDialog*>(w)->reject(); }
void rq_dialog_set_modal(void* w, int on) { static_cast<QDialog*>(w)->setModal(on != 0); }
int rq_dialog_result(void* w) { return static_cast<QDialog*>(w)->result(); }

int rq_messagebox_information(void* parent, const char* title, const char* text) {
    return (int)QMessageBox::information(parent ? static_cast<QWidget*>(parent) : nullptr, from_utf8(title), from_utf8(text), QMessageBox::Ok);
}
int rq_messagebox_warning(void* parent, const char* title, const char* text) {
    return (int)QMessageBox::warning(parent ? static_cast<QWidget*>(parent) : nullptr, from_utf8(title), from_utf8(text), QMessageBox::Ok);
}
int rq_messagebox_critical(void* parent, const char* title, const char* text) {
    return (int)QMessageBox::critical(parent ? static_cast<QWidget*>(parent) : nullptr, from_utf8(title), from_utf8(text), QMessageBox::Ok);
}
int rq_messagebox_question(void* parent, const char* title, const char* text) {
    QMessageBox::StandardButton b = QMessageBox::question(parent ? static_cast<QWidget*>(parent) : nullptr,
        from_utf8(title), from_utf8(text), QMessageBox::Yes | QMessageBox::No, QMessageBox::Yes);
    return b == QMessageBox::Yes ? 1 : 0;
}

char* rq_input_dialog_get_text(void* parent, const char* title, const char* label, const char* initial) {
    bool ok = false;
    QString s = QInputDialog::getText(parent ? static_cast<QWidget*>(parent) : nullptr,
        from_utf8(title), from_utf8(label), QLineEdit::Normal, from_utf8(initial), &ok);
    return ok ? to_utf8(s) : nullptr;
}

char* rq_file_dialog_get_open_file(void* parent, const char* caption, const char* dir, const char* filter) {
    QString f = QFileDialog::getOpenFileName(parent ? static_cast<QWidget*>(parent) : nullptr,
        from_utf8(caption), from_utf8(dir), from_utf8(filter));
    return f.isEmpty() ? nullptr : to_utf8(f);
}
char* rq_file_dialog_get_save_file(void* parent, const char* caption, const char* dir, const char* filter) {
    QString f = QFileDialog::getSaveFileName(parent ? static_cast<QWidget*>(parent) : nullptr,
        from_utf8(caption), from_utf8(dir), from_utf8(filter));
    return f.isEmpty() ? nullptr : to_utf8(f);
}
char* rq_file_dialog_get_directory(void* parent, const char* caption, const char* dir) {
    QString f = QFileDialog::getExistingDirectory(parent ? static_cast<QWidget*>(parent) : nullptr,
        from_utf8(caption), from_utf8(dir), QFileDialog::ShowDirsOnly);
    return f.isEmpty() ? nullptr : to_utf8(f);
}
char* rq_color_dialog_get_color(void* parent, const char* title, const char* initial) {
    QColor init = QColor(from_utf8(initial));
    if (!init.isValid()) init = QColor(Qt::white);
    QColor c = QColorDialog::getColor(init, parent ? static_cast<QWidget*>(parent) : nullptr, from_utf8(title));
    return c.isValid() ? to_utf8(c.name(QColor::HexRgb)) : nullptr;
}

void* rq_mainwindow_new() { return new QMainWindow(); }
void rq_mainwindow_set_central(void* w, void* c) { static_cast<QMainWindow*>(w)->setCentralWidget(W(c)); }
void rq_mainwindow_set_menubar(void* w, void* mb) { static_cast<QMainWindow*>(w)->setMenuBar(static_cast<QMenuBar*>(mb)); }
void rq_mainwindow_set_statusbar(void* w, void* sb) { static_cast<QMainWindow*>(w)->setStatusBar(static_cast<QStatusBar*>(sb)); }
void rq_mainwindow_add_toolbar(void* w, void* tb) { static_cast<QMainWindow*>(w)->addToolBar(static_cast<QToolBar*>(tb)); }

void* rq_menubar_new() { return new QMenuBar(); }
void* rq_menubar_add_menu(void* mb, const char* title) { return static_cast<QMenuBar*>(mb)->addMenu(from_utf8(title)); }
void* rq_menu_new(const char* title) { return new QMenu(from_utf8(title)); }
void* rq_menu_add_action(void* m, const char* text) { return static_cast<QMenu*>(m)->addAction(from_utf8(text)); }
void rq_menu_add_separator(void* m) { static_cast<QMenu*>(m)->addSeparator(); }

void* rq_action_new(const char* text, void* parent) { return new QAction(from_utf8(text), parent ? static_cast<QObject*>(parent) : nullptr); }
void rq_action_set_text(void* a, const char* text) { static_cast<QAction*>(a)->setText(from_utf8(text)); }
void rq_action_set_shortcut(void* a, const char* key) { static_cast<QAction*>(a)->setShortcut(QKeySequence(from_utf8(key))); }
void rq_action_set_checkable(void* a, int on) { static_cast<QAction*>(a)->setCheckable(on != 0); }
void rq_action_set_checked(void* a, int on) { static_cast<QAction*>(a)->setChecked(on != 0); }
int rq_action_is_checked(void* a) { return static_cast<QAction*>(a)->isChecked() ? 1 : 0; }
void rq_connect_action_triggered(void* a, Cb cb) {
    QAction* act = static_cast<QAction*>(a);
    QObject::connect(act, &QAction::triggered, act, [a, cb](bool) { if (cb) cb(a); });
}

void* rq_toolbar_new(const char* title) { return new QToolBar(from_utf8(title)); }
void rq_toolbar_add_action(void* tb, void* a) { static_cast<QToolBar*>(tb)->addAction(static_cast<QAction*>(a)); }
void rq_toolbar_add_separator(void* tb) { static_cast<QToolBar*>(tb)->addSeparator(); }
void* rq_statusbar_new() { return new QStatusBar(); }
void rq_statusbar_show_message(void* sb, const char* text, int timeout) { static_cast<QStatusBar*>(sb)->showMessage(from_utf8(text), timeout); }

// ---------------------------------------------------------------------------
// P1-2: value controls (radio, slider, progress, group box, splitter, form)
// ---------------------------------------------------------------------------

void* rq_radiobutton_new(const char* text) { return new QRadioButton(from_utf8(text)); }
int rq_radiobutton_checked(void* w) { return static_cast<QRadioButton*>(w)->isChecked() ? 1 : 0; }
void rq_radiobutton_set_checked(void* w, int on) { static_cast<QRadioButton*>(w)->setChecked(on != 0); }
void rq_radiobutton_set_text(void* w, const char* t) { static_cast<QRadioButton*>(w)->setText(from_utf8(t)); }
void rq_connect_radiobutton_toggled(void* w, Cb cb) {
    QRadioButton* b = static_cast<QRadioButton*>(w);
    QObject::connect(b, &QRadioButton::toggled, b, [w, cb](bool) { if (cb) cb(w); });
}

void* rq_slider_new() { return new QSlider(Qt::Horizontal); }
void rq_slider_set_range(void* w, int lo, int hi) { static_cast<QSlider*>(w)->setRange(lo, hi); }
void rq_slider_set_value(void* w, int v) { static_cast<QSlider*>(w)->setValue(v); }
int rq_slider_value(void* w) { return static_cast<QSlider*>(w)->value(); }
void rq_connect_slider_changed(void* w, Cb cb) {
    QSlider* s = static_cast<QSlider*>(w);
    QObject::connect(s, &QSlider::valueChanged, s, [w, cb](int) { if (cb) cb(w); });
}

void* rq_progress_new() { return new QProgressBar(); }
void rq_progress_set_range(void* w, int lo, int hi) { static_cast<QProgressBar*>(w)->setRange(lo, hi); }
void rq_progress_set_value(void* w, int v) { static_cast<QProgressBar*>(w)->setValue(v); }
int rq_progress_value(void* w) { return static_cast<QProgressBar*>(w)->value(); }
void rq_progress_set_text_visible(void* w, int on) { static_cast<QProgressBar*>(w)->setTextVisible(on != 0); }

void* rq_groupbox_new(const char* title) { return new QGroupBox(from_utf8(title)); }
void rq_groupbox_set_title(void* w, const char* t) { static_cast<QGroupBox*>(w)->setTitle(from_utf8(t)); }
void rq_groupbox_set_checkable(void* w, int on) { static_cast<QGroupBox*>(w)->setCheckable(on != 0); }

void* rq_splitter_new() { return new QSplitter(Qt::Horizontal); }
void rq_splitter_set_orientation(void* w, int horizontal) { static_cast<QSplitter*>(w)->setOrientation(horizontal ? Qt::Horizontal : Qt::Vertical); }
void rq_splitter_add_widget(void* w, void* c) { static_cast<QSplitter*>(w)->addWidget(W(c)); }
void rq_splitter_set_sizes(void* w, const int* sizes, int n) {
    QList<int> list; for (int i = 0; i < n; ++i) list.append(sizes[i]);
    static_cast<QSplitter*>(w)->setSizes(list);
}
void rq_splitter_set_stretch(void* w, int index, int stretch) { static_cast<QSplitter*>(w)->setStretchFactor(index, stretch); }

void* rq_formlayout_new() { return new QFormLayout(); }
void rq_formlayout_add_row(void* l, const char* label, void* field) { static_cast<QFormLayout*>(l)->addRow(from_utf8(label), W(field)); }

void* rq_doublespin_new(double lo, double hi, double val) {
    QDoubleSpinBox* s = new QDoubleSpinBox(); s->setRange(lo, hi); s->setValue(val); return s;
}
void rq_doublespin_set_range(void* w, double lo, double hi) { static_cast<QDoubleSpinBox*>(w)->setRange(lo, hi); }
void rq_doublespin_set_value(void* w, double v) { static_cast<QDoubleSpinBox*>(w)->setValue(v); }
double rq_doublespin_value(void* w) { return static_cast<QDoubleSpinBox*>(w)->value(); }
void rq_doublespin_set_decimals(void* w, int n) { static_cast<QDoubleSpinBox*>(w)->setDecimals(n); }
void rq_connect_doublespin_changed(void* w, Cb cb) {
    QDoubleSpinBox* s = static_cast<QDoubleSpinBox*>(w);
    QObject::connect(s, qOverload<double>(&QDoubleSpinBox::valueChanged), s, [w, cb](double) { if (cb) cb(w); });
}

// ---------------------------------------------------------------------------
// P1-3: text and item views
// ---------------------------------------------------------------------------

void* rq_textedit_new() { return new QTextEdit(); }
char* rq_textedit_to_plain_text(void* w) { return to_utf8(static_cast<QTextEdit*>(w)->toPlainText()); }
void rq_textedit_set_plain_text(void* w, const char* t) { static_cast<QTextEdit*>(w)->setPlainText(from_utf8(t)); }
char* rq_textedit_to_html(void* w) { return to_utf8(static_cast<QTextEdit*>(w)->toHtml()); }
void rq_textedit_set_html(void* w, const char* t) { static_cast<QTextEdit*>(w)->setHtml(from_utf8(t)); }
void rq_textedit_append(void* w, const char* t) { static_cast<QTextEdit*>(w)->append(from_utf8(t)); }
void rq_textedit_set_read_only(void* w, int on) { static_cast<QTextEdit*>(w)->setReadOnly(on != 0); }
void rq_textedit_set_placeholder_text(void* w, const char* t) { static_cast<QTextEdit*>(w)->setPlaceholderText(from_utf8(t)); }
void rq_connect_textedit_changed(void* w, Cb cb) {
    QTextEdit* e = static_cast<QTextEdit*>(w);
    QObject::connect(e, &QTextEdit::textChanged, e, [w, cb]() { if (cb) cb(w); });
}

void* rq_textbrowser_new() { return new QTextBrowser(); }
void rq_textbrowser_set_open_external_links(void* w, int on) { static_cast<QTextBrowser*>(w)->setOpenExternalLinks(on != 0); }
void rq_textbrowser_set_open_links(void* w, int on) { static_cast<QTextBrowser*>(w)->setOpenLinks(on != 0); }

void* rq_listwidget_new() { return new QListWidget(); }
void rq_listwidget_add_item(void* w, const char* t) { static_cast<QListWidget*>(w)->addItem(from_utf8(t)); }
void rq_listwidget_clear(void* w) { static_cast<QListWidget*>(w)->clear(); }
int rq_listwidget_count(void* w) { return static_cast<QListWidget*>(w)->count(); }
int rq_listwidget_current_row(void* w) { return static_cast<QListWidget*>(w)->currentRow(); }
void rq_listwidget_set_current_row(void* w, int row) { static_cast<QListWidget*>(w)->setCurrentRow(row); }
char* rq_listwidget_item_text(void* w, int row) {
    QListWidgetItem* it = static_cast<QListWidget*>(w)->item(row);
    return it ? to_utf8(it->text()) : to_utf8(QString());
}
char* rq_listwidget_current_text(void* w) {
    QListWidgetItem* it = static_cast<QListWidget*>(w)->currentItem();
    return it ? to_utf8(it->text()) : to_utf8(QString());
}
void rq_listwidget_set_item_text(void* w, int row, const char* t) {
    QListWidgetItem* it = static_cast<QListWidget*>(w)->item(row);
    if (it) it->setText(from_utf8(t));
}
void rq_connect_listwidget_row_changed(void* w, Cb cb) {
    QListWidget* l = static_cast<QListWidget*>(w);
    QObject::connect(l, &QListWidget::currentRowChanged, l, [w, cb](int) { if (cb) cb(w); });
}

void* rq_tablewidget_new(int rows, int cols) { return new QTableWidget(rows, cols); }
int rq_tablewidget_row_count(void* w) { return static_cast<QTableWidget*>(w)->rowCount(); }
int rq_tablewidget_col_count(void* w) { return static_cast<QTableWidget*>(w)->columnCount(); }
void rq_tablewidget_set_headers(void* w, const char* const* labels, int n) {
    QStringList list; for (int i = 0; i < n; ++i) list << from_utf8(labels[i]);
    static_cast<QTableWidget*>(w)->setHorizontalHeaderLabels(list);
}
void rq_tablewidget_set_item(void* w, int r, int c, const char* t) {
    static_cast<QTableWidget*>(w)->setItem(r, c, new QTableWidgetItem(from_utf8(t)));
}
char* rq_tablewidget_item_text(void* w, int r, int c) {
    QTableWidgetItem* it = static_cast<QTableWidget*>(w)->item(r, c);
    return it ? to_utf8(it->text()) : to_utf8(QString());
}
void rq_tablewidget_set_current_cell(void* w, int r, int c) { static_cast<QTableWidget*>(w)->setCurrentCell(r, c); }
int rq_tablewidget_current_row(void* w) { return static_cast<QTableWidget*>(w)->currentRow(); }
int rq_tablewidget_current_col(void* w) { return static_cast<QTableWidget*>(w)->currentColumn(); }
void rq_tablewidget_clear(void* w) { static_cast<QTableWidget*>(w)->clearContents(); }
void rq_connect_tablewidget_cell_clicked(void* w, Cb cb) {
    QTableWidget* t = static_cast<QTableWidget*>(w);
    QObject::connect(t, &QTableWidget::cellClicked, t, [w, cb](int, int) { if (cb) cb(w); });
}

void* rq_treewidget_new() { return new QTreeWidget(); }
void rq_treewidget_set_headers(void* w, const char* const* labels, int n) {
    QStringList list; for (int i = 0; i < n; ++i) list << from_utf8(labels[i]);
    static_cast<QTreeWidget*>(w)->setHeaderLabels(list);
}
void* rq_treewidget_add_top_item(void* w, const char* text) {
    QStringList list; list << from_utf8(text);
    return new QTreeWidgetItem(static_cast<QTreeWidget*>(w), list);
}
void* rq_treewidget_add_child_item(void* parent, const char* text) {
    QStringList list; list << from_utf8(text);
    return new QTreeWidgetItem(static_cast<QTreeWidgetItem*>(parent), list);
}
void rq_treewidget_item_set_text(void* item, int col, const char* text) {
    static_cast<QTreeWidgetItem*>(item)->setText(col, from_utf8(text));
}
char* rq_treewidget_item_text(void* item, int col) {
    return to_utf8(static_cast<QTreeWidgetItem*>(item)->text(col));
}
void rq_treewidget_expand_all(void* w) { static_cast<QTreeWidget*>(w)->expandAll(); }
void rq_treewidget_clear(void* w) { static_cast<QTreeWidget*>(w)->clear(); }
int rq_treewidget_top_count(void* w) { return static_cast<QTreeWidget*>(w)->topLevelItemCount(); }
void* rq_treewidget_top_item(void* w, int i) { return static_cast<QTreeWidget*>(w)->topLevelItem(i); }

// ---------------------------------------------------------------------------
// P1-4: scroll bar, datetime, dialog buttons, tray, settings, shortcut, font dialog
// ---------------------------------------------------------------------------

void* rq_scrollbar_new(int horizontal) { return new QScrollBar(horizontal ? Qt::Horizontal : Qt::Vertical); }
void rq_scrollbar_set_range(void* w, int lo, int hi) { static_cast<QScrollBar*>(w)->setRange(lo, hi); }
void rq_scrollbar_set_value(void* w, int v) { static_cast<QScrollBar*>(w)->setValue(v); }
int rq_scrollbar_value(void* w) { return static_cast<QScrollBar*>(w)->value(); }
void rq_connect_scrollbar_changed(void* w, Cb cb) {
    QScrollBar* s = static_cast<QScrollBar*>(w);
    QObject::connect(s, &QScrollBar::valueChanged, s, [w, cb](int) { if (cb) cb(w); });
}

void* rq_datetimeedit_new() { return new QDateTimeEdit(QDateTime::currentDateTime()); }
void rq_datetimeedit_set_display_format(void* w, const char* fmt) { static_cast<QDateTimeEdit*>(w)->setDisplayFormat(from_utf8(fmt)); }
char* rq_datetimeedit_datetime_iso(void* w) { return to_utf8(static_cast<QDateTimeEdit*>(w)->dateTime().toString(Qt::ISODate)); }
void rq_datetimeedit_set_datetime_iso(void* w, const char* iso) {
    QDateTime d = QDateTime::fromString(from_utf8(iso), Qt::ISODate);
    if (d.isValid()) static_cast<QDateTimeEdit*>(w)->setDateTime(d);
}
void rq_datetimeedit_set_calendar_popup(void* w, int on) { static_cast<QDateTimeEdit*>(w)->setCalendarPopup(on != 0); }
void rq_connect_datetimeedit_changed(void* w, Cb cb) {
    QDateTimeEdit* d = static_cast<QDateTimeEdit*>(w);
    QObject::connect(d, &QDateTimeEdit::dateTimeChanged, d, [w, cb](const QDateTime&) { if (cb) cb(w); });
}

void* rq_dialogbuttonbox_new() { return new QDialogButtonBox(); }
void* rq_dialogbuttonbox_add_button(void* w, const char* text, int role) {
    return static_cast<QDialogButtonBox*>(w)->addButton(from_utf8(text), static_cast<QDialogButtonBox::ButtonRole>(role));
}
void rq_connect_dialogbuttonbox_accepted(void* w, Cb cb) {
    QDialogButtonBox* b = static_cast<QDialogButtonBox*>(w);
    QObject::connect(b, &QDialogButtonBox::accepted, b, [w, cb]() { if (cb) cb(w); });
}
void rq_connect_dialogbuttonbox_rejected(void* w, Cb cb) {
    QDialogButtonBox* b = static_cast<QDialogButtonBox*>(w);
    QObject::connect(b, &QDialogButtonBox::rejected, b, [w, cb]() { if (cb) cb(w); });
}

void* rq_systemtray_new(const char* icon_path) { return new QSystemTrayIcon(QIcon(from_utf8(icon_path))); }
void rq_systemtray_set_icon(void* w, const char* icon_path) { static_cast<QSystemTrayIcon*>(w)->setIcon(QIcon(from_utf8(icon_path))); }
void rq_systemtray_set_tooltip(void* w, const char* t) { static_cast<QSystemTrayIcon*>(w)->setToolTip(from_utf8(t)); }
void rq_systemtray_show(void* w) { static_cast<QSystemTrayIcon*>(w)->show(); }
void rq_systemtray_hide(void* w) { static_cast<QSystemTrayIcon*>(w)->hide(); }
int rq_systemtray_is_visible(void* w) { return static_cast<QSystemTrayIcon*>(w)->isVisible() ? 1 : 0; }
void rq_systemtray_show_message(void* w, const char* title, const char* msg, int ms) {
    static_cast<QSystemTrayIcon*>(w)->showMessage(from_utf8(title), from_utf8(msg), QSystemTrayIcon::Information, ms);
}
void rq_systemtray_set_context_menu(void* w, void* menu) { static_cast<QSystemTrayIcon*>(w)->setContextMenu(static_cast<QMenu*>(menu)); }
int rq_systemtray_is_available() { return QSystemTrayIcon::isSystemTrayAvailable() ? 1 : 0; }
void rq_connect_systemtray_activated(void* w, Cb cb) {
    QSystemTrayIcon* t = static_cast<QSystemTrayIcon*>(w);
    QObject::connect(t, &QSystemTrayIcon::activated, t, [w, cb](QSystemTrayIcon::ActivationReason) { if (cb) cb(w); });
}

void* rq_settings_new(const char* org, const char* app) { return new QSettings(from_utf8(org), from_utf8(app)); }
void rq_settings_set_string(void* w, const char* key, const char* val) { static_cast<QSettings*>(w)->setValue(from_utf8(key), from_utf8(val)); }
char* rq_settings_get_string(void* w, const char* key) {
    QVariant v = static_cast<QSettings*>(w)->value(from_utf8(key));
    return v.isValid() ? to_utf8(v.toString()) : nullptr;
}
void rq_settings_set_int(void* w, const char* key, int val) { static_cast<QSettings*>(w)->setValue(from_utf8(key), val); }
int rq_settings_get_int(void* w, const char* key, int def) { return static_cast<QSettings*>(w)->value(from_utf8(key), def).toInt(); }
void rq_settings_set_bool(void* w, const char* key, int val) { static_cast<QSettings*>(w)->setValue(from_utf8(key), val != 0); }
int rq_settings_get_bool(void* w, const char* key, int def) { return static_cast<QSettings*>(w)->value(from_utf8(key), def != 0).toBool() ? 1 : 0; }
int rq_settings_contains(void* w, const char* key) { return static_cast<QSettings*>(w)->contains(from_utf8(key)) ? 1 : 0; }
void rq_settings_remove(void* w, const char* key) { static_cast<QSettings*>(w)->remove(from_utf8(key)); }
void rq_settings_sync(void* w) { static_cast<QSettings*>(w)->sync(); }

void* rq_shortcut_new(void* parent, const char* key) {
    return new QShortcut(QKeySequence(from_utf8(key)), static_cast<QObject*>(W(parent)));
}
void rq_shortcut_set_enabled(void* s, int on) { static_cast<QShortcut*>(s)->setEnabled(on != 0); }
void rq_connect_shortcut_activated(void* s, Cb cb) {
    QShortcut* sc = static_cast<QShortcut*>(s);
    QObject::connect(sc, &QShortcut::activated, sc, [s, cb]() { if (cb) cb(s); });
}

int rq_font_dialog_get_font(void* parent, const char* title, const char* init_family, int init_pt, int init_bold, int init_italic, char** out_family, int* out_pt, int* out_bold, int* out_italic) {
    QFont init(from_utf8(init_family));
    if (init_pt < 1) init_pt = 1;
    init.setPointSize(init_pt); init.setBold(init_bold != 0); init.setItalic(init_italic != 0);
    bool ok = false;
    QFont f = QFontDialog::getFont(&ok, init, parent ? static_cast<QWidget*>(parent) : nullptr, from_utf8(title));
    if (!ok) return 0;
    *out_family = to_utf8(f.family()); *out_pt = f.pointSize();
    *out_bold = f.bold() ? 1 : 0; *out_italic = f.italic() ? 1 : 0;
    return 1;
}

char* rq_clipboard_get_text() { return to_utf8(QApplication::clipboard()->text()); }
void rq_clipboard_clear() { QApplication::clipboard()->clear(); }
int rq_clipboard_has_text() { return QApplication::clipboard()->text().isEmpty() ? 0 : 1; }

// ---------------------------------------------------------------------------
// P2-1: custom paint + event hooks
// ---------------------------------------------------------------------------

void rq_widget_update(void* w) { W(w)->update(); }
void rq_widget_set_parent(void* w, void* p) { W(w)->setParent(W(p)); }
void rq_widget_set_mouse_tracking(void* w, int on) { W(w)->setMouseTracking(on != 0); }
int rq_widget_set_paint_hook(void* w, Cb2 cb) {
    RqWidget* rw = dynamic_cast<RqWidget*>(W(w));
    if (!rw) return 0;
    rw->paint_cb = cb;
    rw->update();
    return 1;
}
void rq_widget_install_event_hook(void* w, Cb2 cb) {
    RqEventFilter* f = new RqEventFilter(W(w), cb);
    W(w)->installEventFilter(f);
}

int rq_event_kind(void* ev) { return rq_classify_event(static_cast<QEvent*>(ev)); }
double rq_mouse_event_x(void* ev) { return static_cast<QMouseEvent*>(ev)->position().x(); }
double rq_mouse_event_y(void* ev) { return static_cast<QMouseEvent*>(ev)->position().y(); }
double rq_mouse_event_global_x(void* ev) { return static_cast<QMouseEvent*>(ev)->globalPosition().x(); }
double rq_mouse_event_global_y(void* ev) { return static_cast<QMouseEvent*>(ev)->globalPosition().y(); }
int rq_mouse_event_button(void* ev) { return (int)static_cast<QMouseEvent*>(ev)->button(); }
int rq_mouse_event_buttons(void* ev) { return (int)static_cast<QMouseEvent*>(ev)->buttons(); }
int rq_event_modifiers(void* ev) { return (int)static_cast<QInputEvent*>(ev)->modifiers(); }
int rq_wheel_event_delta(void* ev) { return static_cast<QWheelEvent*>(ev)->angleDelta().y(); }
double rq_wheel_event_x(void* ev) { return static_cast<QWheelEvent*>(ev)->position().x(); }
double rq_wheel_event_y(void* ev) { return static_cast<QWheelEvent*>(ev)->position().y(); }
int rq_key_event_key(void* ev) { return static_cast<QKeyEvent*>(ev)->key(); }
char* rq_key_event_text(void* ev) { return to_utf8(static_cast<QKeyEvent*>(ev)->text()); }
int rq_key_event_autorepeat(void* ev) { return static_cast<QKeyEvent*>(ev)->isAutoRepeat() ? 1 : 0; }
int rq_resize_event_width(void* ev) { return static_cast<QResizeEvent*>(ev)->size().width(); }
int rq_resize_event_height(void* ev) { return static_cast<QResizeEvent*>(ev)->size().height(); }

void rq_painter_set_antialiasing(void* p, int on) { static_cast<QPainter*>(p)->setRenderHint(QPainter::Antialiasing, on != 0); }
void rq_painter_save(void* p) { static_cast<QPainter*>(p)->save(); }
void rq_painter_restore(void* p) { static_cast<QPainter*>(p)->restore(); }
void rq_painter_set_pen_rgba(void* p, unsigned int rgba, double width) {
    QPen pen(QColor::fromRgba((QRgb)rgba)); pen.setWidthF(width); static_cast<QPainter*>(p)->setPen(pen);
}
void rq_painter_set_brush_rgba(void* p, unsigned int rgba) { static_cast<QPainter*>(p)->setBrush(QBrush(QColor::fromRgba((QRgb)rgba))); }
void rq_painter_set_no_pen(void* p) { static_cast<QPainter*>(p)->setPen(Qt::NoPen); }
void rq_painter_set_no_brush(void* p) { static_cast<QPainter*>(p)->setBrush(Qt::NoBrush); }
void rq_painter_draw_line(void* p, double x1, double y1, double x2, double y2) { static_cast<QPainter*>(p)->drawLine(QPointF(x1,y1), QPointF(x2,y2)); }
void rq_painter_draw_rect(void* p, double x, double y, double w, double h) { static_cast<QPainter*>(p)->drawRect(QRectF(x,y,w,h)); }
void rq_painter_draw_rounded_rect(void* p, double x, double y, double w, double h, double rx, double ry) { static_cast<QPainter*>(p)->drawRoundedRect(QRectF(x,y,w,h), rx, ry); }
void rq_painter_draw_ellipse(void* p, double x, double y, double w, double h) { static_cast<QPainter*>(p)->drawEllipse(QRectF(x,y,w,h)); }
void rq_painter_draw_text(void* p, double x, double y, const char* t) { static_cast<QPainter*>(p)->drawText(QPointF(x,y), from_utf8(t)); }
void rq_painter_draw_text_center(void* p, double x, double y, double w, double h, const char* t) { static_cast<QPainter*>(p)->drawText(QRectF(x,y,w,h), Qt::AlignCenter, from_utf8(t)); }
void rq_painter_draw_image(void* p, const char* path, double x, double y, double w, double h) {
    QImage img(from_utf8(path)); if (!img.isNull()) static_cast<QPainter*>(p)->drawImage(QRectF(x,y,w,h), img);
}
void rq_painter_set_opacity(void* p, double o) { static_cast<QPainter*>(p)->setOpacity(o); }

// ---------------------------------------------------------------------------
// P2-2: QPropertyAnimation
// ---------------------------------------------------------------------------

void* rq_property_animation_new(void* target, const char* prop) {
    QWidget* w = W(target);
    return new QPropertyAnimation(w, QByteArray(prop ? prop : ""), w);
}
void rq_property_animation_set_duration(void* a, int ms) { static_cast<QPropertyAnimation*>(a)->setDuration(rq_animation_duration_ms(ms)); }
void rq_property_animation_set_easing(void* a, int e) { static_cast<QPropertyAnimation*>(a)->setEasingCurve(static_cast<QEasingCurve::Type>(e)); }
void rq_property_animation_set_start_geometry(void* a, int x, int y, int w, int h) { static_cast<QPropertyAnimation*>(a)->setStartValue(QRect(x,y,w,h)); }
void rq_property_animation_set_end_geometry(void* a, int x, int y, int w, int h) { static_cast<QPropertyAnimation*>(a)->setEndValue(QRect(x,y,w,h)); }
void rq_property_animation_set_start_double(void* a, double v) { static_cast<QPropertyAnimation*>(a)->setStartValue(v); }
void rq_property_animation_set_end_double(void* a, double v) { static_cast<QPropertyAnimation*>(a)->setEndValue(v); }
void rq_property_animation_start(void* a) { static_cast<QPropertyAnimation*>(a)->start(); }
void rq_property_animation_stop(void* a) { static_cast<QPropertyAnimation*>(a)->stop(); }
void rq_property_animation_set_loop_count(void* a, int n) { static_cast<QPropertyAnimation*>(a)->setLoopCount(n); }
void rq_connect_property_animation_finished(void* a, Cb cb) {
    QPropertyAnimation* an = static_cast<QPropertyAnimation*>(a);
    QObject::connect(an, &QPropertyAnimation::finished, an, [a, cb]() { if (cb) cb(a); });
}

// ---------------------------------------------------------------------------
// P2-3: QPainterPath, QLinearGradient, focus policy, opacity effect
// ---------------------------------------------------------------------------

void* rq_path_new() { return new QPainterPath(); }
void rq_path_delete(void* p) { delete static_cast<QPainterPath*>(p); }
void rq_path_move_to(void* p, double x, double y) { static_cast<QPainterPath*>(p)->moveTo(x, y); }
void rq_path_line_to(void* p, double x, double y) { static_cast<QPainterPath*>(p)->lineTo(x, y); }
void rq_path_quad_to(void* p, double cx, double cy, double x, double y) { static_cast<QPainterPath*>(p)->quadTo(cx, cy, x, y); }
void rq_path_cubic_to(void* p, double c1x, double c1y, double c2x, double c2y, double x, double y) { static_cast<QPainterPath*>(p)->cubicTo(c1x, c1y, c2x, c2y, x, y); }
void rq_path_close(void* p) { static_cast<QPainterPath*>(p)->closeSubpath(); }
void rq_path_add_rect(void* p, double x, double y, double w, double h) { static_cast<QPainterPath*>(p)->addRect(QRectF(x,y,w,h)); }
void rq_path_add_rounded_rect(void* p, double x, double y, double w, double h, double rx, double ry) { static_cast<QPainterPath*>(p)->addRoundedRect(QRectF(x,y,w,h), rx, ry); }
void rq_path_add_ellipse(void* p, double x, double y, double w, double h) { static_cast<QPainterPath*>(p)->addEllipse(QRectF(x,y,w,h)); }

void* rq_linear_gradient_new(double x1, double y1, double x2, double y2) { return new QLinearGradient(x1, y1, x2, y2); }
void rq_linear_gradient_set_color_at(void* g, double pos, unsigned int rgba) { static_cast<QLinearGradient*>(g)->setColorAt(pos, QColor::fromRgba((QRgb)rgba)); }
void rq_linear_gradient_delete(void* g) { delete static_cast<QLinearGradient*>(g); }

void rq_painter_set_brush_gradient(void* p, void* g) { static_cast<QPainter*>(p)->setBrush(QBrush(*static_cast<QLinearGradient*>(g))); }
void rq_painter_draw_path(void* p, void* path) { static_cast<QPainter*>(p)->drawPath(*static_cast<QPainterPath*>(path)); }
void rq_painter_fill_path(void* p, void* path) { QPainter* pt = static_cast<QPainter*>(p); pt->fillPath(*static_cast<QPainterPath*>(path), pt->brush()); }

void rq_widget_set_focus_policy(void* w, int p) { W(w)->setFocusPolicy(static_cast<Qt::FocusPolicy>(p)); }
void rq_widget_set_focus(void* w) { W(w)->setFocus(); }
int rq_widget_has_focus(void* w) { return W(w)->hasFocus() ? 1 : 0; }
void rq_widget_set_opacity_effect(void* w, double o) {
    QGraphicsOpacityEffect* e = new QGraphicsOpacityEffect(W(w));
    e->setOpacity(o);
    W(w)->setGraphicsEffect(e);
}
void rq_widget_clear_opacity_effect(void* w) { W(w)->setGraphicsEffect(nullptr); }

// ---------------------------------------------------------------------------
// P2-4: QImage / QPixmap / QIcon objects
// ---------------------------------------------------------------------------

void* rq_image_from_file(const char* path) { QImage* i = new QImage(from_utf8(path)); if (i->isNull()) { delete i; return nullptr; } return i; }
void* rq_image_new(int w, int h) { return new QImage(w, h, QImage::Format_ARGB32_Premultiplied); }
void rq_image_delete(void* i) { delete static_cast<QImage*>(i); }
int rq_image_width(void* i) { return static_cast<QImage*>(i)->width(); }
int rq_image_height(void* i) { return static_cast<QImage*>(i)->height(); }
int rq_image_is_null(void* i) { return static_cast<QImage*>(i)->isNull() ? 1 : 0; }
void rq_image_fill(void* i, unsigned int rgba) { static_cast<QImage*>(i)->fill(QColor::fromRgba((QRgb)rgba)); }
void* rq_image_scaled(void* i, int w, int h, int smooth) { Qt::TransformationMode m = smooth ? Qt::SmoothTransformation : Qt::FastTransformation; return new QImage(static_cast<QImage*>(i)->scaled(w, h, Qt::IgnoreAspectRatio, m)); }
int rq_image_save(void* i, const char* path) { return static_cast<QImage*>(i)->save(from_utf8(path)) ? 1 : 0; }

void* rq_pixmap_from_file(const char* path) { QPixmap* p = new QPixmap(from_utf8(path)); if (p->isNull()) { delete p; return nullptr; } return p; }
void* rq_pixmap_from_image(void* i) { QPixmap p = QPixmap::fromImage(*static_cast<QImage*>(i)); if (p.isNull()) return nullptr; return new QPixmap(p); }
void rq_pixmap_delete(void* p) { delete static_cast<QPixmap*>(p); }
int rq_pixmap_width(void* p) { return static_cast<QPixmap*>(p)->width(); }
int rq_pixmap_height(void* p) { return static_cast<QPixmap*>(p)->height(); }
int rq_pixmap_is_null(void* p) { return static_cast<QPixmap*>(p)->isNull() ? 1 : 0; }
void* rq_pixmap_scaled(void* p, int w, int h, int smooth) { Qt::TransformationMode m = smooth ? Qt::SmoothTransformation : Qt::FastTransformation; return new QPixmap(static_cast<QPixmap*>(p)->scaled(w, h, Qt::IgnoreAspectRatio, m)); }
int rq_pixmap_save(void* p, const char* path) { return static_cast<QPixmap*>(p)->save(from_utf8(path)) ? 1 : 0; }

void rq_painter_draw_qimage(void* p, void* i, double x, double y, double w, double h) { static_cast<QPainter*>(p)->drawImage(QRectF(x,y,w,h), *static_cast<QImage*>(i)); }
void rq_painter_draw_pixmap(void* p, void* pm, double x, double y, double w, double h) { static_cast<QPainter*>(p)->drawPixmap(QRectF(x,y,w,h), *static_cast<QPixmap*>(pm), QRectF(0,0,static_cast<QPixmap*>(pm)->width(),static_cast<QPixmap*>(pm)->height())); }

void* rq_icon_from_file(const char* path) { return new QIcon(from_utf8(path)); }
void rq_icon_delete(void* i) { delete static_cast<QIcon*>(i); }
int rq_icon_is_null(void* i) { return static_cast<QIcon*>(i)->isNull() ? 1 : 0; }
void rq_widget_set_window_icon_obj(void* w, void* i) { W(w)->setWindowIcon(*static_cast<QIcon*>(i)); }

// ---------------------------------------------------------------------------
// P2-5: drag & drop (text)
// ---------------------------------------------------------------------------

void rq_widget_set_accept_drops(void* w, int on) { W(w)->setAcceptDrops(on != 0); }
int rq_widget_start_drag_text(void* w, const char* text) {
    QDrag* d = new QDrag(W(w));
    QMimeData* md = new QMimeData();
    md->setText(from_utf8(text));
    d->setMimeData(md);
    return (int)d->exec(Qt::CopyAction);
}
char* rq_drop_event_text(void* ev) { QDropEvent* de = static_cast<QDropEvent*>(ev); return to_utf8(de->mimeData() ? de->mimeData()->text() : QString()); }
double rq_drop_event_x(void* ev) { return static_cast<QDropEvent*>(ev)->position().x(); }
double rq_drop_event_y(void* ev) { return static_cast<QDropEvent*>(ev)->position().y(); }

// ---------------------------------------------------------------------------
// locale / system color scheme / local hour
// ---------------------------------------------------------------------------
char* rq_locale_system_ui_language() {
    const QStringList langs = QLocale::system().uiLanguages();
    QString s = langs.isEmpty() ? QLocale::system().name() : langs.first();
    return to_utf8(s);
}
int rq_style_hints_color_scheme() { return (int)QGuiApplication::styleHints()->colorScheme(); }
int rq_current_hour() { return QTime::currentTime().hour(); }

// ---------------------------------------------------------------------------
// frameless window support
// ---------------------------------------------------------------------------
void rq_widget_set_window_flag(void* w, int flag, int on) { W(w)->setWindowFlag(static_cast<Qt::WindowType>(flag), on != 0); }
void rq_widget_set_translucent_background(void* w, int on) { W(w)->setAttribute(Qt::WA_TranslucentBackground, on != 0); }
int rq_widget_start_system_move(void* w) {
    QWindow* wh = W(w)->windowHandle();
    return (wh && wh->startSystemMove()) ? 1 : 0;
}
int rq_widget_start_system_resize(void* w, int edges) {
    QWindow* wh = W(w)->windowHandle();
    if (!wh) return 0;
    Qt::Edges e;
    if (edges & 1) e |= Qt::TopEdge;
    if (edges & 2) e |= Qt::LeftEdge;
    if (edges & 4) e |= Qt::RightEdge;
    if (edges & 8) e |= Qt::BottomEdge;
    return wh->startSystemResize(e) ? 1 : 0;
}

// Hide the native NSWindow title text and traffic-light buttons while keeping
// the native titled window shape (rounded corners, shadow, native resize edges).
void rq_widget_hide_macos_titlebar_chrome(void* w) {
#ifdef __APPLE__
    QWidget* ww = W(w);
    id view = (id)ww->winId();
    if (!view) return;
    id nsw = ((id (*)(id, SEL))objc_msgSend)(view, sel_registerName("window"));
    if (!nsw) return;
    for (long i : {0L, 1L, 2L, 7L}) {
        id btn = ((id (*)(id, SEL, long))objc_msgSend)(nsw, sel_registerName("standardWindowButton:"), i);
        if (btn) ((void (*)(id, SEL, bool))objc_msgSend)(btn, sel_registerName("setHidden:"), true);
    }
    ((void (*)(id, SEL, long))objc_msgSend)(nsw, sel_registerName("setTitleVisibility:"), 1L);
    ((void (*)(id, SEL, bool))objc_msgSend)(nsw, sel_registerName("setTitlebarAppearsTransparent:"), true);
#else
    (void)w;
#endif
}

// Ask Rust to drop all registered closures for a QObject once it is destroyed.
extern "C" void rq_rust_forget_object(void* obj);
void rq_watch_destroyed(void* obj) {
    QObject* o = static_cast<QObject*>(obj);
    if (!o) return;
    if (o->property("__rq_watched_destroyed").toBool()) return;
    o->setProperty("__rq_watched_destroyed", true);
    QObject::connect(o, &QObject::destroyed, o, [](QObject* dead) {
        rq_rust_forget_object(static_cast<void*>(dead));
    });
}
}