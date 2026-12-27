#![allow(non_camel_case_types)]
//! Minimal self-contained Qt6 Widgets binding used by the Rust demo.
//! Only the classes/methods that WebTool needs are exposed.

use std::ffi::{c_char, c_void, CStr, CString};

pub mod facade;
pub use facade::*;

pub(crate) type Widget = *mut c_void;
pub(crate) type Layout = *mut c_void;
pub(crate) type Cb = Option<extern "C" fn(*mut c_void)>;
pub(crate) type Cb2 = Option<extern "C" fn(*mut c_void, *mut c_void)>;

fn cs(s: &str) -> CString { CString::new(s).unwrap_or_else(|_| CString::new("").unwrap()) }

pub(crate) fn app_init() { unsafe { rq_app_init() } }
pub(crate) fn app_exec() -> i32 { unsafe { rq_app_exec() } }
pub(crate) fn app_quit() { unsafe { rq_app_quit() } }
pub(crate) fn app_set_name(name: &str) { unsafe { rq_app_set_name(cs(name).as_ptr()) } }
pub(crate) fn app_set_org(name: &str) { unsafe { rq_app_set_org(cs(name).as_ptr()) } }
pub(crate) fn app_set_style_sheet(css: &str) { unsafe { rq_app_set_style_sheet(cs(css).as_ptr()) } }
pub(crate) fn app_set_style(style: &str) { unsafe { rq_app_set_style(cs(style).as_ptr()) } }
pub(crate) fn app_set_icon(path: &str) { unsafe { rq_app_set_icon(cs(path).as_ptr()) } }
pub(crate) fn clipboard_set_text(text: &str) { unsafe { rq_clipboard_set_text(cs(text).as_ptr()) } }
pub(crate) fn timer_single_shot(ms: i32, cb: Cb, ctx: *mut c_void) { unsafe { rq_timer_single_shot(ms, cb, ctx) } }

pub(crate) fn widget_new() -> Widget { unsafe { rq_widget_new() } }
pub(crate) fn widget_show(w: Widget) { unsafe { rq_widget_show(w) } }
pub(crate) fn widget_hide(w: Widget) { unsafe { rq_widget_hide(w) } }
pub(crate) fn widget_resize(w: Widget, width: i32, height: i32) { unsafe { rq_widget_resize(w, width, height) } }
pub(crate) fn widget_move(w: Widget, x: i32, y: i32) { unsafe { rq_widget_move(w, x, y) } }
pub(crate) fn widget_set_window_title(w: Widget, t: &str) { unsafe { rq_widget_set_window_title(w, cs(t).as_ptr()) } }
pub(crate) fn widget_set_object_name(w: Widget, n: &str) { unsafe { rq_widget_set_object_name(w, cs(n).as_ptr()) } }
pub(crate) fn widget_set_style_sheet(w: Widget, ss: &str) { unsafe { rq_widget_set_style_sheet(w, cs(ss).as_ptr()) } }
pub(crate) fn widget_set_enabled(w: Widget, on: bool) { unsafe { rq_widget_set_enabled(w, on as i32) } }
pub(crate) fn widget_set_fixed_width(w: Widget, v: i32) { unsafe { rq_widget_set_fixed_width(w, v) } }
pub(crate) fn widget_set_fixed_height(w: Widget, v: i32) { unsafe { rq_widget_set_fixed_height(w, v) } }
pub(crate) fn widget_set_min_width(w: Widget, v: i32) { unsafe { rq_widget_set_min_width(w, v) } }
pub(crate) fn widget_set_min_height(w: Widget, v: i32) { unsafe { rq_widget_set_min_height(w, v) } }
pub(crate) fn widget_set_max_width(w: Widget, v: i32) { unsafe { rq_widget_set_max_width(w, v) } }
pub(crate) fn widget_set_property_bool(w: Widget, name: &str, value: bool) { unsafe { rq_widget_set_property_bool(w, cs(name).as_ptr(), value as i32) } }
pub(crate) fn widget_set_font(w: Widget, family: &str, point_size: i32, bold: bool, italic: bool) { unsafe { rq_widget_set_font(w, cs(family).as_ptr(), point_size, bold as i32, italic as i32) } }
pub(crate) fn widget_set_tooltip(w: Widget, t: &str) { unsafe { rq_widget_set_tooltip(w, cs(t).as_ptr()) } }
pub(crate) fn widget_set_layout(w: Widget, l: Layout) { unsafe { rq_widget_set_layout(w, l) } }

pub(crate) fn vbox_new() -> Layout { unsafe { rq_vbox_new() } }
pub(crate) fn hbox_new() -> Layout { unsafe { rq_hbox_new() } }
pub(crate) fn grid_new() -> Layout { unsafe { rq_grid_new() } }
pub(crate) fn layout_set_margins(l: Layout, a: i32, b: i32, c: i32, d: i32) { unsafe { rq_layout_set_margins(l, a, b, c, d) } }
pub(crate) fn layout_set_spacing(l: Layout, s: i32) { unsafe { rq_layout_set_spacing(l, s) } }
pub(crate) fn layout_add_widget(l: Layout, w: Widget) { unsafe { rq_layout_add_widget(l, w) } }
pub(crate) fn layout_add_layout(l: Layout, sub: Layout) { unsafe { rq_layout_add_layout(l, sub) } }
pub(crate) fn layout_add_stretch(l: Layout) { unsafe { rq_layout_add_stretch(l) } }
pub(crate) fn layout_add_spacing(l: Layout, s: i32) { unsafe { rq_layout_add_spacing(l, s) } }
pub(crate) fn grid_add_widget(l: Layout, w: Widget, row: i32, col: i32, rs: i32, cs: i32) { unsafe { rq_grid_add_widget(l, w, row, col, rs, cs) } }
pub(crate) fn grid_set_column_stretch(l: Layout, col: i32, stretch: i32) { unsafe { rq_grid_set_column_stretch(l, col, stretch) } }
pub(crate) fn grid_set_row_stretch(l: Layout, row: i32, stretch: i32) { unsafe { rq_grid_set_row_stretch(l, row, stretch) } }

pub(crate) fn label_new(text: &str) -> Widget { unsafe { rq_label_new(cs(text).as_ptr()) } }
pub(crate) fn label_set_text(w: Widget, t: &str) { unsafe { rq_label_set_text(w, cs(t).as_ptr()) } }
pub(crate) fn label_text(w: Widget) -> String { unsafe { take_string(rq_label_text(w)) } }
pub(crate) fn label_set_word_wrap(w: Widget, on: bool) { unsafe { rq_label_set_word_wrap(w, on as i32) } }
pub(crate) fn label_set_center(w: Widget, on: bool) { unsafe { rq_label_set_center(w, on as i32) } }
pub(crate) fn label_set_pixmap(w: Widget, path: &str, ww: i32, hh: i32) { unsafe { rq_label_set_pixmap(w, cs(path).as_ptr(), ww, hh) } }

pub(crate) fn button_new(text: &str) -> Widget { unsafe { rq_button_new(cs(text).as_ptr()) } }
pub(crate) fn button_set_text(w: Widget, t: &str) { unsafe { rq_button_set_text(w, cs(t).as_ptr()) } }
pub(crate) fn button_set_icon(w: Widget, path: &str, size: i32) { unsafe { rq_button_set_icon(w, cs(path).as_ptr(), size) } }
pub(crate) fn connect_clicked(w: Widget, cb: Cb) { unsafe { rq_connect_clicked(w, cb) } }

pub(crate) fn lineedit_new() -> Widget { unsafe { rq_lineedit_new() } }
pub(crate) fn lineedit_set_text(w: Widget, t: &str) { unsafe { rq_lineedit_set_text(w, cs(t).as_ptr()) } }
pub(crate) fn lineedit_text(w: Widget) -> String { unsafe { take_string(rq_lineedit_text(w)) } }
pub(crate) fn lineedit_set_placeholder(w: Widget, t: &str) { unsafe { rq_lineedit_set_placeholder(w, cs(t).as_ptr()) } }
pub(crate) fn lineedit_select_all(w: Widget) { unsafe { rq_lineedit_select_all(w) } }
pub(crate) fn lineedit_clear(w: Widget) { unsafe { rq_lineedit_clear(w) } }
pub(crate) fn connect_text_edited(w: Widget, cb: Cb) { unsafe { rq_connect_text_edited(w, cb) } }
pub(crate) fn connect_text_changed(w: Widget, cb: Cb) { unsafe { rq_connect_text_changed(w, cb) } }

pub(crate) fn plaintext_new() -> Widget { unsafe { rq_plaintext_new() } }
pub(crate) fn plaintext_set_text(w: Widget, t: &str) { unsafe { rq_plaintext_set_text(w, cs(t).as_ptr()) } }
pub(crate) fn plaintext_append(w: Widget, t: &str) { unsafe { rq_plaintext_append(w, cs(t).as_ptr()) } }
pub(crate) fn plaintext_text(w: Widget) -> String { unsafe { take_string(rq_plaintext_text(w)) } }
pub(crate) fn plaintext_set_read_only(w: Widget, on: bool) { unsafe { rq_plaintext_set_read_only(w, on as i32) } }
pub(crate) fn plaintext_set_max_block_count(w: Widget, n: i32) { unsafe { rq_plaintext_set_max_block_count(w, n) } }
pub(crate) fn plaintext_scroll_bottom(w: Widget) { unsafe { rq_plaintext_scroll_bottom(w) } }

unsafe fn take_string(p: *mut c_char) -> String {
    if p.is_null() { return String::new(); }
    let s = CStr::from_ptr(p).to_string_lossy().into_owned();
    rq_free(p as *mut c_void);
    s
}

pub(crate) fn qt_dir() -> &'static str { option_env!("RUST_QT_DIR").or(option_env!("WEBTOOL_QT_DIR")).unwrap_or("") }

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
    fn rq_widget_set_font(w: Widget, family: *const c_char, point_size: i32, bold: i32, italic: i32);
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

pub(crate) fn checkbox_new(text: &str) -> Widget { unsafe { rq_checkbox_new(cs(text).as_ptr()) } }
pub(crate) fn checkbox_checked(w: Widget) -> bool { unsafe { rq_checkbox_checked(w) != 0 } }
pub(crate) fn checkbox_set_checked(w: Widget, on: bool) { unsafe { rq_checkbox_set_checked(w, on as i32) } }
pub(crate) fn checkbox_set_text(w: Widget, t: &str) { unsafe { rq_checkbox_set_text(w, cs(t).as_ptr()) } }
pub(crate) fn connect_toggled(w: Widget, cb: Cb) { unsafe { rq_connect_toggled(w, cb) } }

pub(crate) fn spin_new(lo: i32, hi: i32, value: i32) -> Widget { unsafe { rq_spin_new(lo, hi, value) } }
pub(crate) fn spin_value(w: Widget) -> i32 { unsafe { rq_spin_value(w) } }
pub(crate) fn spin_set_value(w: Widget, v: i32) { unsafe { rq_spin_set_value(w, v) } }
pub(crate) fn connect_spin_changed(w: Widget, cb: Cb) { unsafe { rq_connect_spin_changed(w, cb) } }

pub(crate) fn combo_new() -> Widget { unsafe { rq_combo_new() } }
pub(crate) fn combo_add_item(w: Widget, text: &str) { unsafe { rq_combo_add_item(w, cs(text).as_ptr()) } }
pub(crate) fn combo_clear(w: Widget) { unsafe { rq_combo_clear(w) } }
pub(crate) fn combo_count(w: Widget) -> i32 { unsafe { rq_combo_count(w) } }
pub(crate) fn combo_index(w: Widget) -> i32 { unsafe { rq_combo_index(w) } }
pub(crate) fn combo_set_index(w: Widget, i: i32) { unsafe { rq_combo_set_index(w, i) } }
pub(crate) fn combo_text(w: Widget) -> String { unsafe { take_string(rq_combo_text(w)) } }
pub(crate) fn combo_set_editable(w: Widget, on: bool) { unsafe { rq_combo_set_editable(w, on as i32) } }
pub(crate) fn connect_combo_changed(w: Widget, cb: Cb) { unsafe { rq_connect_combo_changed(w, cb) } }
pub(crate) fn combo_set_popup_animation(w: Widget, on: bool) { unsafe { rq_combo_set_popup_animation(w, on as i32) } }

pub(crate) fn tabwidget_new() -> Widget { unsafe { rq_tabwidget_new() } }
pub(crate) fn tabwidget_add_tab(w: Widget, page: Widget, title: &str) -> i32 { unsafe { rq_tabwidget_add_tab(w, page, cs(title).as_ptr()) } }
pub(crate) fn tabwidget_index(w: Widget) -> i32 { unsafe { rq_tabwidget_index(w) } }
pub(crate) fn tabwidget_set_index(w: Widget, i: i32) { unsafe { rq_tabwidget_set_index(w, i) } }
pub(crate) fn connect_tab_changed(w: Widget, cb: Cb) { unsafe { rq_connect_tab_changed(w, cb) } }

pub(crate) fn stacked_new() -> Widget { unsafe { rq_stacked_new() } }
pub(crate) fn stacked_add(w: Widget, page: Widget) -> i32 { unsafe { rq_stacked_add(w, page) } }
pub(crate) fn stacked_index(w: Widget) -> i32 { unsafe { rq_stacked_index(w) } }
pub(crate) fn stacked_set_index(w: Widget, i: i32) { unsafe { rq_stacked_set_index(w, i) } }

pub(crate) fn scroll_new() -> Widget { unsafe { rq_scroll_new() } }
pub(crate) fn scroll_set_widget(s: Widget, w: Widget) { unsafe { rq_scroll_set_widget(s, w) } }
pub(crate) fn frame_new() -> Widget { unsafe { rq_frame_new() } }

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
pub(crate) fn animation_set_speed(speed: f32) { unsafe { rq_animation_set_speed(speed as f64) } }
pub(crate) fn animation_duration_ms(base_ms: i32) -> i32 { unsafe { rq_animation_duration_ms(base_ms) } }
pub(crate) fn combo_set_use_global_animation(w: Widget, on: bool) { unsafe { rq_combo_set_use_global_animation(w, on as i32) } }
pub(crate) fn combo_set_close_animation(w: Widget, on: bool) { unsafe { rq_combo_set_close_animation(w, on as i32) } }
pub(crate) fn combo_set_max_visible_items(w: Widget, n: i32) { unsafe { rq_combo_set_max_visible_items(w, n) } }
pub(crate) fn combo_set_scrollbar_policy(w: Widget, p: i32) { unsafe { rq_combo_set_scrollbar_policy(w, p) } }
pub(crate) fn combo_set_item_hover_effect(w: Widget, on: bool) { unsafe { rq_combo_set_item_hover_effect(w, on as i32) } }

extern "C" {
    fn rq_animation_set_speed(speed: f64);
    fn rq_animation_duration_ms(base_ms: i32) -> i32;
    fn rq_combo_set_use_global_animation(w: Widget, on: i32);
    fn rq_combo_set_close_animation(w: Widget, on: i32);
    fn rq_combo_set_max_visible_items(w: Widget, n: i32);
    fn rq_combo_set_scrollbar_policy(w: Widget, p: i32);
    fn rq_combo_set_item_hover_effect(w: Widget, on: i32);
}
// ---------------------------------------------------------------------------
// P1: dialogs, main window, menus, toolbar, status bar
// ---------------------------------------------------------------------------

pub(crate) fn dialog_new() -> Widget { unsafe { rq_dialog_new() } }
pub(crate) fn dialog_exec(w: Widget) -> i32 { unsafe { rq_dialog_exec(w) } }
pub(crate) fn dialog_accept(w: Widget) { unsafe { rq_dialog_accept(w) } }
pub(crate) fn dialog_reject(w: Widget) { unsafe { rq_dialog_reject(w) } }
pub(crate) fn dialog_set_modal(w: Widget, on: bool) { unsafe { rq_dialog_set_modal(w, on as i32) } }
pub(crate) fn dialog_result(w: Widget) -> i32 { unsafe { rq_dialog_result(w) } }

pub(crate) fn messagebox_information(parent: Widget, title: &str, text: &str) -> i32 { unsafe { rq_messagebox_information(parent, cs(title).as_ptr(), cs(text).as_ptr()) } }
pub(crate) fn messagebox_warning(parent: Widget, title: &str, text: &str) -> i32 { unsafe { rq_messagebox_warning(parent, cs(title).as_ptr(), cs(text).as_ptr()) } }
pub(crate) fn messagebox_critical(parent: Widget, title: &str, text: &str) -> i32 { unsafe { rq_messagebox_critical(parent, cs(title).as_ptr(), cs(text).as_ptr()) } }
pub(crate) fn messagebox_question(parent: Widget, title: &str, text: &str) -> i32 { unsafe { rq_messagebox_question(parent, cs(title).as_ptr(), cs(text).as_ptr()) } }

pub(crate) fn input_dialog_get_text(parent: Widget, title: &str, label: &str, initial: &str) -> Option<String> {
    unsafe { let p = rq_input_dialog_get_text(parent, cs(title).as_ptr(), cs(label).as_ptr(), cs(initial).as_ptr()); if p.is_null() { None } else { Some(take_string(p)) } }
}
pub(crate) fn file_dialog_get_open_file(parent: Widget, caption: &str, dir: &str, filter: &str) -> Option<String> {
    unsafe { let p = rq_file_dialog_get_open_file(parent, cs(caption).as_ptr(), cs(dir).as_ptr(), cs(filter).as_ptr()); if p.is_null() { None } else { Some(take_string(p)) } }
}
pub(crate) fn file_dialog_get_save_file(parent: Widget, caption: &str, dir: &str, filter: &str) -> Option<String> {
    unsafe { let p = rq_file_dialog_get_save_file(parent, cs(caption).as_ptr(), cs(dir).as_ptr(), cs(filter).as_ptr()); if p.is_null() { None } else { Some(take_string(p)) } }
}
pub(crate) fn file_dialog_get_directory(parent: Widget, caption: &str, dir: &str) -> Option<String> {
    unsafe { let p = rq_file_dialog_get_directory(parent, cs(caption).as_ptr(), cs(dir).as_ptr()); if p.is_null() { None } else { Some(take_string(p)) } }
}
pub(crate) fn color_dialog_get_color(parent: Widget, title: &str, initial: &str) -> Option<String> {
    unsafe { let p = rq_color_dialog_get_color(parent, cs(title).as_ptr(), cs(initial).as_ptr()); if p.is_null() { None } else { Some(take_string(p)) } }
}

pub(crate) fn mainwindow_new() -> Widget { unsafe { rq_mainwindow_new() } }
pub(crate) fn mainwindow_set_central(w: Widget, c: Widget) { unsafe { rq_mainwindow_set_central(w, c) } }
pub(crate) fn mainwindow_set_menubar(w: Widget, mb: Widget) { unsafe { rq_mainwindow_set_menubar(w, mb) } }
pub(crate) fn mainwindow_set_statusbar(w: Widget, sb: Widget) { unsafe { rq_mainwindow_set_statusbar(w, sb) } }
pub(crate) fn mainwindow_add_toolbar(w: Widget, tb: Widget) { unsafe { rq_mainwindow_add_toolbar(w, tb) } }

pub(crate) fn menubar_new() -> Widget { unsafe { rq_menubar_new() } }
pub(crate) fn menubar_add_menu(mb: Widget, title: &str) -> Widget { unsafe { rq_menubar_add_menu(mb, cs(title).as_ptr()) } }
pub(crate) fn menu_new(title: &str) -> Widget { unsafe { rq_menu_new(cs(title).as_ptr()) } }
pub(crate) fn menu_add_action(m: Widget, text: &str) -> Widget { unsafe { rq_menu_add_action(m, cs(text).as_ptr()) } }
pub(crate) fn menu_add_separator(m: Widget) { unsafe { rq_menu_add_separator(m) } }

pub(crate) fn action_new(text: &str, parent: Widget) -> Widget { unsafe { rq_action_new(cs(text).as_ptr(), parent) } }
pub(crate) fn action_set_text(a: Widget, text: &str) { unsafe { rq_action_set_text(a, cs(text).as_ptr()) } }
pub(crate) fn action_set_shortcut(a: Widget, key: &str) { unsafe { rq_action_set_shortcut(a, cs(key).as_ptr()) } }
pub(crate) fn action_set_checkable(a: Widget, on: bool) { unsafe { rq_action_set_checkable(a, on as i32) } }
pub(crate) fn action_set_checked(a: Widget, on: bool) { unsafe { rq_action_set_checked(a, on as i32) } }
pub(crate) fn action_is_checked(a: Widget) -> bool { unsafe { rq_action_is_checked(a) != 0 } }
pub(crate) fn connect_action_triggered(a: Widget, cb: Cb) { unsafe { rq_connect_action_triggered(a, cb) } }

pub(crate) fn toolbar_new(title: &str) -> Widget { unsafe { rq_toolbar_new(cs(title).as_ptr()) } }
pub(crate) fn toolbar_add_action(tb: Widget, a: Widget) { unsafe { rq_toolbar_add_action(tb, a) } }
pub(crate) fn toolbar_add_separator(tb: Widget) { unsafe { rq_toolbar_add_separator(tb) } }
pub(crate) fn statusbar_new() -> Widget { unsafe { rq_statusbar_new() } }
pub(crate) fn statusbar_show_message(sb: Widget, text: &str, timeout: i32) { unsafe { rq_statusbar_show_message(sb, cs(text).as_ptr(), timeout) } }

extern "C" {
    fn rq_dialog_new() -> Widget;
    fn rq_dialog_exec(w: Widget) -> i32;
    fn rq_dialog_accept(w: Widget);
    fn rq_dialog_reject(w: Widget);
    fn rq_dialog_set_modal(w: Widget, on: i32);
    fn rq_dialog_result(w: Widget) -> i32;
    fn rq_messagebox_information(parent: Widget, title: *const c_char, text: *const c_char) -> i32;
    fn rq_messagebox_warning(parent: Widget, title: *const c_char, text: *const c_char) -> i32;
    fn rq_messagebox_critical(parent: Widget, title: *const c_char, text: *const c_char) -> i32;
    fn rq_messagebox_question(parent: Widget, title: *const c_char, text: *const c_char) -> i32;
    fn rq_input_dialog_get_text(parent: Widget, title: *const c_char, label: *const c_char, initial: *const c_char) -> *mut c_char;
    fn rq_file_dialog_get_open_file(parent: Widget, caption: *const c_char, dir: *const c_char, filter: *const c_char) -> *mut c_char;
    fn rq_file_dialog_get_save_file(parent: Widget, caption: *const c_char, dir: *const c_char, filter: *const c_char) -> *mut c_char;
    fn rq_file_dialog_get_directory(parent: Widget, caption: *const c_char, dir: *const c_char) -> *mut c_char;
    fn rq_color_dialog_get_color(parent: Widget, title: *const c_char, initial: *const c_char) -> *mut c_char;
    fn rq_mainwindow_new() -> Widget;
    fn rq_mainwindow_set_central(w: Widget, c: Widget);
    fn rq_mainwindow_set_menubar(w: Widget, mb: Widget);
    fn rq_mainwindow_set_statusbar(w: Widget, sb: Widget);
    fn rq_mainwindow_add_toolbar(w: Widget, tb: Widget);
    fn rq_menubar_new() -> Widget;
    fn rq_menubar_add_menu(mb: Widget, title: *const c_char) -> Widget;
    fn rq_menu_new(title: *const c_char) -> Widget;
    fn rq_menu_add_action(m: Widget, text: *const c_char) -> Widget;
    fn rq_menu_add_separator(m: Widget);
    fn rq_action_new(text: *const c_char, parent: Widget) -> Widget;
    fn rq_action_set_text(a: Widget, text: *const c_char);
    fn rq_action_set_shortcut(a: Widget, key: *const c_char);
    fn rq_action_set_checkable(a: Widget, on: i32);
    fn rq_action_set_checked(a: Widget, on: i32);
    fn rq_action_is_checked(a: Widget) -> i32;
    fn rq_connect_action_triggered(a: Widget, cb: Cb);
    fn rq_toolbar_new(title: *const c_char) -> Widget;
    fn rq_toolbar_add_action(tb: Widget, a: Widget);
    fn rq_toolbar_add_separator(tb: Widget);
    fn rq_statusbar_new() -> Widget;
    fn rq_statusbar_show_message(sb: Widget, text: *const c_char, timeout: i32);
}
// ---------------------------------------------------------------------------
// P1-2: value controls
// ---------------------------------------------------------------------------

pub(crate) fn radiobutton_new(text: &str) -> Widget { unsafe { rq_radiobutton_new(cs(text).as_ptr()) } }
pub(crate) fn radiobutton_checked(w: Widget) -> bool { unsafe { rq_radiobutton_checked(w) != 0 } }
pub(crate) fn radiobutton_set_checked(w: Widget, on: bool) { unsafe { rq_radiobutton_set_checked(w, on as i32) } }
pub(crate) fn radiobutton_set_text(w: Widget, t: &str) { unsafe { rq_radiobutton_set_text(w, cs(t).as_ptr()) } }
pub(crate) fn connect_radiobutton_toggled(w: Widget, cb: Cb) { unsafe { rq_connect_radiobutton_toggled(w, cb) } }

pub(crate) fn slider_new() -> Widget { unsafe { rq_slider_new() } }
pub(crate) fn slider_set_range(w: Widget, lo: i32, hi: i32) { unsafe { rq_slider_set_range(w, lo, hi) } }
pub(crate) fn slider_set_value(w: Widget, v: i32) { unsafe { rq_slider_set_value(w, v) } }
pub(crate) fn slider_value(w: Widget) -> i32 { unsafe { rq_slider_value(w) } }
pub(crate) fn connect_slider_changed(w: Widget, cb: Cb) { unsafe { rq_connect_slider_changed(w, cb) } }

pub(crate) fn progress_new() -> Widget { unsafe { rq_progress_new() } }
pub(crate) fn progress_set_range(w: Widget, lo: i32, hi: i32) { unsafe { rq_progress_set_range(w, lo, hi) } }
pub(crate) fn progress_set_value(w: Widget, v: i32) { unsafe { rq_progress_set_value(w, v) } }
pub(crate) fn progress_value(w: Widget) -> i32 { unsafe { rq_progress_value(w) } }
pub(crate) fn progress_set_text_visible(w: Widget, on: bool) { unsafe { rq_progress_set_text_visible(w, on as i32) } }

pub(crate) fn groupbox_new(title: &str) -> Widget { unsafe { rq_groupbox_new(cs(title).as_ptr()) } }
pub(crate) fn groupbox_set_title(w: Widget, t: &str) { unsafe { rq_groupbox_set_title(w, cs(t).as_ptr()) } }
pub(crate) fn groupbox_set_checkable(w: Widget, on: bool) { unsafe { rq_groupbox_set_checkable(w, on as i32) } }

pub(crate) fn splitter_new() -> Widget { unsafe { rq_splitter_new() } }
pub(crate) fn splitter_set_orientation(w: Widget, horizontal: bool) { unsafe { rq_splitter_set_orientation(w, horizontal as i32) } }
pub(crate) fn splitter_add_widget(w: Widget, c: Widget) { unsafe { rq_splitter_add_widget(w, c) } }
pub(crate) fn splitter_set_sizes(w: Widget, sizes: &[i32]) { unsafe { rq_splitter_set_sizes(w, sizes.as_ptr(), sizes.len() as i32) } }
pub(crate) fn splitter_set_stretch(w: Widget, index: i32, stretch: i32) { unsafe { rq_splitter_set_stretch(w, index, stretch) } }

pub(crate) fn formlayout_new() -> Layout { unsafe { rq_formlayout_new() } }
pub(crate) fn formlayout_add_row(l: Layout, label: &str, field: Widget) { unsafe { rq_formlayout_add_row(l, cs(label).as_ptr(), field) } }

pub(crate) fn doublespin_new(lo: f64, hi: f64, value: f64) -> Widget { unsafe { rq_doublespin_new(lo, hi, value) } }
pub(crate) fn doublespin_set_range(w: Widget, lo: f64, hi: f64) { unsafe { rq_doublespin_set_range(w, lo, hi) } }
pub(crate) fn doublespin_set_value(w: Widget, v: f64) { unsafe { rq_doublespin_set_value(w, v) } }
pub(crate) fn doublespin_value(w: Widget) -> f64 { unsafe { rq_doublespin_value(w) } }
pub(crate) fn doublespin_set_decimals(w: Widget, n: i32) { unsafe { rq_doublespin_set_decimals(w, n) } }
pub(crate) fn connect_doublespin_changed(w: Widget, cb: Cb) { unsafe { rq_connect_doublespin_changed(w, cb) } }

extern "C" {
    fn rq_radiobutton_new(text: *const c_char) -> Widget;
    fn rq_radiobutton_checked(w: Widget) -> i32;
    fn rq_radiobutton_set_checked(w: Widget, on: i32);
    fn rq_radiobutton_set_text(w: Widget, t: *const c_char);
    fn rq_connect_radiobutton_toggled(w: Widget, cb: Cb);
    fn rq_slider_new() -> Widget;
    fn rq_slider_set_range(w: Widget, lo: i32, hi: i32);
    fn rq_slider_set_value(w: Widget, v: i32);
    fn rq_slider_value(w: Widget) -> i32;
    fn rq_connect_slider_changed(w: Widget, cb: Cb);
    fn rq_progress_new() -> Widget;
    fn rq_progress_set_range(w: Widget, lo: i32, hi: i32);
    fn rq_progress_set_value(w: Widget, v: i32);
    fn rq_progress_value(w: Widget) -> i32;
    fn rq_progress_set_text_visible(w: Widget, on: i32);
    fn rq_groupbox_new(title: *const c_char) -> Widget;
    fn rq_groupbox_set_title(w: Widget, t: *const c_char);
    fn rq_groupbox_set_checkable(w: Widget, on: i32);
    fn rq_splitter_new() -> Widget;
    fn rq_splitter_set_orientation(w: Widget, horizontal: i32);
    fn rq_splitter_add_widget(w: Widget, c: Widget);
    fn rq_splitter_set_sizes(w: Widget, sizes: *const i32, n: i32);
    fn rq_splitter_set_stretch(w: Widget, index: i32, stretch: i32);
    fn rq_formlayout_new() -> Layout;
    fn rq_formlayout_add_row(l: Layout, label: *const c_char, field: Widget);
    fn rq_doublespin_new(lo: f64, hi: f64, value: f64) -> Widget;
    fn rq_doublespin_set_range(w: Widget, lo: f64, hi: f64);
    fn rq_doublespin_set_value(w: Widget, v: f64);
    fn rq_doublespin_value(w: Widget) -> f64;
    fn rq_doublespin_set_decimals(w: Widget, n: i32);
    fn rq_connect_doublespin_changed(w: Widget, cb: Cb);
}
// ---------------------------------------------------------------------------
// P1-3: text and item views
// ---------------------------------------------------------------------------

pub(crate) fn textedit_new() -> Widget { unsafe { rq_textedit_new() } }
pub(crate) fn textedit_to_plain_text(w: Widget) -> String { unsafe { take_string(rq_textedit_to_plain_text(w)) } }
pub(crate) fn textedit_set_plain_text(w: Widget, t: &str) { unsafe { rq_textedit_set_plain_text(w, cs(t).as_ptr()) } }
pub(crate) fn textedit_to_html(w: Widget) -> String { unsafe { take_string(rq_textedit_to_html(w)) } }
pub(crate) fn textedit_set_html(w: Widget, t: &str) { unsafe { rq_textedit_set_html(w, cs(t).as_ptr()) } }
pub(crate) fn textedit_append(w: Widget, t: &str) { unsafe { rq_textedit_append(w, cs(t).as_ptr()) } }
pub(crate) fn textedit_set_read_only(w: Widget, on: bool) { unsafe { rq_textedit_set_read_only(w, on as i32) } }
pub(crate) fn textedit_set_placeholder_text(w: Widget, t: &str) { unsafe { rq_textedit_set_placeholder_text(w, cs(t).as_ptr()) } }
pub(crate) fn connect_textedit_changed(w: Widget, cb: Cb) { unsafe { rq_connect_textedit_changed(w, cb) } }

pub(crate) fn textbrowser_new() -> Widget { unsafe { rq_textbrowser_new() } }
pub(crate) fn textbrowser_set_open_external_links(w: Widget, on: bool) { unsafe { rq_textbrowser_set_open_external_links(w, on as i32) } }
pub(crate) fn textbrowser_set_open_links(w: Widget, on: bool) { unsafe { rq_textbrowser_set_open_links(w, on as i32) } }

pub(crate) fn listwidget_new() -> Widget { unsafe { rq_listwidget_new() } }
pub(crate) fn listwidget_add_item(w: Widget, t: &str) { unsafe { rq_listwidget_add_item(w, cs(t).as_ptr()) } }
pub(crate) fn listwidget_clear(w: Widget) { unsafe { rq_listwidget_clear(w) } }
pub(crate) fn listwidget_count(w: Widget) -> i32 { unsafe { rq_listwidget_count(w) } }
pub(crate) fn listwidget_current_row(w: Widget) -> i32 { unsafe { rq_listwidget_current_row(w) } }
pub(crate) fn listwidget_set_current_row(w: Widget, row: i32) { unsafe { rq_listwidget_set_current_row(w, row) } }
pub(crate) fn listwidget_item_text(w: Widget, row: i32) -> String { unsafe { take_string(rq_listwidget_item_text(w, row)) } }
pub(crate) fn listwidget_current_text(w: Widget) -> String { unsafe { take_string(rq_listwidget_current_text(w)) } }
pub(crate) fn listwidget_set_item_text(w: Widget, row: i32, t: &str) { unsafe { rq_listwidget_set_item_text(w, row, cs(t).as_ptr()) } }
pub(crate) fn connect_listwidget_row_changed(w: Widget, cb: Cb) { unsafe { rq_connect_listwidget_row_changed(w, cb) } }

pub(crate) fn tablewidget_new(rows: i32, cols: i32) -> Widget { unsafe { rq_tablewidget_new(rows, cols) } }
pub(crate) fn tablewidget_row_count(w: Widget) -> i32 { unsafe { rq_tablewidget_row_count(w) } }
pub(crate) fn tablewidget_col_count(w: Widget) -> i32 { unsafe { rq_tablewidget_col_count(w) } }
pub(crate) fn tablewidget_set_headers(w: Widget, labels: &[&str]) {
    let v: Vec<CString> = labels.iter().map(|s| cs(s)).collect();
    let p: Vec<*const c_char> = v.iter().map(|s| s.as_ptr()).collect();
    unsafe { rq_tablewidget_set_headers(w, p.as_ptr(), p.len() as i32) }
}
pub(crate) fn tablewidget_set_item(w: Widget, r: i32, c: i32, t: &str) { unsafe { rq_tablewidget_set_item(w, r, c, cs(t).as_ptr()) } }
pub(crate) fn tablewidget_item_text(w: Widget, r: i32, c: i32) -> String { unsafe { take_string(rq_tablewidget_item_text(w, r, c)) } }
pub(crate) fn tablewidget_set_current_cell(w: Widget, r: i32, c: i32) { unsafe { rq_tablewidget_set_current_cell(w, r, c) } }
pub(crate) fn tablewidget_current_row(w: Widget) -> i32 { unsafe { rq_tablewidget_current_row(w) } }
pub(crate) fn tablewidget_current_col(w: Widget) -> i32 { unsafe { rq_tablewidget_current_col(w) } }
pub(crate) fn tablewidget_clear(w: Widget) { unsafe { rq_tablewidget_clear(w) } }
pub(crate) fn connect_tablewidget_cell_clicked(w: Widget, cb: Cb) { unsafe { rq_connect_tablewidget_cell_clicked(w, cb) } }

pub(crate) fn treewidget_new() -> Widget { unsafe { rq_treewidget_new() } }
pub(crate) fn treewidget_set_headers(w: Widget, labels: &[&str]) {
    let v: Vec<CString> = labels.iter().map(|s| cs(s)).collect();
    let p: Vec<*const c_char> = v.iter().map(|s| s.as_ptr()).collect();
    unsafe { rq_treewidget_set_headers(w, p.as_ptr(), p.len() as i32) }
}
pub(crate) fn treewidget_add_top_item(w: Widget, t: &str) -> Widget { unsafe { rq_treewidget_add_top_item(w, cs(t).as_ptr()) } }
pub(crate) fn treewidget_add_child_item(parent: Widget, t: &str) -> Widget { unsafe { rq_treewidget_add_child_item(parent, cs(t).as_ptr()) } }
pub(crate) fn treewidget_item_set_text(item: Widget, col: i32, t: &str) { unsafe { rq_treewidget_item_set_text(item, col, cs(t).as_ptr()) } }
pub(crate) fn treewidget_item_text(item: Widget, col: i32) -> String { unsafe { take_string(rq_treewidget_item_text(item, col)) } }
pub(crate) fn treewidget_expand_all(w: Widget) { unsafe { rq_treewidget_expand_all(w) } }
pub(crate) fn treewidget_clear(w: Widget) { unsafe { rq_treewidget_clear(w) } }
pub(crate) fn treewidget_top_count(w: Widget) -> i32 { unsafe { rq_treewidget_top_count(w) } }
pub(crate) fn treewidget_top_item(w: Widget, i: i32) -> Widget { unsafe { rq_treewidget_top_item(w, i) } }

extern "C" {
    fn rq_textedit_new() -> Widget;
    fn rq_textedit_to_plain_text(w: Widget) -> *mut c_char;
    fn rq_textedit_set_plain_text(w: Widget, t: *const c_char);
    fn rq_textedit_to_html(w: Widget) -> *mut c_char;
    fn rq_textedit_set_html(w: Widget, t: *const c_char);
    fn rq_textedit_append(w: Widget, t: *const c_char);
    fn rq_textedit_set_read_only(w: Widget, on: i32);
    fn rq_textedit_set_placeholder_text(w: Widget, t: *const c_char);
    fn rq_connect_textedit_changed(w: Widget, cb: Cb);
    fn rq_textbrowser_new() -> Widget;
    fn rq_textbrowser_set_open_external_links(w: Widget, on: i32);
    fn rq_textbrowser_set_open_links(w: Widget, on: i32);
    fn rq_listwidget_new() -> Widget;
    fn rq_listwidget_add_item(w: Widget, t: *const c_char);
    fn rq_listwidget_clear(w: Widget);
    fn rq_listwidget_count(w: Widget) -> i32;
    fn rq_listwidget_current_row(w: Widget) -> i32;
    fn rq_listwidget_set_current_row(w: Widget, row: i32);
    fn rq_listwidget_item_text(w: Widget, row: i32) -> *mut c_char;
    fn rq_listwidget_current_text(w: Widget) -> *mut c_char;
    fn rq_listwidget_set_item_text(w: Widget, row: i32, t: *const c_char);
    fn rq_connect_listwidget_row_changed(w: Widget, cb: Cb);
    fn rq_tablewidget_new(rows: i32, cols: i32) -> Widget;
    fn rq_tablewidget_row_count(w: Widget) -> i32;
    fn rq_tablewidget_col_count(w: Widget) -> i32;
    fn rq_tablewidget_set_headers(w: Widget, labels: *const *const c_char, n: i32);
    fn rq_tablewidget_set_item(w: Widget, r: i32, c: i32, t: *const c_char);
    fn rq_tablewidget_item_text(w: Widget, r: i32, c: i32) -> *mut c_char;
    fn rq_tablewidget_set_current_cell(w: Widget, r: i32, c: i32);
    fn rq_tablewidget_current_row(w: Widget) -> i32;
    fn rq_tablewidget_current_col(w: Widget) -> i32;
    fn rq_tablewidget_clear(w: Widget);
    fn rq_connect_tablewidget_cell_clicked(w: Widget, cb: Cb);
    fn rq_treewidget_new() -> Widget;
    fn rq_treewidget_set_headers(w: Widget, labels: *const *const c_char, n: i32);
    fn rq_treewidget_add_top_item(w: Widget, t: *const c_char) -> Widget;
    fn rq_treewidget_add_child_item(parent: Widget, t: *const c_char) -> Widget;
    fn rq_treewidget_item_set_text(item: Widget, col: i32, t: *const c_char);
    fn rq_treewidget_item_text(item: Widget, col: i32) -> *mut c_char;
    fn rq_treewidget_expand_all(w: Widget);
    fn rq_treewidget_clear(w: Widget);
    fn rq_treewidget_top_count(w: Widget) -> i32;
    fn rq_treewidget_top_item(w: Widget, i: i32) -> Widget;
}
// ---------------------------------------------------------------------------
// P1-4: scroll bar, datetime, dialog button box, tray, settings, shortcut, font dialog
// ---------------------------------------------------------------------------

pub(crate) fn scrollbar_new(horizontal: bool) -> Widget { unsafe { rq_scrollbar_new(horizontal as i32) } }
pub(crate) fn scrollbar_set_range(w: Widget, lo: i32, hi: i32) { unsafe { rq_scrollbar_set_range(w, lo, hi) } }
pub(crate) fn scrollbar_set_value(w: Widget, v: i32) { unsafe { rq_scrollbar_set_value(w, v) } }
pub(crate) fn scrollbar_value(w: Widget) -> i32 { unsafe { rq_scrollbar_value(w) } }
pub(crate) fn connect_scrollbar_changed(w: Widget, cb: Cb) { unsafe { rq_connect_scrollbar_changed(w, cb) } }

pub(crate) fn datetimeedit_new() -> Widget { unsafe { rq_datetimeedit_new() } }
pub(crate) fn datetimeedit_set_display_format(w: Widget, fmt: &str) { unsafe { rq_datetimeedit_set_display_format(w, cs(fmt).as_ptr()) } }
pub(crate) fn datetimeedit_datetime_iso(w: Widget) -> String { unsafe { take_string(rq_datetimeedit_datetime_iso(w)) } }
pub(crate) fn datetimeedit_set_datetime_iso(w: Widget, iso: &str) { unsafe { rq_datetimeedit_set_datetime_iso(w, cs(iso).as_ptr()) } }
pub(crate) fn datetimeedit_set_calendar_popup(w: Widget, on: bool) { unsafe { rq_datetimeedit_set_calendar_popup(w, on as i32) } }
pub(crate) fn connect_datetimeedit_changed(w: Widget, cb: Cb) { unsafe { rq_connect_datetimeedit_changed(w, cb) } }

pub(crate) fn dialogbuttonbox_new() -> Widget { unsafe { rq_dialogbuttonbox_new() } }
pub(crate) fn dialogbuttonbox_add_button(w: Widget, text: &str, role: i32) -> Widget { unsafe { rq_dialogbuttonbox_add_button(w, cs(text).as_ptr(), role) } }
pub(crate) fn connect_dialogbuttonbox_accepted(w: Widget, cb: Cb) { unsafe { rq_connect_dialogbuttonbox_accepted(w, cb) } }
pub(crate) fn connect_dialogbuttonbox_rejected(w: Widget, cb: Cb) { unsafe { rq_connect_dialogbuttonbox_rejected(w, cb) } }

pub(crate) fn systemtray_new(icon_path: &str) -> Widget { unsafe { rq_systemtray_new(cs(icon_path).as_ptr()) } }
pub(crate) fn systemtray_set_icon(w: Widget, icon_path: &str) { unsafe { rq_systemtray_set_icon(w, cs(icon_path).as_ptr()) } }
pub(crate) fn systemtray_set_tooltip(w: Widget, t: &str) { unsafe { rq_systemtray_set_tooltip(w, cs(t).as_ptr()) } }
pub(crate) fn systemtray_show(w: Widget) { unsafe { rq_systemtray_show(w) } }
pub(crate) fn systemtray_hide(w: Widget) { unsafe { rq_systemtray_hide(w) } }
pub(crate) fn systemtray_is_visible(w: Widget) -> bool { unsafe { rq_systemtray_is_visible(w) != 0 } }
pub(crate) fn systemtray_show_message(w: Widget, title: &str, msg: &str, ms: i32) { unsafe { rq_systemtray_show_message(w, cs(title).as_ptr(), cs(msg).as_ptr(), ms) } }
pub(crate) fn systemtray_set_context_menu(w: Widget, menu: Widget) { unsafe { rq_systemtray_set_context_menu(w, menu) } }
pub(crate) fn systemtray_is_available() -> bool { unsafe { rq_systemtray_is_available() != 0 } }
pub(crate) fn connect_systemtray_activated(w: Widget, cb: Cb) { unsafe { rq_connect_systemtray_activated(w, cb) } }

pub(crate) fn settings_new(org: &str, app: &str) -> Widget { unsafe { rq_settings_new(cs(org).as_ptr(), cs(app).as_ptr()) } }
pub(crate) fn settings_set_string(w: Widget, key: &str, val: &str) { unsafe { rq_settings_set_string(w, cs(key).as_ptr(), cs(val).as_ptr()) } }
pub(crate) fn settings_get_string(w: Widget, key: &str) -> Option<String> { unsafe { let p = rq_settings_get_string(w, cs(key).as_ptr()); if p.is_null() { None } else { Some(take_string(p)) } } }
pub(crate) fn settings_set_int(w: Widget, key: &str, val: i32) { unsafe { rq_settings_set_int(w, cs(key).as_ptr(), val) } }
pub(crate) fn settings_get_int(w: Widget, key: &str, def: i32) -> i32 { unsafe { rq_settings_get_int(w, cs(key).as_ptr(), def) } }
pub(crate) fn settings_set_bool(w: Widget, key: &str, val: bool) { unsafe { rq_settings_set_bool(w, cs(key).as_ptr(), val as i32) } }
pub(crate) fn settings_get_bool(w: Widget, key: &str, def: bool) -> bool { unsafe { rq_settings_get_bool(w, cs(key).as_ptr(), def as i32) != 0 } }
pub(crate) fn settings_contains(w: Widget, key: &str) -> bool { unsafe { rq_settings_contains(w, cs(key).as_ptr()) != 0 } }
pub(crate) fn settings_remove(w: Widget, key: &str) { unsafe { rq_settings_remove(w, cs(key).as_ptr()) } }
pub(crate) fn settings_sync(w: Widget) { unsafe { rq_settings_sync(w) } }

pub(crate) fn shortcut_new(parent: Widget, key: &str) -> Widget { unsafe { rq_shortcut_new(parent, cs(key).as_ptr()) } }
pub(crate) fn shortcut_set_enabled(s: Widget, on: bool) { unsafe { rq_shortcut_set_enabled(s, on as i32) } }
pub(crate) fn connect_shortcut_activated(s: Widget, cb: Cb) { unsafe { rq_connect_shortcut_activated(s, cb) } }

pub(crate) fn font_dialog_get_font(parent: Widget, title: &str, family: &str, pt: i32, bold: bool, italic: bool) -> Option<(String, i32, bool, bool)> {
    let mut fam: *mut c_char = std::ptr::null_mut();
    let mut opt = 0i32; let mut obl = 0i32; let mut oit = 0i32;
    let ok = unsafe { rq_font_dialog_get_font(parent, cs(title).as_ptr(), cs(family).as_ptr(), pt, bold as i32, italic as i32, &mut fam, &mut opt, &mut obl, &mut oit) };
    if ok == 0 { None } else { Some((unsafe { if fam.is_null() { String::new() } else { take_string(fam) } }, opt, obl != 0, oit != 0)) }
}

pub(crate) fn clipboard_get_text() -> String { unsafe { take_string(rq_clipboard_get_text()) } }
pub(crate) fn clipboard_clear() { unsafe { rq_clipboard_clear() } }
pub(crate) fn clipboard_has_text() -> bool { unsafe { rq_clipboard_has_text() != 0 } }

extern "C" {
    fn rq_scrollbar_new(horizontal: i32) -> Widget;
    fn rq_scrollbar_set_range(w: Widget, lo: i32, hi: i32);
    fn rq_scrollbar_set_value(w: Widget, v: i32);
    fn rq_scrollbar_value(w: Widget) -> i32;
    fn rq_connect_scrollbar_changed(w: Widget, cb: Cb);
    fn rq_datetimeedit_new() -> Widget;
    fn rq_datetimeedit_set_display_format(w: Widget, fmt: *const c_char);
    fn rq_datetimeedit_datetime_iso(w: Widget) -> *mut c_char;
    fn rq_datetimeedit_set_datetime_iso(w: Widget, iso: *const c_char);
    fn rq_datetimeedit_set_calendar_popup(w: Widget, on: i32);
    fn rq_connect_datetimeedit_changed(w: Widget, cb: Cb);
    fn rq_dialogbuttonbox_new() -> Widget;
    fn rq_dialogbuttonbox_add_button(w: Widget, text: *const c_char, role: i32) -> Widget;
    fn rq_connect_dialogbuttonbox_accepted(w: Widget, cb: Cb);
    fn rq_connect_dialogbuttonbox_rejected(w: Widget, cb: Cb);
    fn rq_systemtray_new(icon_path: *const c_char) -> Widget;
    fn rq_systemtray_set_icon(w: Widget, icon_path: *const c_char);
    fn rq_systemtray_set_tooltip(w: Widget, t: *const c_char);
    fn rq_systemtray_show(w: Widget);
    fn rq_systemtray_hide(w: Widget);
    fn rq_systemtray_is_visible(w: Widget) -> i32;
    fn rq_systemtray_show_message(w: Widget, title: *const c_char, msg: *const c_char, ms: i32);
    fn rq_systemtray_set_context_menu(w: Widget, menu: Widget);
    fn rq_systemtray_is_available() -> i32;
    fn rq_connect_systemtray_activated(w: Widget, cb: Cb);
    fn rq_settings_new(org: *const c_char, app: *const c_char) -> Widget;
    fn rq_settings_set_string(w: Widget, key: *const c_char, val: *const c_char);
    fn rq_settings_get_string(w: Widget, key: *const c_char) -> *mut c_char;
    fn rq_settings_set_int(w: Widget, key: *const c_char, val: i32);
    fn rq_settings_get_int(w: Widget, key: *const c_char, def: i32) -> i32;
    fn rq_settings_set_bool(w: Widget, key: *const c_char, val: i32);
    fn rq_settings_get_bool(w: Widget, key: *const c_char, def: i32) -> i32;
    fn rq_settings_contains(w: Widget, key: *const c_char) -> i32;
    fn rq_settings_remove(w: Widget, key: *const c_char);
    fn rq_settings_sync(w: Widget);
    fn rq_shortcut_new(parent: Widget, key: *const c_char) -> Widget;
    fn rq_shortcut_set_enabled(s: Widget, on: i32);
    fn rq_connect_shortcut_activated(s: Widget, cb: Cb);
    fn rq_font_dialog_get_font(parent: Widget, title: *const c_char, init_family: *const c_char, init_pt: i32, init_bold: i32, init_italic: i32, out_family: *mut *mut c_char, out_pt: *mut i32, out_bold: *mut i32, out_italic: *mut i32) -> i32;
    fn rq_clipboard_get_text() -> *mut c_char;
    fn rq_clipboard_clear();
    fn rq_clipboard_has_text() -> i32;
}
// ---------------------------------------------------------------------------
// P2-1: custom paint + event hooks
// ---------------------------------------------------------------------------

pub(crate) fn widget_update(w: Widget) { unsafe { rq_widget_update(w) } }
pub(crate) fn widget_set_parent(w: Widget, p: Widget) { unsafe { rq_widget_set_parent(w, p) } }
pub(crate) fn widget_set_mouse_tracking(w: Widget, on: bool) { unsafe { rq_widget_set_mouse_tracking(w, on as i32) } }
pub(crate) fn widget_set_paint_hook(w: Widget, cb: Cb2) -> i32 { unsafe { rq_widget_set_paint_hook(w, cb) } }
pub(crate) fn widget_install_event_hook(w: Widget, cb: Cb2) { unsafe { rq_widget_install_event_hook(w, cb) } }

pub(crate) fn event_kind(ev: *mut c_void) -> i32 { unsafe { rq_event_kind(ev) } }
pub(crate) fn mouse_event_x(ev: *mut c_void) -> f64 { unsafe { rq_mouse_event_x(ev) } }
pub(crate) fn mouse_event_y(ev: *mut c_void) -> f64 { unsafe { rq_mouse_event_y(ev) } }
pub(crate) fn mouse_event_button(ev: *mut c_void) -> i32 { unsafe { rq_mouse_event_button(ev) } }
pub(crate) fn mouse_event_buttons(ev: *mut c_void) -> i32 { unsafe { rq_mouse_event_buttons(ev) } }
pub(crate) fn event_modifiers(ev: *mut c_void) -> i32 { unsafe { rq_event_modifiers(ev) } }
pub(crate) fn wheel_event_delta(ev: *mut c_void) -> i32 { unsafe { rq_wheel_event_delta(ev) } }
pub(crate) fn wheel_event_x(ev: *mut c_void) -> f64 { unsafe { rq_wheel_event_x(ev) } }
pub(crate) fn wheel_event_y(ev: *mut c_void) -> f64 { unsafe { rq_wheel_event_y(ev) } }
pub(crate) fn key_event_key(ev: *mut c_void) -> i32 { unsafe { rq_key_event_key(ev) } }
pub(crate) fn key_event_text(ev: *mut c_void) -> String { unsafe { take_string(rq_key_event_text(ev)) } }
pub(crate) fn key_event_autorepeat(ev: *mut c_void) -> bool { unsafe { rq_key_event_autorepeat(ev) != 0 } }
pub(crate) fn resize_event_width(ev: *mut c_void) -> i32 { unsafe { rq_resize_event_width(ev) } }
pub(crate) fn resize_event_height(ev: *mut c_void) -> i32 { unsafe { rq_resize_event_height(ev) } }

pub(crate) fn painter_set_antialiasing(p: *mut c_void, on: bool) { unsafe { rq_painter_set_antialiasing(p, on as i32) } }
pub(crate) fn painter_save(p: *mut c_void) { unsafe { rq_painter_save(p) } }
pub(crate) fn painter_restore(p: *mut c_void) { unsafe { rq_painter_restore(p) } }
pub(crate) fn painter_set_pen_rgba(p: *mut c_void, rgba: u32, width: f64) { unsafe { rq_painter_set_pen_rgba(p, rgba, width) } }
pub(crate) fn painter_set_brush_rgba(p: *mut c_void, rgba: u32) { unsafe { rq_painter_set_brush_rgba(p, rgba) } }
pub(crate) fn painter_set_no_pen(p: *mut c_void) { unsafe { rq_painter_set_no_pen(p) } }
pub(crate) fn painter_set_no_brush(p: *mut c_void) { unsafe { rq_painter_set_no_brush(p) } }
pub(crate) fn painter_draw_line(p: *mut c_void, x1: f64, y1: f64, x2: f64, y2: f64) { unsafe { rq_painter_draw_line(p, x1, y1, x2, y2) } }
pub(crate) fn painter_draw_rect(p: *mut c_void, x: f64, y: f64, w: f64, h: f64) { unsafe { rq_painter_draw_rect(p, x, y, w, h) } }
pub(crate) fn painter_draw_rounded_rect(p: *mut c_void, x: f64, y: f64, w: f64, h: f64, rx: f64, ry: f64) { unsafe { rq_painter_draw_rounded_rect(p, x, y, w, h, rx, ry) } }
pub(crate) fn painter_draw_ellipse(p: *mut c_void, x: f64, y: f64, w: f64, h: f64) { unsafe { rq_painter_draw_ellipse(p, x, y, w, h) } }
pub(crate) fn painter_draw_text(p: *mut c_void, x: f64, y: f64, t: &str) { unsafe { rq_painter_draw_text(p, x, y, cs(t).as_ptr()) } }
pub(crate) fn painter_draw_text_center(p: *mut c_void, x: f64, y: f64, w: f64, h: f64, t: &str) { unsafe { rq_painter_draw_text_center(p, x, y, w, h, cs(t).as_ptr()) } }
pub(crate) fn painter_draw_image(p: *mut c_void, path: &str, x: f64, y: f64, w: f64, h: f64) { unsafe { rq_painter_draw_image(p, cs(path).as_ptr(), x, y, w, h) } }
pub(crate) fn painter_set_opacity(p: *mut c_void, o: f64) { unsafe { rq_painter_set_opacity(p, o) } }

extern "C" {
    fn rq_widget_update(w: Widget);
    fn rq_widget_set_parent(w: Widget, p: Widget);
    fn rq_widget_set_mouse_tracking(w: Widget, on: i32);
    fn rq_widget_set_paint_hook(w: Widget, cb: Cb2) -> i32;
    fn rq_widget_install_event_hook(w: Widget, cb: Cb2);
    fn rq_event_kind(ev: *mut c_void) -> i32;
    fn rq_mouse_event_x(ev: *mut c_void) -> f64;
    fn rq_mouse_event_y(ev: *mut c_void) -> f64;
    fn rq_mouse_event_button(ev: *mut c_void) -> i32;
    fn rq_mouse_event_buttons(ev: *mut c_void) -> i32;
    fn rq_event_modifiers(ev: *mut c_void) -> i32;
    fn rq_wheel_event_delta(ev: *mut c_void) -> i32;
    fn rq_wheel_event_x(ev: *mut c_void) -> f64;
    fn rq_wheel_event_y(ev: *mut c_void) -> f64;
    fn rq_key_event_key(ev: *mut c_void) -> i32;
    fn rq_key_event_text(ev: *mut c_void) -> *mut c_char;
    fn rq_key_event_autorepeat(ev: *mut c_void) -> i32;
    fn rq_resize_event_width(ev: *mut c_void) -> i32;
    fn rq_resize_event_height(ev: *mut c_void) -> i32;
    fn rq_painter_set_antialiasing(p: *mut c_void, on: i32);
    fn rq_painter_save(p: *mut c_void);
    fn rq_painter_restore(p: *mut c_void);
    fn rq_painter_set_pen_rgba(p: *mut c_void, rgba: u32, width: f64);
    fn rq_painter_set_brush_rgba(p: *mut c_void, rgba: u32);
    fn rq_painter_set_no_pen(p: *mut c_void);
    fn rq_painter_set_no_brush(p: *mut c_void);
    fn rq_painter_draw_line(p: *mut c_void, x1: f64, y1: f64, x2: f64, y2: f64);
    fn rq_painter_draw_rect(p: *mut c_void, x: f64, y: f64, w: f64, h: f64);
    fn rq_painter_draw_rounded_rect(p: *mut c_void, x: f64, y: f64, w: f64, h: f64, rx: f64, ry: f64);
    fn rq_painter_draw_ellipse(p: *mut c_void, x: f64, y: f64, w: f64, h: f64);
    fn rq_painter_draw_text(p: *mut c_void, x: f64, y: f64, t: *const c_char);
    fn rq_painter_draw_text_center(p: *mut c_void, x: f64, y: f64, w: f64, h: f64, t: *const c_char);
    fn rq_painter_draw_image(p: *mut c_void, path: *const c_char, x: f64, y: f64, w: f64, h: f64);
    fn rq_painter_set_opacity(p: *mut c_void, o: f64);
}
// ---------------------------------------------------------------------------
// P2-2: QPropertyAnimation
// ---------------------------------------------------------------------------

pub(crate) fn property_animation_new(target: Widget, prop: &str) -> Widget { unsafe { rq_property_animation_new(target, cs(prop).as_ptr()) } }
pub(crate) fn property_animation_set_duration(a: Widget, ms: i32) { unsafe { rq_property_animation_set_duration(a, ms) } }
pub(crate) fn property_animation_set_easing(a: Widget, e: i32) { unsafe { rq_property_animation_set_easing(a, e) } }
pub(crate) fn property_animation_set_start_geometry(a: Widget, x: i32, y: i32, w: i32, h: i32) { unsafe { rq_property_animation_set_start_geometry(a, x, y, w, h) } }
pub(crate) fn property_animation_set_end_geometry(a: Widget, x: i32, y: i32, w: i32, h: i32) { unsafe { rq_property_animation_set_end_geometry(a, x, y, w, h) } }
pub(crate) fn property_animation_set_start_double(a: Widget, v: f64) { unsafe { rq_property_animation_set_start_double(a, v) } }
pub(crate) fn property_animation_set_end_double(a: Widget, v: f64) { unsafe { rq_property_animation_set_end_double(a, v) } }
pub(crate) fn property_animation_start(a: Widget) { unsafe { rq_property_animation_start(a) } }
pub(crate) fn property_animation_stop(a: Widget) { unsafe { rq_property_animation_stop(a) } }
pub(crate) fn property_animation_set_loop_count(a: Widget, n: i32) { unsafe { rq_property_animation_set_loop_count(a, n) } }
pub(crate) fn connect_property_animation_finished(a: Widget, cb: Cb) { unsafe { rq_connect_property_animation_finished(a, cb) } }

extern "C" {
    fn rq_property_animation_new(target: Widget, prop: *const c_char) -> Widget;
    fn rq_property_animation_set_duration(a: Widget, ms: i32);
    fn rq_property_animation_set_easing(a: Widget, e: i32);
    fn rq_property_animation_set_start_geometry(a: Widget, x: i32, y: i32, w: i32, h: i32);
    fn rq_property_animation_set_end_geometry(a: Widget, x: i32, y: i32, w: i32, h: i32);
    fn rq_property_animation_set_start_double(a: Widget, v: f64);
    fn rq_property_animation_set_end_double(a: Widget, v: f64);
    fn rq_property_animation_start(a: Widget);
    fn rq_property_animation_stop(a: Widget);
    fn rq_property_animation_set_loop_count(a: Widget, n: i32);
    fn rq_connect_property_animation_finished(a: Widget, cb: Cb);
}

// ---------------------------------------------------------------------------
// P2-3: QPainterPath, QLinearGradient, focus policy, opacity effect
// ---------------------------------------------------------------------------

pub(crate) fn path_new() -> *mut c_void { unsafe { rq_path_new() } }
pub(crate) fn path_delete(p: *mut c_void) { unsafe { rq_path_delete(p) } }
pub(crate) fn path_move_to(p: *mut c_void, x: f64, y: f64) { unsafe { rq_path_move_to(p, x, y) } }
pub(crate) fn path_line_to(p: *mut c_void, x: f64, y: f64) { unsafe { rq_path_line_to(p, x, y) } }
pub(crate) fn path_quad_to(p: *mut c_void, cx: f64, cy: f64, x: f64, y: f64) { unsafe { rq_path_quad_to(p, cx, cy, x, y) } }
pub(crate) fn path_cubic_to(p: *mut c_void, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) { unsafe { rq_path_cubic_to(p, c1x, c1y, c2x, c2y, x, y) } }
pub(crate) fn path_close(p: *mut c_void) { unsafe { rq_path_close(p) } }
pub(crate) fn path_add_rect(p: *mut c_void, x: f64, y: f64, w: f64, h: f64) { unsafe { rq_path_add_rect(p, x, y, w, h) } }
pub(crate) fn path_add_rounded_rect(p: *mut c_void, x: f64, y: f64, w: f64, h: f64, rx: f64, ry: f64) { unsafe { rq_path_add_rounded_rect(p, x, y, w, h, rx, ry) } }
pub(crate) fn path_add_ellipse(p: *mut c_void, x: f64, y: f64, w: f64, h: f64) { unsafe { rq_path_add_ellipse(p, x, y, w, h) } }

pub(crate) fn linear_gradient_new(x1: f64, y1: f64, x2: f64, y2: f64) -> *mut c_void { unsafe { rq_linear_gradient_new(x1, y1, x2, y2) } }
pub(crate) fn linear_gradient_set_color_at(g: *mut c_void, pos: f64, rgba: u32) { unsafe { rq_linear_gradient_set_color_at(g, pos, rgba) } }
pub(crate) fn linear_gradient_delete(g: *mut c_void) { unsafe { rq_linear_gradient_delete(g) } }
pub(crate) fn painter_set_brush_gradient(p: *mut c_void, g: *mut c_void) { unsafe { rq_painter_set_brush_gradient(p, g) } }
pub(crate) fn painter_draw_path(p: *mut c_void, path: *mut c_void) { unsafe { rq_painter_draw_path(p, path) } }
pub(crate) fn painter_fill_path(p: *mut c_void, path: *mut c_void) { unsafe { rq_painter_fill_path(p, path) } }
pub(crate) fn widget_set_focus_policy(w: Widget, p: i32) { unsafe { rq_widget_set_focus_policy(w, p) } }
pub(crate) fn widget_set_focus(w: Widget) { unsafe { rq_widget_set_focus(w) } }
pub(crate) fn widget_has_focus(w: Widget) -> bool { unsafe { rq_widget_has_focus(w) != 0 } }
pub(crate) fn widget_set_opacity_effect(w: Widget, o: f64) { unsafe { rq_widget_set_opacity_effect(w, o) } }
pub(crate) fn widget_clear_opacity_effect(w: Widget) { unsafe { rq_widget_clear_opacity_effect(w) } }

extern "C" {
    fn rq_path_new() -> *mut c_void;
    fn rq_path_delete(p: *mut c_void);
    fn rq_path_move_to(p: *mut c_void, x: f64, y: f64);
    fn rq_path_line_to(p: *mut c_void, x: f64, y: f64);
    fn rq_path_quad_to(p: *mut c_void, cx: f64, cy: f64, x: f64, y: f64);
    fn rq_path_cubic_to(p: *mut c_void, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64);
    fn rq_path_close(p: *mut c_void);
    fn rq_path_add_rect(p: *mut c_void, x: f64, y: f64, w: f64, h: f64);
    fn rq_path_add_rounded_rect(p: *mut c_void, x: f64, y: f64, w: f64, h: f64, rx: f64, ry: f64);
    fn rq_path_add_ellipse(p: *mut c_void, x: f64, y: f64, w: f64, h: f64);
    fn rq_linear_gradient_new(x1: f64, y1: f64, x2: f64, y2: f64) -> *mut c_void;
    fn rq_linear_gradient_set_color_at(g: *mut c_void, pos: f64, rgba: u32);
    fn rq_linear_gradient_delete(g: *mut c_void);
    fn rq_painter_set_brush_gradient(p: *mut c_void, g: *mut c_void);
    fn rq_painter_draw_path(p: *mut c_void, path: *mut c_void);
    fn rq_painter_fill_path(p: *mut c_void, path: *mut c_void);
    fn rq_widget_set_focus_policy(w: Widget, p: i32);
    fn rq_widget_set_focus(w: Widget);
    fn rq_widget_has_focus(w: Widget) -> i32;
    fn rq_widget_set_opacity_effect(w: Widget, o: f64);
    fn rq_widget_clear_opacity_effect(w: Widget);
}

// ---------------------------------------------------------------------------
// P2-4: QImage / QPixmap / QIcon objects
// ---------------------------------------------------------------------------

pub(crate) fn image_from_file(path: &str) -> *mut c_void { unsafe { rq_image_from_file(cs(path).as_ptr()) } }
pub(crate) fn image_new(w: i32, h: i32) -> *mut c_void { unsafe { rq_image_new(w, h) } }
pub(crate) fn image_delete(i: *mut c_void) { unsafe { rq_image_delete(i) } }
pub(crate) fn image_width(i: *mut c_void) -> i32 { unsafe { rq_image_width(i) } }
pub(crate) fn image_height(i: *mut c_void) -> i32 { unsafe { rq_image_height(i) } }
pub(crate) fn image_is_null(i: *mut c_void) -> bool { unsafe { rq_image_is_null(i) != 0 } }
pub(crate) fn image_fill(i: *mut c_void, rgba: u32) { unsafe { rq_image_fill(i, rgba) } }
pub(crate) fn image_scaled(i: *mut c_void, w: i32, h: i32, smooth: bool) -> *mut c_void { unsafe { rq_image_scaled(i, w, h, smooth as i32) } }
pub(crate) fn image_save(i: *mut c_void, path: &str) -> bool { unsafe { rq_image_save(i, cs(path).as_ptr()) != 0 } }

pub(crate) fn pixmap_from_file(path: &str) -> *mut c_void { unsafe { rq_pixmap_from_file(cs(path).as_ptr()) } }
pub(crate) fn pixmap_from_image(i: *mut c_void) -> *mut c_void { unsafe { rq_pixmap_from_image(i) } }
pub(crate) fn pixmap_delete(p: *mut c_void) { unsafe { rq_pixmap_delete(p) } }
pub(crate) fn pixmap_width(p: *mut c_void) -> i32 { unsafe { rq_pixmap_width(p) } }
pub(crate) fn pixmap_height(p: *mut c_void) -> i32 { unsafe { rq_pixmap_height(p) } }
pub(crate) fn pixmap_is_null(p: *mut c_void) -> bool { unsafe { rq_pixmap_is_null(p) != 0 } }
pub(crate) fn pixmap_scaled(p: *mut c_void, w: i32, h: i32, smooth: bool) -> *mut c_void { unsafe { rq_pixmap_scaled(p, w, h, smooth as i32) } }
pub(crate) fn pixmap_save(p: *mut c_void, path: &str) -> bool { unsafe { rq_pixmap_save(p, cs(path).as_ptr()) != 0 } }
pub(crate) fn painter_draw_qimage(p: *mut c_void, i: *mut c_void, x: f64, y: f64, w: f64, h: f64) { unsafe { rq_painter_draw_qimage(p, i, x, y, w, h) } }
pub(crate) fn painter_draw_pixmap(p: *mut c_void, pm: *mut c_void, x: f64, y: f64, w: f64, h: f64) { unsafe { rq_painter_draw_pixmap(p, pm, x, y, w, h) } }

pub(crate) fn icon_from_file(path: &str) -> *mut c_void { unsafe { rq_icon_from_file(cs(path).as_ptr()) } }
pub(crate) fn icon_delete(i: *mut c_void) { unsafe { rq_icon_delete(i) } }
pub(crate) fn icon_is_null(i: *mut c_void) -> bool { unsafe { rq_icon_is_null(i) != 0 } }
pub(crate) fn widget_set_window_icon_obj(w: Widget, i: *mut c_void) { unsafe { rq_widget_set_window_icon_obj(w, i) } }

extern "C" {
    fn rq_image_from_file(path: *const c_char) -> *mut c_void;
    fn rq_image_new(w: i32, h: i32) -> *mut c_void;
    fn rq_image_delete(i: *mut c_void);
    fn rq_image_width(i: *mut c_void) -> i32;
    fn rq_image_height(i: *mut c_void) -> i32;
    fn rq_image_is_null(i: *mut c_void) -> i32;
    fn rq_image_fill(i: *mut c_void, rgba: u32);
    fn rq_image_scaled(i: *mut c_void, w: i32, h: i32, smooth: i32) -> *mut c_void;
    fn rq_image_save(i: *mut c_void, path: *const c_char) -> i32;
    fn rq_pixmap_from_file(path: *const c_char) -> *mut c_void;
    fn rq_pixmap_from_image(i: *mut c_void) -> *mut c_void;
    fn rq_pixmap_delete(p: *mut c_void);
    fn rq_pixmap_width(p: *mut c_void) -> i32;
    fn rq_pixmap_height(p: *mut c_void) -> i32;
    fn rq_pixmap_is_null(p: *mut c_void) -> i32;
    fn rq_pixmap_scaled(p: *mut c_void, w: i32, h: i32, smooth: i32) -> *mut c_void;
    fn rq_pixmap_save(p: *mut c_void, path: *const c_char) -> i32;
    fn rq_painter_draw_qimage(p: *mut c_void, i: *mut c_void, x: f64, y: f64, w: f64, h: f64);
    fn rq_painter_draw_pixmap(p: *mut c_void, pm: *mut c_void, x: f64, y: f64, w: f64, h: f64);
    fn rq_icon_from_file(path: *const c_char) -> *mut c_void;
    fn rq_icon_delete(i: *mut c_void);
    fn rq_icon_is_null(i: *mut c_void) -> i32;
    fn rq_widget_set_window_icon_obj(w: Widget, i: *mut c_void);
}

// ---------------------------------------------------------------------------
// P2-5: drag & drop text
// ---------------------------------------------------------------------------

pub(crate) fn widget_set_accept_drops(w: Widget, on: bool) { unsafe { rq_widget_set_accept_drops(w, on as i32) } }
pub(crate) fn widget_start_drag_text(w: Widget, text: &str) -> i32 { unsafe { rq_widget_start_drag_text(w, cs(text).as_ptr()) } }
pub(crate) fn drop_event_text(ev: *mut c_void) -> String { unsafe { take_string(rq_drop_event_text(ev)) } }
pub(crate) fn drop_event_x(ev: *mut c_void) -> f64 { unsafe { rq_drop_event_x(ev) } }
pub(crate) fn drop_event_y(ev: *mut c_void) -> f64 { unsafe { rq_drop_event_y(ev) } }

extern "C" {
    fn rq_widget_set_accept_drops(w: Widget, on: i32);
    fn rq_widget_start_drag_text(w: Widget, text: *const c_char) -> i32;
    fn rq_drop_event_text(ev: *mut c_void) -> *mut c_char;
    fn rq_drop_event_x(ev: *mut c_void) -> f64;
    fn rq_drop_event_y(ev: *mut c_void) -> f64;
}

// ---------------------------------------------------------------------------
// locale / system color scheme / local hour
// ---------------------------------------------------------------------------
pub(crate) fn locale_system_ui_language() -> String { unsafe { take_string(rq_locale_system_ui_language()) } }
pub(crate) fn style_hints_color_scheme() -> i32 { unsafe { rq_style_hints_color_scheme() } }
pub(crate) fn current_hour() -> i32 { unsafe { rq_current_hour() } }

extern "C" {
    fn rq_locale_system_ui_language() -> *mut c_char;
    fn rq_style_hints_color_scheme() -> i32;
    fn rq_current_hour() -> i32;
}

// ---------------------------------------------------------------------------
// frameless window support
// ---------------------------------------------------------------------------
pub(crate) fn widget_set_window_flag(w: Widget, flag: i32, on: bool) { unsafe { rq_widget_set_window_flag(w, flag, on as i32) } }
pub(crate) fn widget_set_translucent_background(w: Widget, on: bool) { unsafe { rq_widget_set_translucent_background(w, on as i32) } }
pub(crate) fn widget_start_system_move(w: Widget) -> bool { unsafe { rq_widget_start_system_move(w) != 0 } }
pub(crate) fn widget_start_system_resize(w: Widget, edges: i32) -> bool { unsafe { rq_widget_start_system_resize(w, edges) != 0 } }

extern "C" {
    fn rq_widget_set_window_flag(w: Widget, flag: i32, on: i32);
    fn rq_widget_set_translucent_background(w: Widget, on: i32);
    fn rq_widget_start_system_move(w: Widget) -> i32;
    fn rq_widget_start_system_resize(w: Widget, edges: i32) -> i32;
}

// ---------------------------------------------------------------------------
// global mouse coordinates (for manual window dragging/resizing)
// ---------------------------------------------------------------------------
pub(crate) fn mouse_event_global_x(ev: *mut c_void) -> f64 { unsafe { rq_mouse_event_global_x(ev) } }
pub(crate) fn mouse_event_global_y(ev: *mut c_void) -> f64 { unsafe { rq_mouse_event_global_y(ev) } }

extern "C" {
    fn rq_mouse_event_global_x(ev: *mut c_void) -> f64;
    fn rq_mouse_event_global_y(ev: *mut c_void) -> f64;
}

// hide macOS native title text + traffic lights (no-op on other platforms)
pub(crate) fn widget_hide_macos_titlebar_chrome(w: Widget) { unsafe { rq_widget_hide_macos_titlebar_chrome(w) } }
extern "C" { fn rq_widget_hide_macos_titlebar_chrome(w: Widget); }

// drop all registered Rust closures when the QObject is destroyed
pub(crate) fn watch_destroyed(obj: *mut c_void) { unsafe { rq_watch_destroyed(obj) } }
extern "C" { fn rq_watch_destroyed(obj: *mut c_void); }
