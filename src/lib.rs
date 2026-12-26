#![allow(non_camel_case_types)]
//! Minimal self-contained Qt6 Widgets binding used by the Rust demo.
//! Only the classes/methods that WebTool needs are exposed.

use std::ffi::{c_char, c_void, CStr, CString};

pub mod facade;
pub use facade::*;
use std::ptr;

pub type Widget = *mut c_void;
pub type Layout = *mut c_void;
pub type Cb = Option<extern "C" fn(*mut c_void)>;

fn cs(s: &str) -> CString { CString::new(s).unwrap_or_else(|_| CString::new("").unwrap()) }

pub fn app_init() { unsafe { rq_app_init() } }
pub fn app_exec() -> i32 { unsafe { rq_app_exec() } }
pub fn app_quit() { unsafe { rq_app_quit() } }
pub fn app_set_name(name: &str) { unsafe { rq_app_set_name(cs(name).as_ptr()) } }
pub fn app_set_org(name: &str) { unsafe { rq_app_set_org(cs(name).as_ptr()) } }
pub fn app_set_style_sheet(css: &str) { unsafe { rq_app_set_style_sheet(cs(css).as_ptr()) } }
pub fn app_set_style(style: &str) { unsafe { rq_app_set_style(cs(style).as_ptr()) } }
pub fn app_set_icon(path: &str) { unsafe { rq_app_set_icon(cs(path).as_ptr()) } }
pub fn clipboard_set_text(text: &str) { unsafe { rq_clipboard_set_text(cs(text).as_ptr()) } }
pub fn timer_single_shot(ms: i32, cb: Cb, ctx: *mut c_void) { unsafe { rq_timer_single_shot(ms, cb, ctx) } }

pub fn widget_new() -> Widget { unsafe { rq_widget_new() } }
pub fn widget_show(w: Widget) { unsafe { rq_widget_show(w) } }
pub fn widget_hide(w: Widget) { unsafe { rq_widget_hide(w) } }
pub fn widget_resize(w: Widget, width: i32, height: i32) { unsafe { rq_widget_resize(w, width, height) } }
pub fn widget_move(w: Widget, x: i32, y: i32) { unsafe { rq_widget_move(w, x, y) } }
pub fn widget_set_window_title(w: Widget, t: &str) { unsafe { rq_widget_set_window_title(w, cs(t).as_ptr()) } }
pub fn widget_set_object_name(w: Widget, n: &str) { unsafe { rq_widget_set_object_name(w, cs(n).as_ptr()) } }
pub fn widget_set_style_sheet(w: Widget, ss: &str) { unsafe { rq_widget_set_style_sheet(w, cs(ss).as_ptr()) } }
pub fn widget_set_enabled(w: Widget, on: bool) { unsafe { rq_widget_set_enabled(w, on as i32) } }
pub fn widget_set_fixed_width(w: Widget, v: i32) { unsafe { rq_widget_set_fixed_width(w, v) } }
pub fn widget_set_fixed_height(w: Widget, v: i32) { unsafe { rq_widget_set_fixed_height(w, v) } }
pub fn widget_set_min_width(w: Widget, v: i32) { unsafe { rq_widget_set_min_width(w, v) } }
pub fn widget_set_min_height(w: Widget, v: i32) { unsafe { rq_widget_set_min_height(w, v) } }
pub fn widget_set_max_width(w: Widget, v: i32) { unsafe { rq_widget_set_max_width(w, v) } }
pub fn widget_set_property_bool(w: Widget, name: &str, value: bool) { unsafe { rq_widget_set_property_bool(w, cs(name).as_ptr(), value as i32) } }
pub fn widget_set_tooltip(w: Widget, t: &str) { unsafe { rq_widget_set_tooltip(w, cs(t).as_ptr()) } }
pub fn widget_set_layout(w: Widget, l: Layout) { unsafe { rq_widget_set_layout(w, l) } }

pub fn vbox_new() -> Layout { unsafe { rq_vbox_new() } }
pub fn hbox_new() -> Layout { unsafe { rq_hbox_new() } }
pub fn grid_new() -> Layout { unsafe { rq_grid_new() } }
pub fn layout_set_margins(l: Layout, a: i32, b: i32, c: i32, d: i32) { unsafe { rq_layout_set_margins(l, a, b, c, d) } }
pub fn layout_set_spacing(l: Layout, s: i32) { unsafe { rq_layout_set_spacing(l, s) } }
pub fn layout_add_widget(l: Layout, w: Widget) { unsafe { rq_layout_add_widget(l, w) } }
pub fn layout_add_layout(l: Layout, sub: Layout) { unsafe { rq_layout_add_layout(l, sub) } }
pub fn layout_add_stretch(l: Layout) { unsafe { rq_layout_add_stretch(l) } }
pub fn layout_add_spacing(l: Layout, s: i32) { unsafe { rq_layout_add_spacing(l, s) } }
pub fn grid_add_widget(l: Layout, w: Widget, row: i32, col: i32, rs: i32, cs: i32) { unsafe { rq_grid_add_widget(l, w, row, col, rs, cs) } }
pub fn grid_set_column_stretch(l: Layout, col: i32, stretch: i32) { unsafe { rq_grid_set_column_stretch(l, col, stretch) } }
pub fn grid_set_row_stretch(l: Layout, row: i32, stretch: i32) { unsafe { rq_grid_set_row_stretch(l, row, stretch) } }

pub fn label_new(text: &str) -> Widget { unsafe { rq_label_new(cs(text).as_ptr()) } }
pub fn label_set_text(w: Widget, t: &str) { unsafe { rq_label_set_text(w, cs(t).as_ptr()) } }
pub fn label_text(w: Widget) -> String { unsafe { take_string(rq_label_text(w)) } }
pub fn label_set_word_wrap(w: Widget, on: bool) { unsafe { rq_label_set_word_wrap(w, on as i32) } }
pub fn label_set_center(w: Widget, on: bool) { unsafe { rq_label_set_center(w, on as i32) } }
pub fn label_set_pixmap(w: Widget, path: &str, ww: i32, hh: i32) { unsafe { rq_label_set_pixmap(w, cs(path).as_ptr(), ww, hh) } }

pub fn button_new(text: &str) -> Widget { unsafe { rq_button_new(cs(text).as_ptr()) } }
pub fn button_set_text(w: Widget, t: &str) { unsafe { rq_button_set_text(w, cs(t).as_ptr()) } }
pub fn button_set_icon(w: Widget, path: &str, size: i32) { unsafe { rq_button_set_icon(w, cs(path).as_ptr(), size) } }
pub fn connect_clicked(w: Widget, cb: Cb) { unsafe { rq_connect_clicked(w, cb) } }

pub fn lineedit_new() -> Widget { unsafe { rq_lineedit_new() } }
pub fn lineedit_set_text(w: Widget, t: &str) { unsafe { rq_lineedit_set_text(w, cs(t).as_ptr()) } }
pub fn lineedit_text(w: Widget) -> String { unsafe { take_string(rq_lineedit_text(w)) } }
pub fn lineedit_set_placeholder(w: Widget, t: &str) { unsafe { rq_lineedit_set_placeholder(w, cs(t).as_ptr()) } }
pub fn lineedit_select_all(w: Widget) { unsafe { rq_lineedit_select_all(w) } }
pub fn lineedit_clear(w: Widget) { unsafe { rq_lineedit_clear(w) } }
pub fn connect_text_edited(w: Widget, cb: Cb) { unsafe { rq_connect_text_edited(w, cb) } }
pub fn connect_text_changed(w: Widget, cb: Cb) { unsafe { rq_connect_text_changed(w, cb) } }

pub fn plaintext_new() -> Widget { unsafe { rq_plaintext_new() } }
pub fn plaintext_set_text(w: Widget, t: &str) { unsafe { rq_plaintext_set_text(w, cs(t).as_ptr()) } }
pub fn plaintext_append(w: Widget, t: &str) { unsafe { rq_plaintext_append(w, cs(t).as_ptr()) } }
pub fn plaintext_text(w: Widget) -> String { unsafe { take_string(rq_plaintext_text(w)) } }
pub fn plaintext_set_read_only(w: Widget, on: bool) { unsafe { rq_plaintext_set_read_only(w, on as i32) } }
pub fn plaintext_set_max_block_count(w: Widget, n: i32) { unsafe { rq_plaintext_set_max_block_count(w, n) } }
pub fn plaintext_scroll_bottom(w: Widget) { unsafe { rq_plaintext_scroll_bottom(w) } }

unsafe fn take_string(p: *mut c_char) -> String {
    if p.is_null() { return String::new(); }
    let s = CStr::from_ptr(p).to_string_lossy().into_owned();
    rq_free(p as *mut c_void);
    s
}

pub fn qt_dir() -> &'static str { option_env!("RUST_QT_DIR").or(option_env!("WEBTOOL_QT_DIR")).unwrap_or("") }

extern "C" {
    fn rq_app_init();
    fn rq_app_exec() -> i32;
    fn rq_app_quit();
    fn rq_app_set_name(name: *const c_char);
    fn rq_app_set_org(name: *const c_char);
    fn rq_app_set_style_sheet(css: *const c_char);
    fn rq_app_set_style(name: *const c_char);
    fn rq_app_set_icon(path: *const c_char);
    fn rq_free(p: *mut c_void);
    fn rq_clipboard_set_text(text: *const c_char);
    fn rq_timer_single_shot(ms: i32, cb: Cb, ctx: *mut c_void);

    fn rq_widget_new() -> Widget;
    fn rq_widget_show(w: Widget);
    fn rq_widget_hide(w: Widget);
    fn rq_widget_resize(w: Widget, ww: i32, hh: i32);
    fn rq_widget_move(w: Widget, x: i32, y: i32);
    fn rq_widget_set_window_title(w: Widget, t: *const c_char);
    fn rq_widget_set_object_name(w: Widget, n: *const c_char);
    fn rq_widget_set_style_sheet(w: Widget, ss: *const c_char);
    fn rq_widget_set_enabled(w: Widget, on: i32);
    fn rq_widget_set_fixed_width(w: Widget, v: i32);
    fn rq_widget_set_fixed_height(w: Widget, v: i32);
    fn rq_widget_set_min_width(w: Widget, v: i32);
    fn rq_widget_set_min_height(w: Widget, v: i32);
    fn rq_widget_set_max_width(w: Widget, v: i32);
    fn rq_widget_set_property_bool(w: Widget, name: *const c_char, value: i32);
    fn rq_widget_set_tooltip(w: Widget, t: *const c_char);
    fn rq_widget_set_layout(w: Widget, l: Layout);

    fn rq_vbox_new() -> Layout;
    fn rq_hbox_new() -> Layout;
    fn rq_grid_new() -> Layout;
    fn rq_layout_set_margins(l: Layout, a: i32, b: i32, c: i32, d: i32);
    fn rq_layout_set_spacing(l: Layout, s: i32);
    fn rq_layout_add_widget(l: Layout, w: Widget);
    fn rq_layout_add_layout(l: Layout, sub: Layout);
    fn rq_layout_add_stretch(l: Layout);
    fn rq_layout_add_spacing(l: Layout, s: i32);
    fn rq_grid_add_widget(l: Layout, w: Widget, row: i32, col: i32, rs: i32, cs: i32);
    fn rq_grid_set_column_stretch(l: Layout, col: i32, stretch: i32);
    fn rq_grid_set_row_stretch(l: Layout, row: i32, stretch: i32);

    fn rq_label_new(text: *const c_char) -> Widget;
    fn rq_label_set_text(w: Widget, t: *const c_char);
    fn rq_label_text(w: Widget) -> *mut c_char;
    fn rq_label_set_word_wrap(w: Widget, on: i32);
    fn rq_label_set_center(w: Widget, on: i32);
    fn rq_label_set_pixmap(w: Widget, path: *const c_char, ww: i32, hh: i32);

    fn rq_button_new(text: *const c_char) -> Widget;
    fn rq_button_set_text(w: Widget, t: *const c_char);
    fn rq_button_set_icon(w: Widget, path: *const c_char, size: i32);
    fn rq_connect_clicked(w: Widget, cb: Cb);

    fn rq_lineedit_new() -> Widget;
    fn rq_lineedit_set_text(w: Widget, t: *const c_char);
    fn rq_lineedit_text(w: Widget) -> *mut c_char;
    fn rq_lineedit_set_placeholder(w: Widget, t: *const c_char);
    fn rq_lineedit_select_all(w: Widget);
    fn rq_lineedit_clear(w: Widget);
    fn rq_connect_text_edited(w: Widget, cb: Cb);
    fn rq_connect_text_changed(w: Widget, cb: Cb);

    fn rq_plaintext_new() -> Widget;
    fn rq_plaintext_set_text(w: Widget, t: *const c_char);
    fn rq_plaintext_append(w: Widget, t: *const c_char);
    fn rq_plaintext_text(w: Widget) -> *mut c_char;
    fn rq_plaintext_set_read_only(w: Widget, on: i32);
    fn rq_plaintext_set_max_block_count(w: Widget, n: i32);
    fn rq_plaintext_scroll_bottom(w: Widget);
}

pub fn checkbox_new(text: &str) -> Widget { unsafe { rq_checkbox_new(cs(text).as_ptr()) } }
pub fn checkbox_checked(w: Widget) -> bool { unsafe { rq_checkbox_checked(w) != 0 } }
pub fn checkbox_set_checked(w: Widget, on: bool) { unsafe { rq_checkbox_set_checked(w, on as i32) } }
pub fn checkbox_set_text(w: Widget, t: &str) { unsafe { rq_checkbox_set_text(w, cs(t).as_ptr()) } }
pub fn connect_toggled(w: Widget, cb: Cb) { unsafe { rq_connect_toggled(w, cb) } }

pub fn spin_new(lo: i32, hi: i32, value: i32) -> Widget { unsafe { rq_spin_new(lo, hi, value) } }
pub fn spin_value(w: Widget) -> i32 { unsafe { rq_spin_value(w) } }
pub fn spin_set_value(w: Widget, v: i32) { unsafe { rq_spin_set_value(w, v) } }
pub fn connect_spin_changed(w: Widget, cb: Cb) { unsafe { rq_connect_spin_changed(w, cb) } }

pub fn combo_new() -> Widget { unsafe { rq_combo_new() } }
pub fn combo_add_item(w: Widget, text: &str) { unsafe { rq_combo_add_item(w, cs(text).as_ptr()) } }
pub fn combo_clear(w: Widget) { unsafe { rq_combo_clear(w) } }
pub fn combo_count(w: Widget) -> i32 { unsafe { rq_combo_count(w) } }
pub fn combo_index(w: Widget) -> i32 { unsafe { rq_combo_index(w) } }
pub fn combo_set_index(w: Widget, i: i32) { unsafe { rq_combo_set_index(w, i) } }
pub fn combo_text(w: Widget) -> String { unsafe { take_string(rq_combo_text(w)) } }
pub fn combo_set_editable(w: Widget, on: bool) { unsafe { rq_combo_set_editable(w, on as i32) } }
pub fn connect_combo_changed(w: Widget, cb: Cb) { unsafe { rq_connect_combo_changed(w, cb) } }
pub fn combo_set_popup_animation(w: Widget, on: bool) { unsafe { rq_combo_set_popup_animation(w, on as i32) } }

pub fn tabwidget_new() -> Widget { unsafe { rq_tabwidget_new() } }
pub fn tabwidget_add_tab(w: Widget, page: Widget, title: &str) -> i32 { unsafe { rq_tabwidget_add_tab(w, page, cs(title).as_ptr()) } }
pub fn tabwidget_index(w: Widget) -> i32 { unsafe { rq_tabwidget_index(w) } }
pub fn tabwidget_set_index(w: Widget, i: i32) { unsafe { rq_tabwidget_set_index(w, i) } }
pub fn connect_tab_changed(w: Widget, cb: Cb) { unsafe { rq_connect_tab_changed(w, cb) } }

pub fn stacked_new() -> Widget { unsafe { rq_stacked_new() } }
pub fn stacked_add(w: Widget, page: Widget) -> i32 { unsafe { rq_stacked_add(w, page) } }
pub fn stacked_index(w: Widget) -> i32 { unsafe { rq_stacked_index(w) } }
pub fn stacked_set_index(w: Widget, i: i32) { unsafe { rq_stacked_set_index(w, i) } }

pub fn scroll_new() -> Widget { unsafe { rq_scroll_new() } }
pub fn scroll_set_widget(s: Widget, w: Widget) { unsafe { rq_scroll_set_widget(s, w) } }
pub fn frame_new() -> Widget { unsafe { rq_frame_new() } }

extern "C" {
    fn rq_checkbox_new(text: *const c_char) -> Widget;
    fn rq_checkbox_checked(w: Widget) -> i32;
    fn rq_checkbox_set_checked(w: Widget, on: i32);
    fn rq_checkbox_set_text(w: Widget, t: *const c_char);
    fn rq_connect_toggled(w: Widget, cb: Cb);
    fn rq_spin_new(lo: i32, hi: i32, value: i32) -> Widget;
    fn rq_spin_value(w: Widget) -> i32;
    fn rq_spin_set_value(w: Widget, v: i32);
    fn rq_connect_spin_changed(w: Widget, cb: Cb);
    fn rq_combo_new() -> Widget;
    fn rq_combo_add_item(w: Widget, text: *const c_char);
    fn rq_combo_clear(w: Widget);
    fn rq_combo_count(w: Widget) -> i32;
    fn rq_combo_index(w: Widget) -> i32;
    fn rq_combo_set_index(w: Widget, i: i32);
    fn rq_combo_text(w: Widget) -> *mut c_char;
    fn rq_combo_set_editable(w: Widget, on: i32);
    fn rq_connect_combo_changed(w: Widget, cb: Cb);
    fn rq_combo_set_popup_animation(w: Widget, on: i32);
    fn rq_tabwidget_new() -> Widget;
    fn rq_tabwidget_add_tab(w: Widget, page: Widget, title: *const c_char) -> i32;
    fn rq_tabwidget_index(w: Widget) -> i32;
    fn rq_tabwidget_set_index(w: Widget, i: i32);
    fn rq_connect_tab_changed(w: Widget, cb: Cb);
    fn rq_stacked_new() -> Widget;
    fn rq_stacked_add(w: Widget, page: Widget) -> i32;
    fn rq_stacked_index(w: Widget) -> i32;
    fn rq_stacked_set_index(w: Widget, i: i32);
    fn rq_scroll_new() -> Widget;
    fn rq_scroll_set_widget(s: Widget, w: Widget);
    fn rq_frame_new() -> Widget;
}
pub fn animation_set_speed(speed: f32) { unsafe { rq_animation_set_speed(speed as f64) } }
pub fn animation_duration_ms(base_ms: i32) -> i32 { unsafe { rq_animation_duration_ms(base_ms) } }
pub fn combo_set_use_global_animation(w: Widget, on: bool) { unsafe { rq_combo_set_use_global_animation(w, on as i32) } }
pub fn combo_set_close_animation(w: Widget, on: bool) { unsafe { rq_combo_set_close_animation(w, on as i32) } }
pub fn combo_set_max_visible_items(w: Widget, n: i32) { unsafe { rq_combo_set_max_visible_items(w, n) } }
pub fn combo_set_scrollbar_policy(w: Widget, p: i32) { unsafe { rq_combo_set_scrollbar_policy(w, p) } }
pub fn combo_set_item_hover_effect(w: Widget, on: bool) { unsafe { rq_combo_set_item_hover_effect(w, on as i32) } }

extern "C" {
    fn rq_animation_set_speed(speed: f64);
    fn rq_animation_duration_ms(base_ms: i32) -> i32;
    fn rq_combo_set_use_global_animation(w: Widget, on: i32);
    fn rq_combo_set_close_animation(w: Widget, on: i32);
    fn rq_combo_set_max_visible_items(w: Widget, n: i32);
    fn rq_combo_set_scrollbar_policy(w: Widget, p: i32);
    fn rq_combo_set_item_hover_effect(w: Widget, on: i32);
}