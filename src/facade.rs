//! M1: Q-style facade over the raw C ABI binding.
//!
//! The public API mirrors Qt: Q-prefixed widget types, Qt method names, and
//! closures as slots (\`on_clicked\`, \`on_text_edited\`, \`on_toggled\`, ...).
//! No \`unsafe\` appears in this module or in its callers' code.

use crate as ffi;
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::HashSet;
use std::ffi::c_void;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

// ---------------------------------------------------------------------------
// QApplication / QTimer
// ---------------------------------------------------------------------------

pub struct QApplication;

impl QApplication {
    pub fn init() { ffi::app_init(); }
    pub fn exec() -> i32 { ffi::app_exec() }
    pub fn quit() { ffi::app_quit(); }
    pub fn set_application_name(name: &str) { ffi::app_set_name(name); }
    pub fn set_organization_name(name: &str) { ffi::app_set_org(name); }
    pub fn set_style_sheet(css: &str) { ffi::app_set_style_sheet(css); }
    /// Force a QStyle for cross-platform consistency (e.g. "Fusion").
    pub fn set_style(name: &str) { ffi::app_set_style(name); }
    pub fn set_window_icon(path: &str) { ffi::app_set_icon(path); }
    pub fn clipboard_set_text(text: &str) { ffi::clipboard_set_text(text); }
}

type TimerSlot = Box<dyn FnOnce()>;
thread_local! {
    static TIMER_SLOTS: RefCell<HashMap<usize, TimerSlot>> = RefCell::new(HashMap::new());
    static NEXT_TIMER_ID: RefCell<usize> = const { RefCell::new(1) };
}
extern "C" fn timer_trampoline(ctx: *mut c_void) {
    let id = ctx as usize;
    let slot = TIMER_SLOTS.with(|m| m.borrow_mut().remove(&id));
    if let Some(f) = slot {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    }
}

pub struct QTimer;
impl QTimer {
    /// QTimer.singleShot equivalent: call \`slot\` on the GUI thread after \`ms\`.
    pub fn single_shot<F: FnOnce() + 'static>(ms: i32, slot: F) {
        let id = NEXT_TIMER_ID.with(|n| { let mut n = n.borrow_mut(); let v = *n; *n += 1; v });
        TIMER_SLOTS.with(|m| m.borrow_mut().insert(id, Box::new(slot)));
        ffi::timer_single_shot(ms, Some(timer_trampoline), id as *mut c_void);
    }
}

// ---------------------------------------------------------------------------
// Slots (thread-local signal registries)
// ---------------------------------------------------------------------------

thread_local! {
    static CLICK_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn()>>>> = RefCell::new(HashMap::new());
    static TEXT_EDITED_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn(&str)>>>> = RefCell::new(HashMap::new());
    static TEXT_CHANGED_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn(&str)>>>> = RefCell::new(HashMap::new());
    static TOGGLED_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn(bool)>>>> = RefCell::new(HashMap::new());
    static SPIN_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn(i32)>>>> = RefCell::new(HashMap::new());
    static COMBO_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn(i32)>>>> = RefCell::new(HashMap::new());
    static TAB_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn(i32)>>>> = RefCell::new(HashMap::new());
}

macro_rules! trampoline0 {
    ($name:ident, $table:ident) => {
        extern "C" fn $name(w: *mut c_void) {
            let key = w as usize;
            let slots: Vec<Rc<dyn Fn()>> = $table.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
            for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())); }
        }
    };
}
trampoline0!(click_trampoline, CLICK_SLOTS);

extern "C" fn text_edited_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn(&str)>> = TEXT_EDITED_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    let text = ffi::lineedit_text(w);
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&text))); }
}
extern "C" fn text_changed_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn(&str)>> = TEXT_CHANGED_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    let text = ffi::lineedit_text(w);
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&text))); }
}
extern "C" fn toggled_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn(bool)>> = TOGGLED_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    let checked = ffi::checkbox_checked(w);
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(checked))); }
}
extern "C" fn spin_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn(i32)>> = SPIN_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    let v = ffi::spin_value(w);
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(v))); }
}
extern "C" fn combo_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn(i32)>> = COMBO_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    let v = ffi::combo_index(w);
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(v))); }
}
extern "C" fn tab_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn(i32)>> = TAB_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    let v = ffi::tabwidget_index(w);
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(v))); }
}

/// Push a slot into a signal registry; return true if this is the first slot
/// for this widget (i.e. the Qt signal needs to be connected).
fn push_slot<T: 'static + ?Sized>(table: &'static std::thread::LocalKey<RefCell<HashMap<usize, Vec<Rc<T>>>>>,
                         key: usize, slot: Rc<T>) -> bool {
    let first = table.with(|m| {
        let mut m = m.borrow_mut();
        let v = m.entry(key).or_default();
        let first = v.is_empty();
        v.push(slot);
        first
    });
    if first { ffi::watch_destroyed(key as *mut c_void); }
    first
}

// ---------------------------------------------------------------------------
// QWidget and widgets
// ---------------------------------------------------------------------------

pub struct QWidget { pub(crate) raw: ffi::Widget }

impl QWidget {
    pub fn new() -> Self { Self { raw: ffi::widget_new() } }
    pub(crate) fn from_raw(raw: ffi::Widget) -> Self { Self { raw } }

    pub fn set_object_name(&mut self, name: &str) -> &mut Self { ffi::widget_set_object_name(self.raw, name); self }
    pub fn set_style_sheet(&mut self, css: &str) -> &mut Self { ffi::widget_set_style_sheet(self.raw, css); self }
    pub fn set_window_title(&mut self, title: &str) -> &mut Self { ffi::widget_set_window_title(self.raw, title); self }
    pub fn resize(&mut self, w: i32, h: i32) -> &mut Self { ffi::widget_resize(self.raw, w, h); self }
    pub fn move_to(&mut self, x: i32, y: i32) -> &mut Self { ffi::widget_move(self.raw, x, y); self }
    pub fn set_enabled(&mut self, on: bool) -> &mut Self { ffi::widget_set_enabled(self.raw, on); self }
    pub fn set_fixed_width(&mut self, w: i32) -> &mut Self { ffi::widget_set_fixed_width(self.raw, w); self }
    pub fn set_fixed_height(&mut self, h: i32) -> &mut Self { ffi::widget_set_fixed_height(self.raw, h); self }
    pub fn set_min_width(&mut self, w: i32) -> &mut Self { ffi::widget_set_min_width(self.raw, w); self }
    pub fn set_min_height(&mut self, h: i32) -> &mut Self { ffi::widget_set_min_height(self.raw, h); self }
    pub fn set_max_width(&mut self, w: i32) -> &mut Self { ffi::widget_set_max_width(self.raw, w); self }
    pub fn set_tooltip(&mut self, t: &str) -> &mut Self { ffi::widget_set_tooltip(self.raw, t); self }
    pub fn set_property_bool(&mut self, name: &str, value: bool) { ffi::widget_set_property_bool(self.raw, name, value); }
    pub fn show(&self) { ffi::widget_show(self.raw); }
    pub fn hide(&self) { ffi::widget_hide(self.raw); }
    /// Gives ownership of `layout` to this widget. The layout and its child widgets
    /// are destroyed with the widget; do not use their handles after that.
    pub fn set_layout<L: QLayoutLike>(&mut self, layout: &L) -> &mut Self {
        ffi::widget_set_layout(self.raw, layout.layout_raw());
        self
    }
}

pub struct QFrame { pub(crate) widget: QWidget }
impl QFrame {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::frame_new()) } }
}
impl Deref for QFrame { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QFrame { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QLabel { pub(crate) widget: QWidget }
impl QLabel {
    pub fn new(text: &str) -> Self { Self { widget: QWidget::from_raw(ffi::label_new(text)) } }
    pub fn set_text(&mut self, text: &str) -> &mut Self { ffi::label_set_text(self.widget.raw, text); self }
    pub fn text(&self) -> String { ffi::label_text(self.widget.raw) }
    pub fn set_word_wrap(&mut self, on: bool) -> &mut Self { ffi::label_set_word_wrap(self.widget.raw, on); self }
    pub fn set_alignment_center(&mut self, on: bool) -> &mut Self { ffi::label_set_center(self.widget.raw, on); self }
    pub fn set_pixmap(&mut self, path: &str, w: i32, h: i32) -> &mut Self { ffi::label_set_pixmap(self.widget.raw, path, w, h); self }
}
impl Deref for QLabel { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QLabel { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QPushButton { pub(crate) widget: QWidget }
impl QPushButton {
    pub fn new(text: &str) -> Self { Self { widget: QWidget::from_raw(ffi::button_new(text)) } }
    pub fn set_text(&mut self, text: &str) -> &mut Self { ffi::button_set_text(self.widget.raw, text); self }
    pub fn set_icon(&mut self, path: &str, size: i32) -> &mut Self { ffi::button_set_icon(self.widget.raw, path, size); self }
    pub fn on_clicked<F: Fn() + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&CLICK_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_clicked(self.widget.raw, Some(click_trampoline)); }
    }
}
impl Deref for QPushButton { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QPushButton { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QLineEdit { pub(crate) widget: QWidget }
impl QLineEdit {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::lineedit_new()) } }
    pub fn set_text(&mut self, t: &str) -> &mut Self { ffi::lineedit_set_text(self.widget.raw, t); self }
    pub fn text(&self) -> String { ffi::lineedit_text(self.widget.raw) }
    pub fn set_placeholder_text(&mut self, t: &str) -> &mut Self { ffi::lineedit_set_placeholder(self.widget.raw, t); self }
    pub fn select_all(&self) { ffi::lineedit_select_all(self.widget.raw); }
    pub fn clear(&self) { ffi::lineedit_clear(self.widget.raw); }
    pub fn on_text_edited<F: Fn(&str) + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&TEXT_EDITED_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_text_edited(self.widget.raw, Some(text_edited_trampoline)); }
    }
    pub fn on_text_changed<F: Fn(&str) + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&TEXT_CHANGED_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_text_changed(self.widget.raw, Some(text_changed_trampoline)); }
    }
}
impl Deref for QLineEdit { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QLineEdit { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QPlainTextEdit { pub(crate) widget: QWidget }
impl QPlainTextEdit {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::plaintext_new()) } }
    pub fn set_plain_text(&mut self, t: &str) -> &mut Self { ffi::plaintext_set_text(self.widget.raw, t); self }
    pub fn append_plain_text(&mut self, t: &str) -> &mut Self { ffi::plaintext_append(self.widget.raw, t); self }
    pub fn to_plain_text(&self) -> String { ffi::plaintext_text(self.widget.raw) }
    pub fn set_read_only(&mut self, on: bool) -> &mut Self { ffi::plaintext_set_read_only(self.widget.raw, on); self }
    pub fn set_max_block_count(&mut self, n: i32) -> &mut Self { ffi::plaintext_set_max_block_count(self.widget.raw, n); self }
    pub fn scroll_to_bottom(&self) { ffi::plaintext_scroll_bottom(self.widget.raw); }
}
impl Deref for QPlainTextEdit { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QPlainTextEdit { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QCheckBox { pub(crate) widget: QWidget }
impl QCheckBox {
    pub fn new(text: &str) -> Self { Self { widget: QWidget::from_raw(ffi::checkbox_new(text)) } }
    pub fn is_checked(&self) -> bool { ffi::checkbox_checked(self.widget.raw) }
    pub fn set_checked(&mut self, on: bool) -> &mut Self { ffi::checkbox_set_checked(self.widget.raw, on); self }
    pub fn set_text(&mut self, t: &str) -> &mut Self { ffi::checkbox_set_text(self.widget.raw, t); self }
    pub fn on_toggled<F: Fn(bool) + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&TOGGLED_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_toggled(self.widget.raw, Some(toggled_trampoline)); }
    }
}
impl Deref for QCheckBox { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QCheckBox { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QSpinBox { pub(crate) widget: QWidget }
impl QSpinBox {
    pub fn new(lo: i32, hi: i32, value: i32) -> Self { Self { widget: QWidget::from_raw(ffi::spin_new(lo, hi, value)) } }
    pub fn value(&self) -> i32 { ffi::spin_value(self.widget.raw) }
    pub fn set_value(&mut self, v: i32) -> &mut Self { ffi::spin_set_value(self.widget.raw, v); self }
    pub fn on_value_changed<F: Fn(i32) + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&SPIN_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_spin_changed(self.widget.raw, Some(spin_trampoline)); }
    }
}
impl Deref for QSpinBox { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QSpinBox { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupAnimation { Instant, SlideDown }

pub struct QComboBox { pub(crate) widget: QWidget }
impl QComboBox {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::combo_new()) } }
    pub fn add_item(&mut self, text: &str) -> &mut Self { ffi::combo_add_item(self.widget.raw, text); self }
    pub fn clear(&mut self) -> &mut Self { ffi::combo_clear(self.widget.raw); self }
    pub fn count(&self) -> i32 { ffi::combo_count(self.widget.raw) }
    pub fn current_index(&self) -> i32 { ffi::combo_index(self.widget.raw) }
    pub fn set_current_index(&mut self, i: i32) -> &mut Self { ffi::combo_set_index(self.widget.raw, i); self }
    pub fn current_text(&self) -> String { ffi::combo_text(self.widget.raw) }
    pub fn set_editable(&mut self, on: bool) -> &mut Self { ffi::combo_set_editable(self.widget.raw, on); self }
    pub fn set_popup_animation(&mut self, a: PopupAnimation) -> &mut Self { ffi::combo_set_popup_animation(self.widget.raw, a == PopupAnimation::SlideDown); self }
    pub fn set_popup_close_animation(&mut self, a: PopupAnimation) -> &mut Self { ffi::combo_set_close_animation(self.widget.raw, a == PopupAnimation::SlideDown); self }
    pub fn on_current_index_changed<F: Fn(i32) + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&COMBO_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_combo_changed(self.widget.raw, Some(combo_trampoline)); }
    }
}
impl Deref for QComboBox { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QComboBox { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QTabWidget { pub(crate) widget: QWidget }
impl QTabWidget {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::tabwidget_new()) } }
    pub fn add_tab(&mut self, page: &QWidget, title: &str) -> i32 { ffi::tabwidget_add_tab(self.widget.raw, page.raw, title) }
    pub fn current_index(&self) -> i32 { ffi::tabwidget_index(self.widget.raw) }
    pub fn set_current_index(&mut self, i: i32) -> &mut Self { ffi::tabwidget_set_index(self.widget.raw, i); self }
    pub fn on_current_changed<F: Fn(i32) + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&TAB_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_tab_changed(self.widget.raw, Some(tab_trampoline)); }
    }
}
impl Deref for QTabWidget { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QTabWidget { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QStackedWidget { pub(crate) widget: QWidget }
impl QStackedWidget {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::stacked_new()) } }
    pub fn add_widget(&mut self, page: &QWidget) -> i32 { ffi::stacked_add(self.widget.raw, page.raw) }
    pub fn set_current_index(&mut self, i: i32) -> &mut Self { ffi::stacked_set_index(self.widget.raw, i); self }
    pub fn current_index(&self) -> i32 { ffi::stacked_index(self.widget.raw) }
}
impl Deref for QStackedWidget { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QStackedWidget { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QScrollArea { pub(crate) widget: QWidget }
impl QScrollArea {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::scroll_new()) } }
    pub fn set_widget(&mut self, w: &QWidget) -> &mut Self { ffi::scroll_set_widget(self.widget.raw, w.raw); self }
}
impl Deref for QScrollArea { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QScrollArea { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

// ---------------------------------------------------------------------------
// Layouts
// ---------------------------------------------------------------------------

pub trait QLayoutLike { fn layout_raw(&self) -> ffi::Layout; }

pub struct QVBoxLayout { raw: ffi::Layout }
impl QVBoxLayout {
    pub fn new() -> Self { Self { raw: ffi::vbox_new() } }
    pub fn set_margins(&self, a: i32, b: i32, c: i32, d: i32) -> &Self { ffi::layout_set_margins(self.raw, a, b, c, d); self }
    pub fn set_spacing(&self, s: i32) -> &Self { ffi::layout_set_spacing(self.raw, s); self }
    pub fn add_widget(&self, w: &QWidget) -> &Self { ffi::layout_add_widget(self.raw, w.raw); self }
    pub fn add_layout<L: QLayoutLike>(&self, l: &L) -> &Self { ffi::layout_add_layout(self.raw, l.layout_raw()); self }
    pub fn add_stretch(&self) -> &Self { ffi::layout_add_stretch(self.raw); self }
    pub fn add_spacing(&self, s: i32) -> &Self { ffi::layout_add_spacing(self.raw, s); self }
}
impl QLayoutLike for QVBoxLayout { fn layout_raw(&self) -> ffi::Layout { self.raw } }

pub struct QHBoxLayout { raw: ffi::Layout }
impl QHBoxLayout {
    pub fn new() -> Self { Self { raw: ffi::hbox_new() } }
    pub fn set_margins(&self, a: i32, b: i32, c: i32, d: i32) -> &Self { ffi::layout_set_margins(self.raw, a, b, c, d); self }
    pub fn set_spacing(&self, s: i32) -> &Self { ffi::layout_set_spacing(self.raw, s); self }
    pub fn add_widget(&self, w: &QWidget) -> &Self { ffi::layout_add_widget(self.raw, w.raw); self }
    pub fn add_layout<L: QLayoutLike>(&self, l: &L) -> &Self { ffi::layout_add_layout(self.raw, l.layout_raw()); self }
    pub fn add_stretch(&self) -> &Self { ffi::layout_add_stretch(self.raw); self }
    pub fn add_spacing(&self, s: i32) -> &Self { ffi::layout_add_spacing(self.raw, s); self }
}
impl QLayoutLike for QHBoxLayout { fn layout_raw(&self) -> ffi::Layout { self.raw } }

pub struct QGridLayout { raw: ffi::Layout }
impl QGridLayout {
    pub fn new() -> Self { Self { raw: ffi::grid_new() } }
    pub fn set_margins(&self, a: i32, b: i32, c: i32, d: i32) -> &Self { ffi::layout_set_margins(self.raw, a, b, c, d); self }
    pub fn set_spacing(&self, s: i32) -> &Self { ffi::layout_set_spacing(self.raw, s); self }
    pub fn add_widget(&self, w: &QWidget, row: i32, col: i32, row_span: i32, col_span: i32) -> &Self {
        ffi::grid_add_widget(self.raw, w.raw, row, col, row_span, col_span); self
    }
    pub fn set_column_stretch(&self, col: i32, stretch: i32) -> &Self { ffi::grid_set_column_stretch(self.raw, col, stretch); self }
    pub fn set_row_stretch(&self, row: i32, stretch: i32) -> &Self { ffi::grid_set_row_stretch(self.raw, row, stretch); self }
}
impl QLayoutLike for QGridLayout { fn layout_raw(&self) -> ffi::Layout { self.raw } }
// ---------------------------------------------------------------------------
// Global animation speed + combo popup extras
// ---------------------------------------------------------------------------

/// Global animation speed control.
/// speed = 1.0 normal, 2.0 twice as fast (duration / 2), 0.5 half speed.
pub struct Animation;
impl Animation {
    pub fn set_speed(speed: f32) { ffi::animation_set_speed(speed); }
    pub fn duration(base_ms: i32) -> i32 { ffi::animation_duration_ms(base_ms) }
}

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollBarPolicy {
    AsNeeded = 0,
    AlwaysOff = 1,
    AlwaysOn = 2,
}

impl QComboBox {
    pub fn set_popup_max_visible_items(&mut self, n: i32) -> &mut Self { ffi::combo_set_max_visible_items(self.widget.raw, n); self }
    pub fn set_popup_scrollbar_policy(&mut self, p: ScrollBarPolicy) -> &mut Self { ffi::combo_set_scrollbar_policy(self.widget.raw, p as i32); self }
    pub fn set_use_global_animation(&mut self, on: bool) -> &mut Self { ffi::combo_set_use_global_animation(self.widget.raw, on); self }
    /// Enable/disable the item hover highlight for this combo (default: enabled).
    pub fn set_item_hover_effect(&mut self, on: bool) -> &mut Self { ffi::combo_set_item_hover_effect(self.widget.raw, on); self }
}
// ---------------------------------------------------------------------------
// P1: QDialog, QMessageBox, QInputDialog, QFileDialog, QColorDialog
// ---------------------------------------------------------------------------

pub struct QDialog { pub(crate) widget: QWidget }
impl QDialog {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::dialog_new()) } }
    pub fn exec(&self) -> i32 { ffi::dialog_exec(self.widget.raw) }
    pub fn accept(&self) { ffi::dialog_accept(self.widget.raw); }
    pub fn reject(&self) { ffi::dialog_reject(self.widget.raw); }
    pub fn set_modal(&mut self, on: bool) -> &mut Self { ffi::dialog_set_modal(self.widget.raw, on); self }
    pub fn result(&self) -> i32 { ffi::dialog_result(self.widget.raw) }
}
impl Deref for QDialog { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QDialog { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QMessageBox;
impl QMessageBox {
    pub fn information(parent: Option<&QWidget>, title: &str, text: &str) {
        ffi::messagebox_information(parent.map(|w| w.raw).unwrap_or(std::ptr::null_mut()), title, text);
    }
    pub fn warning(parent: Option<&QWidget>, title: &str, text: &str) {
        ffi::messagebox_warning(parent.map(|w| w.raw).unwrap_or(std::ptr::null_mut()), title, text);
    }
    pub fn critical(parent: Option<&QWidget>, title: &str, text: &str) {
        ffi::messagebox_critical(parent.map(|w| w.raw).unwrap_or(std::ptr::null_mut()), title, text);
    }
    pub fn question(parent: Option<&QWidget>, title: &str, text: &str) -> bool {
        ffi::messagebox_question(parent.map(|w| w.raw).unwrap_or(std::ptr::null_mut()), title, text) != 0
    }
}

pub struct QInputDialog;
impl QInputDialog {
    pub fn get_text(parent: Option<&QWidget>, title: &str, label: &str, initial: &str) -> Option<String> {
        ffi::input_dialog_get_text(parent.map(|w| w.raw).unwrap_or(std::ptr::null_mut()), title, label, initial)
    }
}

pub struct QFileDialog;
impl QFileDialog {
    pub fn get_open_file_name(parent: Option<&QWidget>, caption: &str, dir: &str, filter: &str) -> Option<String> {
        ffi::file_dialog_get_open_file(parent.map(|w| w.raw).unwrap_or(std::ptr::null_mut()), caption, dir, filter)
    }
    pub fn get_save_file_name(parent: Option<&QWidget>, caption: &str, dir: &str, filter: &str) -> Option<String> {
        ffi::file_dialog_get_save_file(parent.map(|w| w.raw).unwrap_or(std::ptr::null_mut()), caption, dir, filter)
    }
    pub fn get_existing_directory(parent: Option<&QWidget>, caption: &str, dir: &str) -> Option<String> {
        ffi::file_dialog_get_directory(parent.map(|w| w.raw).unwrap_or(std::ptr::null_mut()), caption, dir)
    }
}

pub struct QColorDialog;
impl QColorDialog {
    pub fn get_color(parent: Option<&QWidget>, title: &str, initial: &str) -> Option<String> {
        ffi::color_dialog_get_color(parent.map(|w| w.raw).unwrap_or(std::ptr::null_mut()), title, initial)
    }
}

// ---------------------------------------------------------------------------
// P1: main window, menu bar, menu, action, toolbar, status bar
// ---------------------------------------------------------------------------

pub struct QMainWindow { pub(crate) widget: QWidget }
impl QMainWindow {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::mainwindow_new()) } }
    pub fn set_central_widget(&mut self, w: &QWidget) -> &mut Self { ffi::mainwindow_set_central(self.widget.raw, w.raw); self }
    pub fn set_menu_bar(&mut self, mb: &QMenuBar) -> &mut Self { ffi::mainwindow_set_menubar(self.widget.raw, mb.widget.raw); self }
    pub fn set_status_bar(&mut self, sb: &QStatusBar) -> &mut Self { ffi::mainwindow_set_statusbar(self.widget.raw, sb.widget.raw); self }
    pub fn add_tool_bar(&mut self, tb: &QToolBar) -> &mut Self { ffi::mainwindow_add_toolbar(self.widget.raw, tb.widget.raw); self }
}
impl Deref for QMainWindow { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QMainWindow { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QMenuBar { pub(crate) widget: QWidget }
impl QMenuBar {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::menubar_new()) } }
    pub fn add_menu(&mut self, title: &str) -> QMenu { QMenu { widget: QWidget::from_raw(ffi::menubar_add_menu(self.widget.raw, title)) } }
}
impl Deref for QMenuBar { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QMenuBar { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QMenu { pub(crate) widget: QWidget }
impl QMenu {
    pub fn new(title: &str) -> Self { Self { widget: QWidget::from_raw(ffi::menu_new(title)) } }
    pub fn add_action(&mut self, text: &str) -> QAction { QAction { raw: ffi::menu_add_action(self.widget.raw, text) } }
    pub fn add_separator(&mut self) { ffi::menu_add_separator(self.widget.raw); }
}
impl Deref for QMenu { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QMenu { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

thread_local! {
    static ACTION_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn()>>>> = RefCell::new(HashMap::new());
}
extern "C" fn action_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn()>> = ACTION_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())); }
}

pub struct QAction { pub(crate) raw: ffi::Widget }
impl QAction {
    pub fn new(text: &str) -> Self { Self { raw: ffi::action_new(text, std::ptr::null_mut()) } }
    pub fn set_text(&mut self, text: &str) -> &mut Self { ffi::action_set_text(self.raw, text); self }
    pub fn set_shortcut(&mut self, key: &str) -> &mut Self { ffi::action_set_shortcut(self.raw, key); self }
    pub fn set_checkable(&mut self, on: bool) -> &mut Self { ffi::action_set_checkable(self.raw, on); self }
    pub fn set_checked(&mut self, on: bool) -> &mut Self { ffi::action_set_checked(self.raw, on); self }
    pub fn is_checked(&self) -> bool { ffi::action_is_checked(self.raw) }
    pub fn on_triggered<F: Fn() + 'static>(&self, slot: F) {
        let key = self.raw as usize;
        let first = push_slot(&ACTION_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_action_triggered(self.raw, Some(action_trampoline)); }
    }
}

pub struct QToolBar { pub(crate) widget: QWidget }
impl QToolBar {
    pub fn new(title: &str) -> Self { Self { widget: QWidget::from_raw(ffi::toolbar_new(title)) } }
    pub fn add_action(&mut self, a: &QAction) -> &mut Self { ffi::toolbar_add_action(self.widget.raw, a.raw); self }
    pub fn add_separator(&mut self) -> &mut Self { ffi::toolbar_add_separator(self.widget.raw); self }
}
impl Deref for QToolBar { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QToolBar { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QStatusBar { pub(crate) widget: QWidget }
impl QStatusBar {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::statusbar_new()) } }
    pub fn show_message(&mut self, text: &str, timeout: i32) -> &mut Self { ffi::statusbar_show_message(self.widget.raw, text, timeout); self }
}
impl Deref for QStatusBar { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QStatusBar { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }
// ---------------------------------------------------------------------------
// P1-2: QRadioButton, QSlider, QProgressBar, QGroupBox, QSplitter, QFormLayout
// ---------------------------------------------------------------------------

thread_local! {
    static RADIO_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn(bool)>>>> = RefCell::new(HashMap::new());
    static SLIDER_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn(i32)>>>> = RefCell::new(HashMap::new());
    static DOUBLESPIN_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn(f64)>>>> = RefCell::new(HashMap::new());
}
extern "C" fn radio_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn(bool)>> = RADIO_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    let v = ffi::radiobutton_checked(w);
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(v))); }
}
extern "C" fn slider_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn(i32)>> = SLIDER_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    let v = ffi::slider_value(w);
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(v))); }
}
extern "C" fn doublespin_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn(f64)>> = DOUBLESPIN_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    let v = ffi::doublespin_value(w);
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(v))); }
}

pub struct QRadioButton { pub(crate) widget: QWidget }
impl QRadioButton {
    pub fn new(text: &str) -> Self { Self { widget: QWidget::from_raw(ffi::radiobutton_new(text)) } }
    pub fn is_checked(&self) -> bool { ffi::radiobutton_checked(self.widget.raw) }
    pub fn set_checked(&mut self, on: bool) -> &mut Self { ffi::radiobutton_set_checked(self.widget.raw, on); self }
    pub fn set_text(&mut self, t: &str) -> &mut Self { ffi::radiobutton_set_text(self.widget.raw, t); self }
    pub fn on_toggled<F: Fn(bool) + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&RADIO_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_radiobutton_toggled(self.widget.raw, Some(radio_trampoline)); }
    }
}
impl Deref for QRadioButton { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QRadioButton { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QSlider { pub(crate) widget: QWidget }
impl QSlider {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::slider_new()) } }
    pub fn set_range(&mut self, lo: i32, hi: i32) -> &mut Self { ffi::slider_set_range(self.widget.raw, lo, hi); self }
    pub fn set_value(&mut self, v: i32) -> &mut Self { ffi::slider_set_value(self.widget.raw, v); self }
    pub fn value(&self) -> i32 { ffi::slider_value(self.widget.raw) }
    pub fn on_value_changed<F: Fn(i32) + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&SLIDER_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_slider_changed(self.widget.raw, Some(slider_trampoline)); }
    }
}
impl Deref for QSlider { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QSlider { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QProgressBar { pub(crate) widget: QWidget }
impl QProgressBar {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::progress_new()) } }
    pub fn set_range(&mut self, lo: i32, hi: i32) -> &mut Self { ffi::progress_set_range(self.widget.raw, lo, hi); self }
    pub fn set_value(&mut self, v: i32) -> &mut Self { ffi::progress_set_value(self.widget.raw, v); self }
    pub fn value(&self) -> i32 { ffi::progress_value(self.widget.raw) }
    pub fn set_text_visible(&mut self, on: bool) -> &mut Self { ffi::progress_set_text_visible(self.widget.raw, on); self }
}
impl Deref for QProgressBar { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QProgressBar { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QGroupBox { pub(crate) widget: QWidget }
impl QGroupBox {
    pub fn new(title: &str) -> Self { Self { widget: QWidget::from_raw(ffi::groupbox_new(title)) } }
    pub fn set_title(&mut self, t: &str) -> &mut Self { ffi::groupbox_set_title(self.widget.raw, t); self }
    pub fn set_checkable(&mut self, on: bool) -> &mut Self { ffi::groupbox_set_checkable(self.widget.raw, on); self }
}
impl Deref for QGroupBox { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QGroupBox { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QSplitter { pub(crate) widget: QWidget }
impl QSplitter {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::splitter_new()) } }
    pub fn set_orientation(&mut self, horizontal: bool) -> &mut Self { ffi::splitter_set_orientation(self.widget.raw, horizontal); self }
    pub fn add_widget(&mut self, w: &QWidget) -> &mut Self { ffi::splitter_add_widget(self.widget.raw, w.raw); self }
    pub fn set_sizes(&mut self, sizes: &[i32]) -> &mut Self { ffi::splitter_set_sizes(self.widget.raw, sizes); self }
    pub fn set_stretch_factor(&mut self, index: i32, stretch: i32) -> &mut Self { ffi::splitter_set_stretch(self.widget.raw, index, stretch); self }
}
impl Deref for QSplitter { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QSplitter { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QFormLayout { raw: ffi::Layout }
impl QFormLayout {
    pub fn new() -> Self { Self { raw: ffi::formlayout_new() } }
    pub fn add_row(&self, label: &str, field: &QWidget) -> &Self { ffi::formlayout_add_row(self.raw, label, field.raw); self }
}
impl QLayoutLike for QFormLayout { fn layout_raw(&self) -> ffi::Layout { self.raw } }

pub struct QDoubleSpinBox { pub(crate) widget: QWidget }
impl QDoubleSpinBox {
    pub fn new(lo: f64, hi: f64, value: f64) -> Self { Self { widget: QWidget::from_raw(ffi::doublespin_new(lo, hi, value)) } }
    pub fn set_range(&mut self, lo: f64, hi: f64) -> &mut Self { ffi::doublespin_set_range(self.widget.raw, lo, hi); self }
    pub fn set_value(&mut self, v: f64) -> &mut Self { ffi::doublespin_set_value(self.widget.raw, v); self }
    pub fn value(&self) -> f64 { ffi::doublespin_value(self.widget.raw) }
    pub fn set_decimals(&mut self, n: i32) -> &mut Self { ffi::doublespin_set_decimals(self.widget.raw, n); self }
    pub fn on_value_changed<F: Fn(f64) + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&DOUBLESPIN_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_doublespin_changed(self.widget.raw, Some(doublespin_trampoline)); }
    }
}
impl Deref for QDoubleSpinBox { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QDoubleSpinBox { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

// ---------------------------------------------------------------------------
// P1-2: value types
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QPoint { pub x: i32, pub y: i32 }
impl QPoint { pub fn new(x: i32, y: i32) -> Self { Self { x, y } } }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QSize { pub width: i32, pub height: i32 }
impl QSize { pub fn new(width: i32, height: i32) -> Self { Self { width, height } } }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QRect { pub x: i32, pub y: i32, pub width: i32, pub height: i32 }
impl QRect {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self { Self { x, y, width, height } }
    pub fn right(&self) -> i32 { self.x + self.width }
    pub fn bottom(&self) -> i32 { self.y + self.height }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QColor { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }
impl QColor {
    pub fn rgb(r: u8, g: u8, b: u8) -> Self { Self { r, g, b, a: 255 } }
    pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self { Self { r, g, b, a } }
    pub fn from_hex(hex: &str) -> Option<Self> {
        let h = hex.trim().trim_start_matches('#');
        if !h.is_ascii() { return None; }
        let d = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
        match h.len() {
            6 => Some(Self { r: d(0)?, g: d(2)?, b: d(4)?, a: 255 }),
            8 => Some(Self { r: d(0)?, g: d(2)?, b: d(4)?, a: d(6)? }),
            _ => None,
        }
    }
    pub fn to_hex(&self) -> String {
        if self.a == 255 { format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b) }
        else { format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a) }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct QFont { pub family: String, pub point_size: f32, pub bold: bool, pub italic: bool }
impl QFont {
    pub fn new(family: &str, point_size: f32) -> Self { Self { family: family.to_string(), point_size, bold: false, italic: false } }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QKeySequence { pub text: String }
impl QKeySequence { pub fn new(text: &str) -> Self { Self { text: text.to_string() } } }

impl QWidget {
    pub fn set_font(&mut self, font: &QFont) -> &mut Self { ffi::widget_set_font(self.raw, &font.family, font.point_size.round() as i32, font.bold, font.italic); self }
    pub fn set_geometry(&mut self, r: QRect) -> &mut Self { self.move_to(r.x, r.y); self.resize(r.width, r.height); self }
    pub fn move_to_point(&mut self, p: QPoint) -> &mut Self { self.move_to(p.x, p.y); self }
    pub fn set_fixed_size(&mut self, s: QSize) -> &mut Self { self.set_fixed_width(s.width); self.set_fixed_height(s.height); self }
    pub fn set_minimum_size(&mut self, s: QSize) -> &mut Self { self.set_min_width(s.width); self.set_min_height(s.height); self }
}

impl QAction {
    pub fn set_shortcut_sequence(&mut self, seq: &QKeySequence) -> &mut Self { self.set_shortcut(&seq.text); self }
}
// ---------------------------------------------------------------------------
// P1-3: QTextEdit, QTextBrowser, QListWidget, QTableWidget, QTreeWidget
// ---------------------------------------------------------------------------

thread_local! {
    static TEXTEDIT_CHANGED_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn()>>>> = RefCell::new(HashMap::new());
    static LISTWIDGET_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn(i32)>>>> = RefCell::new(HashMap::new());
    static TABLEWIDGET_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn(i32, i32)>>>> = RefCell::new(HashMap::new());
}
extern "C" fn textedit_changed_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn()>> = TEXTEDIT_CHANGED_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())); }
}
extern "C" fn listwidget_row_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn(i32)>> = LISTWIDGET_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    let v = ffi::listwidget_current_row(w);
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(v))); }
}
extern "C" fn tablewidget_click_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn(i32, i32)>> = TABLEWIDGET_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    let r = ffi::tablewidget_current_row(w);
    let c = ffi::tablewidget_current_col(w);
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(r, c))); }
}

pub struct QTextEdit { pub(crate) widget: QWidget }
impl QTextEdit {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::textedit_new()) } }
    pub fn to_plain_text(&self) -> String { ffi::textedit_to_plain_text(self.widget.raw) }
    pub fn set_plain_text(&mut self, t: &str) -> &mut Self { ffi::textedit_set_plain_text(self.widget.raw, t); self }
    pub fn to_html(&self) -> String { ffi::textedit_to_html(self.widget.raw) }
    pub fn set_html(&mut self, t: &str) -> &mut Self { ffi::textedit_set_html(self.widget.raw, t); self }
    pub fn append(&mut self, t: &str) -> &mut Self { ffi::textedit_append(self.widget.raw, t); self }
    pub fn set_read_only(&mut self, on: bool) -> &mut Self { ffi::textedit_set_read_only(self.widget.raw, on); self }
    pub fn set_placeholder_text(&mut self, t: &str) -> &mut Self { ffi::textedit_set_placeholder_text(self.widget.raw, t); self }
    pub fn on_text_changed<F: Fn() + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&TEXTEDIT_CHANGED_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_textedit_changed(self.widget.raw, Some(textedit_changed_trampoline)); }
    }
}
impl Deref for QTextEdit { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QTextEdit { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QTextBrowser { text: QTextEdit }
impl QTextBrowser {
    pub fn new() -> Self { Self { text: QTextEdit { widget: QWidget::from_raw(ffi::textbrowser_new()) } } }
    pub fn set_open_external_links(&mut self, on: bool) -> &mut Self { ffi::textbrowser_set_open_external_links(self.text.widget.raw, on); self }
    pub fn set_open_links(&mut self, on: bool) -> &mut Self { ffi::textbrowser_set_open_links(self.text.widget.raw, on); self }
}
impl Deref for QTextBrowser { type Target = QTextEdit; fn deref(&self) -> &QTextEdit { &self.text } }
impl DerefMut for QTextBrowser { fn deref_mut(&mut self) -> &mut QTextEdit { &mut self.text } }

pub struct QListWidget { pub(crate) widget: QWidget }
impl QListWidget {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::listwidget_new()) } }
    pub fn add_item(&mut self, t: &str) -> &mut Self { ffi::listwidget_add_item(self.widget.raw, t); self }
    pub fn clear(&mut self) -> &mut Self { ffi::listwidget_clear(self.widget.raw); self }
    pub fn count(&self) -> i32 { ffi::listwidget_count(self.widget.raw) }
    pub fn current_row(&self) -> i32 { ffi::listwidget_current_row(self.widget.raw) }
    pub fn set_current_row(&mut self, row: i32) -> &mut Self { ffi::listwidget_set_current_row(self.widget.raw, row); self }
    pub fn current_text(&self) -> String { ffi::listwidget_current_text(self.widget.raw) }
    pub fn item_text(&self, row: i32) -> String { ffi::listwidget_item_text(self.widget.raw, row) }
    pub fn set_item_text(&mut self, row: i32, t: &str) -> &mut Self { ffi::listwidget_set_item_text(self.widget.raw, row, t); self }
    pub fn on_current_row_changed<F: Fn(i32) + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&LISTWIDGET_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_listwidget_row_changed(self.widget.raw, Some(listwidget_row_trampoline)); }
    }
}
impl Deref for QListWidget { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QListWidget { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QTableWidget { pub(crate) widget: QWidget }
impl QTableWidget {
    pub fn new(rows: i32, cols: i32) -> Self { Self { widget: QWidget::from_raw(ffi::tablewidget_new(rows, cols)) } }
    pub fn row_count(&self) -> i32 { ffi::tablewidget_row_count(self.widget.raw) }
    pub fn column_count(&self) -> i32 { ffi::tablewidget_col_count(self.widget.raw) }
    pub fn set_horizontal_header_labels(&mut self, labels: &[&str]) -> &mut Self { ffi::tablewidget_set_headers(self.widget.raw, labels); self }
    pub fn set_item(&mut self, row: i32, col: i32, t: &str) -> &mut Self { ffi::tablewidget_set_item(self.widget.raw, row, col, t); self }
    pub fn item_text(&self, row: i32, col: i32) -> String { ffi::tablewidget_item_text(self.widget.raw, row, col) }
    pub fn set_current_cell(&mut self, row: i32, col: i32) -> &mut Self { ffi::tablewidget_set_current_cell(self.widget.raw, row, col); self }
    pub fn current_row(&self) -> i32 { ffi::tablewidget_current_row(self.widget.raw) }
    pub fn current_column(&self) -> i32 { ffi::tablewidget_current_col(self.widget.raw) }
    pub fn clear_contents(&mut self) -> &mut Self { ffi::tablewidget_clear(self.widget.raw); self }
    pub fn on_cell_clicked<F: Fn(i32, i32) + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&TABLEWIDGET_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_tablewidget_cell_clicked(self.widget.raw, Some(tablewidget_click_trampoline)); }
    }
}
impl Deref for QTableWidget { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QTableWidget { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

/// Borrowed item belonging to a QTreeWidget. The lifetime prevents the tree from
/// being cleared or dropped while the item handle can still be used.
pub struct QTreeWidgetItem<'a> { raw: ffi::Widget, _tree: PhantomData<&'a mut QTreeWidget> }
impl<'a> QTreeWidgetItem<'a> {
    pub fn add_child(&mut self, t: &str) -> Self { Self { raw: ffi::treewidget_add_child_item(self.raw, t), _tree: PhantomData } }
    pub fn set_text(&mut self, col: i32, t: &str) -> &mut Self { ffi::treewidget_item_set_text(self.raw, col, t); self }
    pub fn text(&self, col: i32) -> String { ffi::treewidget_item_text(self.raw, col) }
}

pub struct QTreeWidget { pub(crate) widget: QWidget }
impl QTreeWidget {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::treewidget_new()) } }
    pub fn set_header_labels(&mut self, labels: &[&str]) -> &mut Self { ffi::treewidget_set_headers(self.widget.raw, labels); self }
    pub fn add_top_level_item<'a>(&'a mut self, t: &str) -> QTreeWidgetItem<'a> { QTreeWidgetItem { raw: ffi::treewidget_add_top_item(self.widget.raw, t), _tree: PhantomData } }
    pub fn expand_all(&mut self) -> &mut Self { ffi::treewidget_expand_all(self.widget.raw); self }
    pub fn clear(&mut self) -> &mut Self { ffi::treewidget_clear(self.widget.raw); self }
    pub fn top_level_count(&self) -> i32 { ffi::treewidget_top_count(self.widget.raw) }
    pub fn top_level_item<'a>(&'a self, i: i32) -> QTreeWidgetItem<'a> { QTreeWidgetItem { raw: ffi::treewidget_top_item(self.widget.raw, i), _tree: PhantomData } }
}
impl Deref for QTreeWidget { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QTreeWidget { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }
// ---------------------------------------------------------------------------
// P1-4: scroll bar, datetime, dialog button box, tray, settings, shortcut, font dialog
// ---------------------------------------------------------------------------

thread_local! {
    static SCROLLBAR_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn(i32)>>>> = RefCell::new(HashMap::new());
    static DATETIME_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn()>>>> = RefCell::new(HashMap::new());
    static DBB_ACCEPT_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn()>>>> = RefCell::new(HashMap::new());
    static DBB_REJECT_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn()>>>> = RefCell::new(HashMap::new());
    static TRAY_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn()>>>> = RefCell::new(HashMap::new());
    static SHORTCUT_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn()>>>> = RefCell::new(HashMap::new());
}
extern "C" fn scrollbar_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn(i32)>> = SCROLLBAR_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    let v = ffi::scrollbar_value(w);
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(v))); }
}
extern "C" fn datetime_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn()>> = DATETIME_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())); }
}
extern "C" fn dbb_accept_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn()>> = DBB_ACCEPT_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())); }
}
extern "C" fn dbb_reject_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn()>> = DBB_REJECT_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())); }
}
extern "C" fn tray_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn()>> = TRAY_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())); }
}
extern "C" fn shortcut_trampoline(w: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn()>> = SHORTCUT_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())); }
}

pub struct QScrollBar { pub(crate) widget: QWidget }
impl QScrollBar {
    pub fn new(horizontal: bool) -> Self { Self { widget: QWidget::from_raw(ffi::scrollbar_new(horizontal)) } }
    pub fn set_range(&mut self, lo: i32, hi: i32) -> &mut Self { ffi::scrollbar_set_range(self.widget.raw, lo, hi); self }
    pub fn set_value(&mut self, v: i32) -> &mut Self { ffi::scrollbar_set_value(self.widget.raw, v); self }
    pub fn value(&self) -> i32 { ffi::scrollbar_value(self.widget.raw) }
    pub fn on_value_changed<F: Fn(i32) + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&SCROLLBAR_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_scrollbar_changed(self.widget.raw, Some(scrollbar_trampoline)); }
    }
}
impl Deref for QScrollBar { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QScrollBar { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QDateTimeEdit { pub(crate) widget: QWidget }
impl QDateTimeEdit {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::datetimeedit_new()) } }
    pub fn set_display_format(&mut self, fmt: &str) -> &mut Self { ffi::datetimeedit_set_display_format(self.widget.raw, fmt); self }
    pub fn datetime_iso(&self) -> String { ffi::datetimeedit_datetime_iso(self.widget.raw) }
    pub fn set_datetime_iso(&mut self, iso: &str) -> &mut Self { ffi::datetimeedit_set_datetime_iso(self.widget.raw, iso); self }
    pub fn set_calendar_popup(&mut self, on: bool) -> &mut Self { ffi::datetimeedit_set_calendar_popup(self.widget.raw, on); self }
    pub fn on_date_time_changed<F: Fn() + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&DATETIME_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_datetimeedit_changed(self.widget.raw, Some(datetime_trampoline)); }
    }
}
impl Deref for QDateTimeEdit { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QDateTimeEdit { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogButtonRole {
    AcceptRole = 0,
    RejectRole = 1,
    DestructiveRole = 2,
    ActionRole = 3,
    HelpRole = 4,
    YesRole = 5,
    NoRole = 6,
    ResetRole = 7,
    ApplyRole = 8,
}

pub struct QDialogButtonBox { pub(crate) widget: QWidget }
impl QDialogButtonBox {
    pub fn new() -> Self { Self { widget: QWidget::from_raw(ffi::dialogbuttonbox_new()) } }
    pub fn add_button(&mut self, text: &str, role: DialogButtonRole) -> QPushButton {
        let raw = ffi::dialogbuttonbox_add_button(self.widget.raw, text, role as i32);
        QPushButton { widget: QWidget::from_raw(raw) }
    }
    pub fn on_accepted<F: Fn() + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&DBB_ACCEPT_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_dialogbuttonbox_accepted(self.widget.raw, Some(dbb_accept_trampoline)); }
    }
    pub fn on_rejected<F: Fn() + 'static>(&self, slot: F) {
        let key = self.widget.raw as usize;
        let first = push_slot(&DBB_REJECT_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_dialogbuttonbox_rejected(self.widget.raw, Some(dbb_reject_trampoline)); }
    }
}
impl Deref for QDialogButtonBox { type Target = QWidget; fn deref(&self) -> &QWidget { &self.widget } }
impl DerefMut for QDialogButtonBox { fn deref_mut(&mut self) -> &mut QWidget { &mut self.widget } }

pub struct QSystemTrayIcon { raw: ffi::Widget }
impl QSystemTrayIcon {
    pub fn new(icon_path: &str) -> Self { Self { raw: ffi::systemtray_new(icon_path) } }
    pub fn set_icon(&mut self, icon_path: &str) -> &mut Self { ffi::systemtray_set_icon(self.raw, icon_path); self }
    pub fn set_tooltip(&mut self, t: &str) -> &mut Self { ffi::systemtray_set_tooltip(self.raw, t); self }
    pub fn show(&mut self) { ffi::systemtray_show(self.raw); }
    pub fn hide(&mut self) { ffi::systemtray_hide(self.raw); }
    pub fn is_visible(&self) -> bool { ffi::systemtray_is_visible(self.raw) }
    pub fn show_message(&mut self, title: &str, msg: &str, ms: i32) -> &mut Self { ffi::systemtray_show_message(self.raw, title, msg, ms); self }
    pub fn set_context_menu(&mut self, menu: &QMenu) -> &mut Self { ffi::systemtray_set_context_menu(self.raw, menu.widget.raw); self }
    pub fn is_available() -> bool { ffi::systemtray_is_available() }
    pub fn on_activated<F: Fn() + 'static>(&self, slot: F) {
        let key = self.raw as usize;
        let first = push_slot(&TRAY_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_systemtray_activated(self.raw, Some(tray_trampoline)); }
    }
}

pub struct QSettings { pub(crate) raw: ffi::Widget }
impl QSettings {
    pub fn new(org: &str, app: &str) -> Self { Self { raw: ffi::settings_new(org, app) } }
    pub fn set_string(&mut self, key: &str, val: &str) -> &mut Self { ffi::settings_set_string(self.raw, key, val); self }
    pub fn string(&self, key: &str) -> Option<String> { ffi::settings_get_string(self.raw, key) }
    pub fn set_int(&mut self, key: &str, val: i32) -> &mut Self { ffi::settings_set_int(self.raw, key, val); self }
    pub fn int(&self, key: &str, default: i32) -> i32 { ffi::settings_get_int(self.raw, key, default) }
    pub fn set_bool(&mut self, key: &str, val: bool) -> &mut Self { ffi::settings_set_bool(self.raw, key, val); self }
    pub fn bool(&self, key: &str, default: bool) -> bool { ffi::settings_get_bool(self.raw, key, default) }
    pub fn contains(&self, key: &str) -> bool { ffi::settings_contains(self.raw, key) }
    pub fn remove(&mut self, key: &str) -> &mut Self { ffi::settings_remove(self.raw, key); self }
    pub fn sync(&mut self) { ffi::settings_sync(self.raw); }
}

pub struct QShortcut { pub(crate) raw: ffi::Widget }
impl QShortcut {
    pub fn new(key: &str, parent: &QWidget) -> Self { Self { raw: ffi::shortcut_new(parent.raw, key) } }
    pub fn set_enabled(&mut self, on: bool) -> &mut Self { ffi::shortcut_set_enabled(self.raw, on); self }
    pub fn on_activated<F: Fn() + 'static>(&self, slot: F) {
        let key = self.raw as usize;
        let first = push_slot(&SHORTCUT_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_shortcut_activated(self.raw, Some(shortcut_trampoline)); }
    }
}

pub struct QFontDialog;
impl QFontDialog {
    pub fn get_font(parent: Option<&QWidget>, title: &str, initial: &QFont) -> Option<QFont> {
        let r = ffi::font_dialog_get_font(parent.map(|w| w.raw).unwrap_or(std::ptr::null_mut()), title,
            &initial.family, initial.point_size.round() as i32, initial.bold, initial.italic);
        r.map(|(family, point_size, bold, italic)| QFont { family, point_size: point_size as f32, bold, italic })
    }
}

impl QApplication {
    pub fn clipboard_text() -> String { ffi::clipboard_get_text() }
    pub fn clipboard_clear() { ffi::clipboard_clear(); }
    pub fn clipboard_has_text() -> bool { ffi::clipboard_has_text() }
}

// ---------------------------------------------------------------------------
// P2-1: custom paint + event hooks
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MouseEvent { pub x: f64, pub y: f64, pub global_x: f64, pub global_y: f64, pub button: i32, pub buttons: i32, pub modifiers: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WheelEvent { pub x: f64, pub y: f64, pub delta: i32, pub modifiers: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyEvent { pub key: i32, pub text: String, pub modifiers: i32, pub auto_repeat: bool }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResizeEvent { pub width: i32, pub height: i32 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QPen { pub color: QColor, pub width: i32 }
impl QPen {
    pub fn new(color: QColor) -> Self { Self { color, width: 1 } }
    pub fn width(mut self, w: f32) -> Self { self.width = (w * 100.0).round() as i32; self }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QBrush { pub color: QColor }
impl QBrush { pub fn solid(color: QColor) -> Self { Self { color } } }

impl QColor {
    pub fn argb(&self) -> u32 { ((self.a as u32) << 24) | ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32) }
    pub fn from_argb(v: u32) -> Self { Self { r: ((v >> 16) & 0xff) as u8, g: ((v >> 8) & 0xff) as u8, b: (v & 0xff) as u8, a: ((v >> 24) & 0xff) as u8 } }
}

pub struct QPainter { raw: *mut c_void }
impl QPainter {
    pub fn set_antialiasing(&self, on: bool) -> &Self { ffi::painter_set_antialiasing(self.raw, on); self }
    pub fn save(&self) -> &Self { ffi::painter_save(self.raw); self }
    pub fn restore(&self) -> &Self { ffi::painter_restore(self.raw); self }
    pub fn set_pen(&self, pen: &QPen) -> &Self { ffi::painter_set_pen_rgba(self.raw, pen.color.argb(), pen.width as f64 / 100.0); self }
    pub fn set_brush(&self, brush: &QBrush) -> &Self { ffi::painter_set_brush_rgba(self.raw, brush.color.argb()); self }
    pub fn set_no_pen(&self) -> &Self { ffi::painter_set_no_pen(self.raw); self }
    pub fn set_no_brush(&self) -> &Self { ffi::painter_set_no_brush(self.raw); self }
    pub fn draw_line(&self, x1: f64, y1: f64, x2: f64, y2: f64) -> &Self { ffi::painter_draw_line(self.raw, x1, y1, x2, y2); self }
    pub fn draw_rect(&self, r: &QRect) -> &Self { ffi::painter_draw_rect(self.raw, r.x as f64, r.y as f64, r.width as f64, r.height as f64); self }
    pub fn draw_rounded_rect(&self, r: &QRect, radius: f64) -> &Self {
        ffi::painter_draw_rounded_rect(self.raw, r.x as f64, r.y as f64, r.width as f64, r.height as f64, radius, radius); self
    }
    pub fn draw_ellipse(&self, r: &QRect) -> &Self { ffi::painter_draw_ellipse(self.raw, r.x as f64, r.y as f64, r.width as f64, r.height as f64); self }
    pub fn draw_text(&self, x: f64, y: f64, t: &str) -> &Self { ffi::painter_draw_text(self.raw, x, y, t); self }
    pub fn draw_text_center(&self, r: &QRect, t: &str) -> &Self { ffi::painter_draw_text_center(self.raw, r.x as f64, r.y as f64, r.width as f64, r.height as f64, t); self }
    pub fn draw_image(&self, path: &str, r: &QRect) -> &Self { ffi::painter_draw_image(self.raw, path, r.x as f64, r.y as f64, r.width as f64, r.height as f64); self }
    pub fn set_opacity(&self, o: f64) -> &Self { ffi::painter_set_opacity(self.raw, o); self }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DropEvent { pub x: f64, pub y: f64, pub text: String }

#[derive(Default)]
struct WidgetEventSlots {
    mouse_press: Vec<Rc<dyn Fn(MouseEvent)>>,
    mouse_release: Vec<Rc<dyn Fn(MouseEvent)>>,
    mouse_move: Vec<Rc<dyn Fn(MouseEvent)>>,
    double_click: Vec<Rc<dyn Fn(MouseEvent)>>,
    wheel: Vec<Rc<dyn Fn(WheelEvent)>>,
    key_press: Vec<Rc<dyn Fn(KeyEvent)>>,
    key_release: Vec<Rc<dyn Fn(KeyEvent)>>,
    focus_in: Vec<Rc<dyn Fn()>>,
    focus_out: Vec<Rc<dyn Fn()>>,
    resize: Vec<Rc<dyn Fn(ResizeEvent)>>,
    enter: Vec<Rc<dyn Fn()>>,
    leave: Vec<Rc<dyn Fn()>>,
    drag_enter: Vec<Rc<dyn Fn(DropEvent)>>,
    drag_move: Vec<Rc<dyn Fn(DropEvent)>>,
    drop: Vec<Rc<dyn Fn(DropEvent)>>,
}

thread_local! {
    static PAINT_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn(&QPainter)>>>> = RefCell::new(HashMap::new());
    static EVENT_SLOTS: RefCell<HashMap<usize, WidgetEventSlots>> = RefCell::new(HashMap::new());
    static EVENT_HOOKED: RefCell<HashSet<usize>> = RefCell::new(HashSet::new());
}

extern "C" fn paint_trampoline(w: *mut c_void, painter: *mut c_void) {
    let key = w as usize;
    let slots: Vec<Rc<dyn Fn(&QPainter)>> = PAINT_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    let p = QPainter { raw: painter };
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&p))); }
}

extern "C" fn event_trampoline(w: *mut c_void, ev: *mut c_void) {
    let key = w as usize;
    let kind = ffi::event_kind(ev);
    if kind == 1 || kind == 2 || kind == 3 || kind == 4 {
        let me = MouseEvent { x: ffi::mouse_event_x(ev), y: ffi::mouse_event_y(ev), global_x: ffi::mouse_event_global_x(ev), global_y: ffi::mouse_event_global_y(ev), button: ffi::mouse_event_button(ev), buttons: ffi::mouse_event_buttons(ev), modifiers: ffi::event_modifiers(ev) };
        let slots: Vec<Rc<dyn Fn(MouseEvent)>> = EVENT_SLOTS.with(|m| {
            let m = m.borrow();
            match m.get(&key) {
                Some(s) => match kind { 1 => s.mouse_press.clone(), 2 => s.mouse_release.clone(), 3 => s.mouse_move.clone(), _ => s.double_click.clone() },
                None => Vec::new(),
            }
        });
        for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(me.clone()))); }
    } else if kind == 5 {
        let we = WheelEvent { x: ffi::wheel_event_x(ev), y: ffi::wheel_event_y(ev), delta: ffi::wheel_event_delta(ev), modifiers: ffi::event_modifiers(ev) };
        let slots: Vec<Rc<dyn Fn(WheelEvent)>> = EVENT_SLOTS.with(|m| m.borrow().get(&key).map(|s| s.wheel.clone()).unwrap_or_default());
        for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(we.clone()))); }
    } else if kind == 6 || kind == 7 {
        let ke = KeyEvent { key: ffi::key_event_key(ev), text: ffi::key_event_text(ev), modifiers: ffi::event_modifiers(ev), auto_repeat: ffi::key_event_autorepeat(ev) };
        let slots: Vec<Rc<dyn Fn(KeyEvent)>> = EVENT_SLOTS.with(|m| {
            let m = m.borrow();
            match m.get(&key) { Some(s) => if kind == 6 { s.key_press.clone() } else { s.key_release.clone() }, None => Vec::new() }
        });
        for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(ke.clone()))); }
    } else if kind == 8 || kind == 9 {
        let slots: Vec<Rc<dyn Fn()>> = EVENT_SLOTS.with(|m| {
            let m = m.borrow();
            match m.get(&key) { Some(s) => if kind == 8 { s.focus_in.clone() } else { s.focus_out.clone() }, None => Vec::new() }
        });
        for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())); }
    } else if kind == 10 {
        let re = ResizeEvent { width: ffi::resize_event_width(ev), height: ffi::resize_event_height(ev) };
        let slots: Vec<Rc<dyn Fn(ResizeEvent)>> = EVENT_SLOTS.with(|m| m.borrow().get(&key).map(|s| s.resize.clone()).unwrap_or_default());
        for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(re.clone()))); }
    } else if kind == 11 || kind == 12 {
        let slots: Vec<Rc<dyn Fn()>> = EVENT_SLOTS.with(|m| {
            let m = m.borrow();
            match m.get(&key) { Some(s) => if kind == 11 { s.enter.clone() } else { s.leave.clone() }, None => Vec::new() }
        });
        for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())); }
    } else if kind == 13 || kind == 14 || kind == 15 {
        let de = DropEvent { x: ffi::drop_event_x(ev), y: ffi::drop_event_y(ev), text: ffi::drop_event_text(ev) };
        let slots: Vec<Rc<dyn Fn(DropEvent)>> = EVENT_SLOTS.with(|m| {
            let m = m.borrow();
            match m.get(&key) { Some(s) => if kind == 13 { s.drag_enter.clone() } else if kind == 14 { s.drag_move.clone() } else { s.drop.clone() }, None => Vec::new() }
        });
        for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(de.clone()))); }
    }
}

fn ensure_event_hook(key: usize) {
    let new = EVENT_HOOKED.with(|s| s.borrow_mut().insert(key));
    if new {
        ffi::watch_destroyed(key as *mut c_void);
        ffi::widget_install_event_hook(key as *mut c_void, Some(event_trampoline));
    }
}

impl QWidget {
    pub fn update(&self) -> &Self { ffi::widget_update(self.raw); self }
    pub fn set_mouse_tracking(&mut self, on: bool) -> &mut Self { ffi::widget_set_mouse_tracking(self.raw, on); self }
    /// Reparents this widget. Its lifetime is then tied to `parent`; handles become
    /// invalid when the parent is destroyed. Raw handles do not track lifetimes.
    pub fn set_parent(&mut self, parent: &QWidget) -> &mut Self { ffi::widget_set_parent(self.raw, parent.raw); self }
    pub fn on_paint<F: Fn(&QPainter) + 'static>(&self, slot: F) {
        if ffi::widget_set_paint_hook(self.raw, Some(paint_trampoline)) == 0 { panic!("on_paint is only supported on QWidget::new() (RqWidget)"); }
        ffi::watch_destroyed(self.raw as *mut c_void);
        PAINT_SLOTS.with(|m| m.borrow_mut().entry(self.raw as usize).or_default().push(Rc::new(slot)));
    }
    pub fn on_mouse_press<F: Fn(MouseEvent) + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().mouse_press.push(Rc::new(slot))); ensure_event_hook(key);
    }
    pub fn on_mouse_release<F: Fn(MouseEvent) + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().mouse_release.push(Rc::new(slot))); ensure_event_hook(key);
    }
    pub fn on_mouse_move<F: Fn(MouseEvent) + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().mouse_move.push(Rc::new(slot))); ensure_event_hook(key);
    }
    pub fn on_double_click<F: Fn(MouseEvent) + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().double_click.push(Rc::new(slot))); ensure_event_hook(key);
    }
    pub fn on_wheel<F: Fn(WheelEvent) + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().wheel.push(Rc::new(slot))); ensure_event_hook(key);
    }
    pub fn on_key_press<F: Fn(KeyEvent) + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().key_press.push(Rc::new(slot))); ensure_event_hook(key);
    }
    pub fn on_key_release<F: Fn(KeyEvent) + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().key_release.push(Rc::new(slot))); ensure_event_hook(key);
    }
    pub fn on_focus_in<F: Fn() + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().focus_in.push(Rc::new(slot))); ensure_event_hook(key);
    }
    pub fn on_focus_out<F: Fn() + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().focus_out.push(Rc::new(slot))); ensure_event_hook(key);
    }
    pub fn on_resize<F: Fn(ResizeEvent) + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().resize.push(Rc::new(slot))); ensure_event_hook(key);
    }
    pub fn on_enter<F: Fn() + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().enter.push(Rc::new(slot))); ensure_event_hook(key);
    }
    pub fn on_leave<F: Fn() + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().leave.push(Rc::new(slot))); ensure_event_hook(key);
    }
}

// ---------------------------------------------------------------------------
// P2-2: QPropertyAnimation
// ---------------------------------------------------------------------------

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Easing {
    Linear = 0,
    InQuad = 1,
    OutQuad = 2,
    InOutQuad = 3,
    InCubic = 4,
    OutCubic = 5,
    InOutCubic = 6,
}

thread_local! {
    static PROP_ANIM_FINISHED_SLOTS: RefCell<HashMap<usize, Vec<Rc<dyn Fn()>>>> = RefCell::new(HashMap::new());
}
extern "C" fn prop_anim_finished_trampoline(a: *mut c_void) {
    let key = a as usize;
    let slots: Vec<Rc<dyn Fn()>> = PROP_ANIM_FINISHED_SLOTS.with(|m| m.borrow().get(&key).cloned().unwrap_or_default());
    for f in slots { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())); }
}

pub struct QPropertyAnimation { raw: ffi::Widget }
impl QPropertyAnimation {
    pub fn new(target: &QWidget, property: &str) -> Self { Self { raw: ffi::property_animation_new(target.raw, property) } }
    pub fn set_duration(&mut self, ms: i32) -> &mut Self { ffi::property_animation_set_duration(self.raw, ms); self }
    pub fn set_easing(&mut self, e: Easing) -> &mut Self { ffi::property_animation_set_easing(self.raw, e as i32); self }
    pub fn set_start_geometry(&mut self, r: &QRect) -> &mut Self { ffi::property_animation_set_start_geometry(self.raw, r.x, r.y, r.width, r.height); self }
    pub fn set_end_geometry(&mut self, r: &QRect) -> &mut Self { ffi::property_animation_set_end_geometry(self.raw, r.x, r.y, r.width, r.height); self }
    pub fn set_start_double(&mut self, v: f64) -> &mut Self { ffi::property_animation_set_start_double(self.raw, v); self }
    pub fn set_end_double(&mut self, v: f64) -> &mut Self { ffi::property_animation_set_end_double(self.raw, v); self }
    pub fn start(&mut self) -> &mut Self { ffi::property_animation_start(self.raw); self }
    pub fn stop(&mut self) -> &mut Self { ffi::property_animation_stop(self.raw); self }
    pub fn set_loop_count(&mut self, n: i32) -> &mut Self { ffi::property_animation_set_loop_count(self.raw, n); self }
    pub fn on_finished<F: Fn() + 'static>(&self, slot: F) {
        let key = self.raw as usize;
        let first = push_slot(&PROP_ANIM_FINISHED_SLOTS, key, Rc::new(slot));
        if first { ffi::connect_property_animation_finished(self.raw, Some(prop_anim_finished_trampoline)); }
    }
}

// ---------------------------------------------------------------------------
// P2-3: QPainterPath, QLinearGradient, FocusPolicy, opacity effect
// ---------------------------------------------------------------------------

pub struct QPainterPath { raw: *mut c_void }
impl QPainterPath {
    pub fn new() -> Self { Self { raw: ffi::path_new() } }
    pub fn move_to(&mut self, x: f64, y: f64) -> &mut Self { ffi::path_move_to(self.raw, x, y); self }
    pub fn line_to(&mut self, x: f64, y: f64) -> &mut Self { ffi::path_line_to(self.raw, x, y); self }
    pub fn quad_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) -> &mut Self { ffi::path_quad_to(self.raw, cx, cy, x, y); self }
    pub fn cubic_to(&mut self, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) -> &mut Self { ffi::path_cubic_to(self.raw, c1x, c1y, c2x, c2y, x, y); self }
    pub fn close_subpath(&mut self) -> &mut Self { ffi::path_close(self.raw); self }
    pub fn add_rect(&mut self, x: f64, y: f64, w: f64, h: f64) -> &mut Self { ffi::path_add_rect(self.raw, x, y, w, h); self }
    pub fn add_rounded_rect(&mut self, x: f64, y: f64, w: f64, h: f64, rx: f64, ry: f64) -> &mut Self { ffi::path_add_rounded_rect(self.raw, x, y, w, h, rx, ry); self }
    pub fn add_ellipse(&mut self, x: f64, y: f64, w: f64, h: f64) -> &mut Self { ffi::path_add_ellipse(self.raw, x, y, w, h); self }
}
impl Drop for QPainterPath { fn drop(&mut self) { ffi::path_delete(self.raw); } }

pub struct QLinearGradient { raw: *mut c_void }
impl QLinearGradient {
    pub fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self { Self { raw: ffi::linear_gradient_new(x1, y1, x2, y2) } }
    pub fn set_color_at(&mut self, pos: f64, color: QColor) -> &mut Self { ffi::linear_gradient_set_color_at(self.raw, pos, color.argb()); self }
}
impl Drop for QLinearGradient { fn drop(&mut self) { ffi::linear_gradient_delete(self.raw); } }

impl QPainter {
    pub fn set_brush_gradient(&self, g: &QLinearGradient) -> &Self { ffi::painter_set_brush_gradient(self.raw, g.raw); self }
    pub fn draw_path(&self, path: &QPainterPath) -> &Self { ffi::painter_draw_path(self.raw, path.raw); self }
    pub fn fill_path(&self, path: &QPainterPath) -> &Self { ffi::painter_fill_path(self.raw, path.raw); self }
}

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusPolicy {
    NoFocus = 0,
    TabFocus = 1,
    ClickFocus = 2,
    StrongFocus = 11,
    WheelFocus = 15,
}

impl QWidget {
    pub fn set_focus_policy(&mut self, p: FocusPolicy) -> &mut Self { ffi::widget_set_focus_policy(self.raw, p as i32); self }
    pub fn set_focus(&mut self) -> &mut Self { ffi::widget_set_focus(self.raw); self }
    pub fn has_focus(&self) -> bool { ffi::widget_has_focus(self.raw) }
    pub fn set_opacity_effect(&mut self, opacity: f64) -> &mut Self { ffi::widget_set_opacity_effect(self.raw, opacity); self }
    pub fn clear_opacity_effect(&mut self) -> &mut Self { ffi::widget_clear_opacity_effect(self.raw); self }
}

// ---------------------------------------------------------------------------
// P2-4: QImage / QPixmap / QIcon
// ---------------------------------------------------------------------------

pub struct QImage { raw: *mut c_void }
impl QImage {
    pub fn from_file(path: &str) -> Option<Self> { let r = ffi::image_from_file(path); if r.is_null() { None } else { Some(Self { raw: r }) } }
    pub fn new(width: i32, height: i32) -> Self { Self { raw: ffi::image_new(width, height) } }
    pub fn is_null(&self) -> bool { ffi::image_is_null(self.raw) }
    pub fn width(&self) -> i32 { ffi::image_width(self.raw) }
    pub fn height(&self) -> i32 { ffi::image_height(self.raw) }
    pub fn fill(&mut self, color: QColor) -> &mut Self { ffi::image_fill(self.raw, color.argb()); self }
    pub fn scaled(&self, width: i32, height: i32, smooth: bool) -> Self { Self { raw: ffi::image_scaled(self.raw, width, height, smooth) } }
    pub fn save(&self, path: &str) -> bool { ffi::image_save(self.raw, path) }
}
impl Drop for QImage { fn drop(&mut self) { ffi::image_delete(self.raw); } }

pub struct QPixmap { raw: *mut c_void }
impl QPixmap {
    pub fn from_file(path: &str) -> Option<Self> { let r = ffi::pixmap_from_file(path); if r.is_null() { None } else { Some(Self { raw: r }) } }
    pub fn from_image(img: &QImage) -> Option<Self> { let r = ffi::pixmap_from_image(img.raw); if r.is_null() { None } else { Some(Self { raw: r }) } }
    pub fn is_null(&self) -> bool { ffi::pixmap_is_null(self.raw) }
    pub fn width(&self) -> i32 { ffi::pixmap_width(self.raw) }
    pub fn height(&self) -> i32 { ffi::pixmap_height(self.raw) }
    pub fn scaled(&self, width: i32, height: i32, smooth: bool) -> Self { Self { raw: ffi::pixmap_scaled(self.raw, width, height, smooth) } }
    pub fn save(&self, path: &str) -> bool { ffi::pixmap_save(self.raw, path) }
}
impl Drop for QPixmap { fn drop(&mut self) { ffi::pixmap_delete(self.raw); } }

pub struct QIcon { raw: *mut c_void }
impl QIcon {
    pub fn from_file(path: &str) -> Self { Self { raw: ffi::icon_from_file(path) } }
    pub fn is_null(&self) -> bool { ffi::icon_is_null(self.raw) }
}
impl Drop for QIcon { fn drop(&mut self) { ffi::icon_delete(self.raw); } }

impl QPainter {
    pub fn draw_qimage(&self, img: &QImage, r: &QRect) -> &Self { ffi::painter_draw_qimage(self.raw, img.raw, r.x as f64, r.y as f64, r.width as f64, r.height as f64); self }
    pub fn draw_pixmap(&self, pm: &QPixmap, r: &QRect) -> &Self { ffi::painter_draw_pixmap(self.raw, pm.raw, r.x as f64, r.y as f64, r.width as f64, r.height as f64); self }
}

impl QWidget {
    pub fn set_window_icon_obj(&mut self, icon: &QIcon) -> &mut Self { ffi::widget_set_window_icon_obj(self.raw, icon.raw); self }
}

impl QWidget {
    pub fn set_accept_drops(&mut self, on: bool) -> &mut Self { ffi::widget_set_accept_drops(self.raw, on); self }
    pub fn start_drag_text(&self, text: &str) -> i32 { ffi::widget_start_drag_text(self.raw, text) }
    pub fn on_drag_enter<F: Fn(DropEvent) + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().drag_enter.push(Rc::new(slot))); ensure_event_hook(key);
    }
    pub fn on_drag_move<F: Fn(DropEvent) + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().drag_move.push(Rc::new(slot))); ensure_event_hook(key);
    }
    pub fn on_drop<F: Fn(DropEvent) + 'static>(&self, slot: F) {
        let key = self.raw as usize; EVENT_SLOTS.with(|m| m.borrow_mut().entry(key).or_default().drop.push(Rc::new(slot))); ensure_event_hook(key);
    }
}

// ---------------------------------------------------------------------------
// locale / color scheme / local hour
// ---------------------------------------------------------------------------

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorScheme { Unknown = 0, Light = 1, Dark = 2 }

impl QApplication {
    pub fn system_language() -> String { ffi::locale_system_ui_language() }
    pub fn color_scheme() -> ColorScheme {
        match ffi::style_hints_color_scheme() { 1 => ColorScheme::Light, 2 => ColorScheme::Dark, _ => ColorScheme::Unknown }
    }
    pub fn current_hour() -> i32 { ffi::current_hour() }
}

// ---------------------------------------------------------------------------
// frameless window support
// ---------------------------------------------------------------------------

pub const WINDOW_FLAG_FRAMELESS: i32 = 0x00000800;
pub const WINDOW_FLAG_STAYS_ON_TOP: i32 = 0x00040000;
pub const WINDOW_FLAG_TRANSPARENT_FOR_INPUT: i32 = 0x00080000;
pub const WINDOW_FLAG_DOES_NOT_ACCEPT_FOCUS: i32 = 0x00200000;
pub const WINDOW_FLAG_NO_DROP_SHADOW: i32 = 0x40000000;
pub const WINDOW_FLAG_EXPANDED_CLIENT_AREA: i32 = 0x00400000;
pub const WINDOW_FLAG_NO_TITLEBAR_BACKGROUND: i32 = 0x00800000;

pub const EDGE_TOP: i32 = 0x1;
pub const EDGE_LEFT: i32 = 0x2;
pub const EDGE_RIGHT: i32 = 0x4;
pub const EDGE_BOTTOM: i32 = 0x8;

impl QWidget {
    pub fn set_window_flag(&mut self, flag: i32, on: bool) -> &mut Self { ffi::widget_set_window_flag(self.raw, flag, on); self }
    pub fn set_frameless(&mut self, on: bool) -> &mut Self { self.set_window_flag(WINDOW_FLAG_FRAMELESS, on) }
    pub fn set_translucent_background(&mut self, on: bool) -> &mut Self { ffi::widget_set_translucent_background(self.raw, on); self }
    pub fn start_system_move(&self) -> bool { ffi::widget_start_system_move(self.raw) }
    pub fn start_system_resize(&self, edges: i32) -> bool { ffi::widget_start_system_resize(self.raw, edges) }
}

impl QWidget {
    /// macOS only: hide the native title text and traffic-light buttons while keeping the native titled window shape (rounded corners, shadow). No-op on other platforms.
    pub fn hide_macos_titlebar_chrome(&mut self) -> &mut Self { ffi::widget_hide_macos_titlebar_chrome(self.raw); self }
}

// Called from C++ (QObject::destroyed) to drop all Rust closures registered for this object.
#[no_mangle]
pub extern "C" fn rq_rust_forget_object(obj: *mut c_void) {
    let key = obj as usize;
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        CLICK_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        TEXT_EDITED_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        TEXT_CHANGED_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        TOGGLED_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        SPIN_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        COMBO_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        TAB_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        ACTION_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        RADIO_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        SLIDER_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        DOUBLESPIN_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        TEXTEDIT_CHANGED_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        LISTWIDGET_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        TABLEWIDGET_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        SCROLLBAR_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        DATETIME_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        DBB_ACCEPT_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        DBB_REJECT_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        TRAY_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        SHORTCUT_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        PAINT_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        EVENT_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        PROP_ANIM_FINISHED_SLOTS.with(|t| { t.borrow_mut().remove(&key); });
        EVENT_HOOKED.with(|t| { t.borrow_mut().remove(&key); });
    }));
}
