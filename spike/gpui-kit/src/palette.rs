//! Token warna + tema aplikasi.
//!
//! Nilai di sini adalah salinan `web/styles.src.css` (tema terang & gelap), jadi
//! UI native memakai bahasa visual yang sama dengan GUI web. Modul ini juga
//! menyimpan preferensi tema sebagai global GPUI supaya view mana pun bisa
//! mengubahnya tanpa harus menembus state `App`.

use gpui_kit::assets::IconName;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Theme, ThemeMode, v_flex};
use gpui_kit::*;
use std::sync::atomic::{AtomicU32, Ordering};

pub const SANS: &str = "Plus Jakarta Sans";
pub const MONO: &str = "JetBrains Mono";

/// Skala tipe revamp: lima tingkat yang proporsional.
///
/// Masalah lama: hampir semua teks menumpuk di 10–13 px sehingga layar
/// terbaca datar dan kaku. Sekarang judul (TITLE) jauh di atas badan (BODY),
/// caption (CAP) jauh di bawahnya — mata langsung tahu mana yang penting
/// tanpa harus membaca.
pub mod type_scale {
    /// Judul layar (22): nama harness, "Pengaturan", "Backup".
    pub const TITLE: f32 = 22.;
    /// Judul kartu / nama provider / judul dialog (15).
    pub const HEADING: f32 = 15.;
    /// Badan teks (13.5): isi utama yang dibaca.
    pub const BODY: f32 = 13.5;
    /// Keterangan pendukung (11.5): sub-judul, hint, path.
    #[allow(dead_code)]
    pub const SUB: f32 = 11.5;
    /// Caption / label seksi / chip (10.5).
    pub const CAP: f32 = 10.5;
}

/// Kicker seksi: label kecil huruf kapital di atas judul, misalnya
/// "HARNESS" di sidebar atau "BERKAS CONFIG" di kartu.
///
/// Satu helper supaya semua kicker konsisten: 10 px, SEMIBOLD, warna muted.
pub fn kicker(text: &str) -> Div {
    use type_scale as t;
    div()
        .text_size(px(t::CAP - 0.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(h(0x8a7f6f))
        .child(text.to_string())
}

/// Judul layar + sub-judul dalam satu paket. Judul 22 px BOLD dengan
/// line-height lega; sub 12.5 px warna sekunder. Menggantikan pasangan
/// div 18–20 px + 11 px yang tersebar di tiap layar.
pub fn screen_head(title: &str, sub: &str, p: &Palette) -> Div {
    use type_scale as t;
    v_flex()
        .gap(px(3.))
        .child(
            div()
                .text_size(px(t::TITLE))
                .font_weight(FontWeight::BOLD)
                .line_height(relative(1.2))
                .text_color(p.ink)
                .child(title.to_string()),
        )
        .child(
            div()
                .text_size(px(12.5))
                .line_height(relative(1.45))
                .text_color(p.ink_secondary)
                .child(sub.to_string()),
        )
}

/// Kartu standar revamp: sudut 14, padding 16, bayangan nyata.
///
/// Masalah lama: kartu lama padding 10–14, radius 12, shadow_2xs — kartu
/// menyatu dengan kanvas dan layar terlihat seperti lautan kotak. Sekarang
/// kartu punya napas (padding 16) dan terangkat (shadow_sm).
pub fn card(p: &Palette) -> Div {
    div()
        .w_full()
        .flex_shrink_0()
        .p(px(16.))
        .gap(px(10.))
        .rounded(px(14.))
        .bg(p.surface)
        .border_1()
        .border_color(p.line)
        .shadow_sm()
}

/// Chip status kecil: 10.5 px, padding lega, sudut penuh.
pub fn chip(text: impl Into<SharedString>, bg: Hsla, fg: Hsla) -> Div {
    let text: SharedString = text.into();
    div()
        .px(px(8.))
        .py(px(2.))
        .rounded_full()
        .bg(bg)
        .text_color(fg)
        .text_size(px(type_scale::CAP))
        .font_weight(FontWeight::MEDIUM)
        .child(text)
}

/// Chip mono: untuk id, path, angka teknis. Bedanya dari [`chip`] hanya font.
pub fn chip_mono(text: impl Into<SharedString>, bg: Hsla, fg: Hsla) -> Div {
    let text: SharedString = text.into();
    div()
        .px(px(7.))
        .py(px(1.))
        .rounded(px(5.))
        .bg(bg)
        .text_color(fg)
        .text_size(px(9.5))
        .font_family(MONO)
        .child(text)
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub canvas: Hsla,
    pub surface: Hsla,
    pub surface_muted: Hsla,
    pub line: Hsla,
    pub line_strong: Hsla,
    pub ink: Hsla,
    pub ink_secondary: Hsla,
    pub ink_muted: Hsla,
    pub brand: Hsla,
    pub brand_hover: Hsla,
    pub brand_text: Hsla,
    pub brand_soft: Hsla,
    pub on_brand: Hsla,
    pub ok_bg: Hsla,
    pub ok_text: Hsla,
    pub warn_bg: Hsla,
    pub warn_text: Hsla,
    pub neutral_bg: Hsla,
    pub neutral_text: Hsla,
    pub danger: Hsla,
}

pub fn h(hex: u32) -> Hsla {
    rgb(hex).into()
}

impl Palette {
    pub fn light() -> Self {
        Self {
            // Ruang kerja krem hangat; kartu putih di atasnya terbaca jelas
            // tanpa garis tebal. Kontras kanvas↔kartu jadi pembatas utama.
            canvas: h(0xf3eee7),
            surface: h(0xffffff),
            surface_muted: h(0xece5d8),
            line: h(0xe3d9c8),
            line_strong: h(0xcbbfa9),
            ink: h(0x26211b),
            ink_secondary: h(0x6f6455),
            ink_muted: h(0x877c6b),
            // Brand: maroon bata yang lebih hidup.
            brand: h(0x9b3a4d),
            brand_hover: h(0x862b3e),
            brand_text: h(0x862b3e),
            brand_soft: h(0xf7e5e8),
            on_brand: h(0xffffff),
            ok_bg: h(0xe7f6ee),
            ok_text: h(0x0b5c3b),
            warn_bg: h(0xfff1e0),
            warn_text: h(0x8a4a08),
            neutral_bg: h(0xf1ede5),
            neutral_text: h(0x6b6459),
            danger: h(0xb42318),
        }
    }

    pub fn dark() -> Self {
        Self {
            canvas: h(0x16110f),
            surface: h(0x211b18),
            surface_muted: h(0x2a2320),
            line: h(0x352d28),
            line_strong: h(0x483d36),
            ink: h(0xf6f1eb),
            ink_secondary: h(0xb8aea4),
            ink_muted: h(0x8a8076),
            brand: h(0xa34758),
            brand_hover: h(0xb85c6c),
            brand_text: h(0xdca3ac),
            brand_soft: h(0x2e1b20),
            on_brand: h(0xffffff),
            ok_bg: h(0x16352a),
            ok_text: h(0x8ae8b8),
            warn_bg: h(0x3a2a14),
            warn_text: h(0xf0b563),
            neutral_bg: h(0x2c2622),
            neutral_text: h(0xb8aea4),
            danger: h(0xf09186),
        }
    }

    pub fn of(dark: bool) -> Self {
        if dark {
            Self::dark()
        } else {
            Self::light()
        }
    }
}

/// Skala tampilan global. UI native tidak punya "zoom CSS", jadi semua ukuran
/// di layar dihitung lewat [`px`] dan satu angka inilah pengalinya: teks, jarak,
/// ikon, dan radius ikut membesar bersamaan.
///
/// Default 1.15 karena 13 px terasa kecil di layar 1440p ke atas.
static SCALE: AtomicU32 = AtomicU32::new(1.15f32.to_bits());

pub fn scale() -> f32 {
    f32::from_bits(SCALE.load(Ordering::Relaxed))
}

pub fn set_scale(want: f32) {
    SCALE.store(want.clamp(0.8, 2.0).to_bits(), Ordering::Relaxed);
}

/// Pengganti `gpui::px` yang sudah dikali skala tampilan.
///
/// Modul yang menulis `use crate::palette::px;` menimpa `px` dari prelude, jadi
/// tidak ada satu pun ukuran di layar yang lolos dari skala.
pub fn px(value: f32) -> Pixels {
    gpui_kit::px(value * scale())
}

/// Preferensi tampilan. Satu sumber kebenaran untuk tema, dipakai App maupun
/// view lain (mis. Pengaturan).
#[derive(Clone, Copy, Default)]
pub struct UiPrefs {
    pub dark: bool,
}

impl Global for UiPrefs {}

pub fn dark(cx: &impl AppContext) -> bool {
    cx.read_global(|p: &UiPrefs, _| p.dark)
}

pub fn palette(cx: &impl AppContext) -> Palette {
    Palette::of(dark(cx))
}

/// Pasang palet Hakonfig ke token gpui-kit, supaya Input/Button/Switch ikut.
pub fn apply_theme(p: Palette, dark_mode: bool, cx: &mut App) {
    Theme::change(
        if dark_mode {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        None,
        cx,
    );
    Theme::update(cx, move |t| {
        t.font_family = SANS.into();
        t.mono_font_family = MONO.into();
        t.font_size = px(13.);
        t.mono_font_size = px(12.);
        t.radius = px(9.);
        t.radius_lg = px(14.);

        t.background = p.canvas;
        t.foreground = p.ink;
        t.border = p.line;
        t.input = p.line;
        t.primary = p.brand;
        t.primary_hover = p.brand_hover;
        t.primary_active = p.brand_hover;
        t.primary_foreground = p.on_brand;
        t.secondary = p.surface_muted;
        t.secondary_foreground = p.ink;
        t.secondary_hover = p.line;
        t.muted = p.surface_muted;
        t.muted_foreground = p.ink_secondary;
        t.accent = p.brand_soft;
        t.accent_foreground = p.brand_text;
        t.success = p.ok_text;
        t.warning = p.warn_text;
        t.danger = p.danger;
        t.ring = p.brand;
        t.selection = p.brand_soft;
        t.popover = p.surface;
        t.popover_foreground = p.ink;

        t.sidebar = p.surface_muted;
        t.sidebar_foreground = p.ink;
        t.sidebar_accent = p.brand_soft;
        t.sidebar_accent_foreground = p.brand_text;
        t.sidebar_border = p.line;
        t.sidebar_primary = p.brand;
        t.sidebar_primary_foreground = p.on_brand;
    });
}

pub fn set_dark(want: bool, cx: &mut App) {
    if cx.try_global::<UiPrefs>().map(|p| p.dark) == Some(want) {
        return;
    }
    cx.set_global(UiPrefs { dark: want });
    apply_theme(Palette::of(want), want, cx);
}

#[allow(dead_code)] // seam: dipakai kalau toggle tema pindah ke top bar lagi
pub fn toggle_dark(cx: &mut App) {
    let next = !dark(cx);
    set_dark(next, cx);
}

/// Tombol aksi utama bergaya brand.
///
/// gpui-kit `Button::primary()` mengambil warna dari token `button_primary`
/// yang dibangun dari tema bawaan, bukan dari `ThemeColor` yang kita timpa —
/// hasilnya tombol tampil gelap, bukan maroon. Elemen ini memakai token palet
/// langsung supaya warnanya pasti sama dengan sisa UI.
///
/// Revamp: tinggi 34 px (dari ±26), radius 9, teks 13 px SEMIBOLD, dan
/// `line_height` longgar supaya tombolnya terlihat lapang, bukan penuh.
pub fn brand_button(p: &Palette, id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(14.))
        .h(px(34.))
        .flex()
        .items_center()
        .rounded(px(9.))
        .bg(p.brand)
        .text_color(p.on_brand)
        .text_size(px(type_scale::BODY))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(|s| s.bg(p.brand_hover))
        .child(label.to_string())
}

/// Tombol sekunder (garis tipis) dengan token palet yang sama.
#[allow(dead_code)] // seam untuk view lain
pub fn soft_button(p: &Palette, id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(14.))
        .h(px(34.))
        .flex()
        .items_center()
        .rounded(px(9.))
        .bg(p.surface)
        .border_1()
        .border_color(p.line)
        .text_color(p.ink_secondary)
        .text_size(px(type_scale::BODY))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(|s| s.bg(p.surface_muted).border_color(p.line_strong))
        .child(label.to_string())
}

/// Tombol ghost: tanpa latar, hanya teks. Untuk aksi pelengkap.
#[allow(dead_code)] // seam untuk view lain
pub fn ghost_button(p: &Palette, id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(10.))
        .h(px(30.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .text_color(p.ink_secondary)
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(|s| s.bg(p.surface_muted).text_color(p.ink))
        .child(label.to_string())
}

/// Kotak teks dengan bentuk yang sama di semua layar.
///
/// Default gpui-kit memakai tinggi 24 px (`.small()`) dan latar
/// `theme.background` — di tema terang itu krem, jadi kotak menyatu dengan
/// kanvas dan tidak terbaca sebagai input. Di sini latarnya putih kartu,
/// garisnya `p.line`, tingginya 38 px, dan ikon kiri memberi petunjuk isi.
///
/// Revamp: tinggi 38 (dari 36), radius 10, teks 13.5 px — supaya proporsional
/// dengan tombol 34 px dan mudah diklik.
pub fn text_input(p: &Palette, state: &Entity<InputState>, icon: IconName) -> Input {
    Input::new(state)
        .h(px(38.))
        .text_size(px(type_scale::BODY))
        .rounded(px(10.))
        .bg(p.surface)
        .border_1()
        .border_color(p.line)
        .prefix(
            div()
                .pr(px(3.))
                .text_size(px(14.))
                .text_color(p.ink_muted)
                .child(icon),
        )
}
