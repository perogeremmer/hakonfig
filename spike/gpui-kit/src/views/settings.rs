//! Layar "Pengaturan": tema, bahasa, dan tentang.
//!
//! Read-only: tidak ada file konfigurasi yang ditulis. Skala tampilan dan
//! diagnostik sengaja tidak diporting ke spike — UI ini native, bukan webview.
//!
//! Catatan bahasa: i18n global belum diporting; switch di sini hanya mengubah
//! label pada halaman Pengaturan.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::palette::{self, Palette};

/// Ukuran di halaman ini **tidak** ikut skala tampilan.
///
/// Pengaturan adalah panel kontrol skala itu sendiri: kalau tombolnya membesar
/// bersama teks, posisinya berpindah setiap kali skala diubah dan klik
/// berikutnya mendarat di ruang kosong — sudah terjadi dan dilaporkan sebagai
/// "115/130/150 tidak bisa diklik". Jadi halaman ini memakai ukuran mentah.
fn px(value: f32) -> Pixels {
    gpui_kit::px(value)
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Id,
    En,
}

/// Label halaman Pengaturan per bahasa.
struct L {
    title: &'static str,
    subtitle: &'static str,
    appearance: &'static str,
    light: &'static str,
    dark: &'static str,
    scale: &'static str,
    language: &'static str,
    about: &'static str,
    about_source: &'static str,
    about_tagline: &'static str,
    about_privacy_label: &'static str,
    about_what: &'static str,
    about_privacy: &'static str,
    about_local: &'static str,
}

impl Lang {
    fn t(self) -> L {
        match self {
            Lang::Id => L {
                title: "Pengaturan",
                subtitle: "Tema, bahasa, dan informasi aplikasi.",
                appearance: "Tampilan",
                light: "Terang",
                dark: "Gelap",
                scale: "Skala tampilan",
                language: "Bahasa",
                about: "Tentang",
                about_source: "Kode sumber",
                about_tagline: "Penyiapan provider AI untuk harness lokal",
                about_privacy_label: "PRIVASI",
                about_what: "Hakonfig mengatur provider AI untuk tool seperti Pi, OMP, \
                             OpenCode, dan Hermes: tambah provider, isi key, pilih model, \
                             dan lihat perubahan config sebelum disimpan.",
                about_privacy: "Hakonfig tidak pernah membaca isi API key dan tidak \
                                mengirimkannya ke mana pun. Key dibaca dari config lokal \
                                hanya untuk ditampilkan sebagai ada/tidak.",
                about_local: "Semua data tetap di komputer ini. Tidak ada server, tidak ada \
                              telemetri, tidak ada koneksi keluar kecuali yang kamu jalankan \
                              sendiri.",
            },
            Lang::En => L {
                title: "Settings",
                subtitle: "Theme, language, and app information.",
                appearance: "Appearance",
                light: "Light",
                dark: "Dark",
                scale: "Display scale",
                language: "Language",
                about: "About",
                about_source: "Source code",
                about_tagline: "AI provider setup for your local harness",
                about_privacy_label: "PRIVACY",
                about_what: "Hakonfig sets up AI providers for tools like Pi, OMP, \
                             OpenCode, and Hermes: add a provider, enter the key, pick \
                             models, and review the config diff before saving.",
                about_privacy: "Hakonfig never reads the contents of your API key and never \
                                sends it anywhere. Keys are read from local config only to \
                                show whether one exists.",
                about_local: "Everything stays on this machine. No server, no telemetry, no \
                              outbound connection except the ones you start yourself.",
            },
        }
    }
}

pub struct SettingsView {
    /// Bahasa label halaman ini (lokal, bukan i18n global).
    pub lang: Lang,
}

impl SettingsView {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            lang: Lang::default(),
        }
    }
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p: Palette = palette::palette(cx);
        let dark = palette::dark(cx);
        let l = self.lang.t();

        // --- Tampilan -------------------------------------------------------
        let appearance = card(&p)
            .child(card_title(l.appearance, &p))
            .child(
                h_flex()
                    .gap(px(6.))
                    .items_center()
                    .child(theme_pill("set-theme-light", l.light, !dark, false, &p))
                    .child(theme_pill("set-theme-dark", l.dark, dark, true, &p)),
            )
            .child(
                v_flex()
                    .gap(px(6.))
                    .child(row_label(l.scale, &p))
                    .child(
                        h_flex()
                            .gap(px(5.))
                            .items_center()
                            .children(
                                [
                                    ("scale-90", 0.9f32),
                                    ("scale-100", 1.0),
                                    ("scale-115", 1.15),
                                    ("scale-130", 1.3),
                                    ("scale-150", 1.5),
                                ]
                                .into_iter()
                                .map(|(id, v)| {
                                    scale_pill(id, v, (palette::scale() - v).abs() < 0.001, &p)
                                }),
                            ),
                    ),
            );

        // --- Bahasa ---------------------------------------------------------
        let language = card(&p)
            .child(card_title(l.language, &p))
            .child(
                h_flex()
                    .gap(px(6.))
                    .items_center()
                    .child(lang_pill(
                        "set-lang-id",
                        "Indonesia",
                        self.lang == Lang::Id,
                        Lang::Id,
                        &p,
                        cx,
                    ))
                    .child(lang_pill(
                        "set-lang-en",
                        "English",
                        self.lang == Lang::En,
                        Lang::En,
                        &p,
                        cx,
                    )),
            );

        // --- Tentang --------------------------------------------------------
        let about = card(&p)
            .child(card_title(l.about, &p))
            // Satu kolom dengan jarak 14 px antar blok. Sebelumnya semuanya
            // menempel karena gap kartu cuma 10 dan tiap blok tidak punya
            // jarak sendiri-sendiri.
            .child(
                v_flex()
                    .gap(px(14.))
                    .child(
                        h_flex()
                            .gap(px(12.))
                            .items_center()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(42.))
                                    .flex_shrink_0()
                                    .rounded(px(12.))
                                    .bg(p.surface_muted)
                                    .border_1()
                                    .border_color(p.line)
                                    .child(crate::logos::mark(cx, dark, 27.)),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(px(3.))
                                    .child(
                                        div()
                                            .text_size(px(16.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(p.ink)
                                            .child("Hakonfig"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(p.ink_muted)
                                            .child(l.about_tagline),
                                    ),
                            )
                            .child(chip_text(
                                format!("v{}", crate::VERSION),
                                p.neutral_bg,
                                p.neutral_text,
                            ))
                            .child(chip_text("MIT", p.ok_bg, p.ok_text)),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(relative(1.6))
                            .text_color(p.ink_secondary)
                            .child(l.about_what),
                    )
                    // Privasi: kalimat dipisah jadi blok terpisah supaya terbaca,
                    // bukan satu paragraf padat.
                    .child(
                        v_flex()
                            .gap(px(10.))
                            .p(px(14.))
                            .rounded(px(11.))
                            .bg(p.ok_bg)
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.ok_text)
                                    .child(l.about_privacy_label),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .line_height(relative(1.6))
                                    .text_color(p.ok_text)
                                    .child(l.about_privacy),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .line_height(relative(1.6))
                                    .text_color(p.ok_text)
                                    .child(l.about_local),
                            ),
                    )
                    .child(div().h(px(1.)).w_full().bg(p.line))
                    .child(
                        h_flex()
                            .gap(px(10.))
                            .items_center()
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.ink)
                                    .child(l.about_source),
                            )
                            .child(div().flex_1())
                            .child(
                                h_flex()
                                    .id("repo-link")
                                    .gap(px(6.))
                                    .px(px(10.))
                                    .h(px(30.))
                                    .items_center()
                                    .rounded(px(8.))
                                    .bg(p.surface_muted)
                                    .text_size(px(11.5))
                                    .font_family(palette::MONO)
                                    .text_color(p.brand_text)
                                    .cursor_pointer()
                                    .hover(|s| s.bg(p.brand_soft))
                                    .child(crate::REPO)
                                    .child("↗")
                                    .on_click(|_, _, _| {
                                        open_url("https://github.com/perogeremmer/hakonfig")
                                    }),
                            ),
                    ),
            );

        v_flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(
                v_flex()
                    .id("set-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(24.))
                    .py(px(20.))
                    .gap(px(14.))
                    .child(palette::screen_head(l.title, l.subtitle, &p))
                    .child(appearance)
                    .child(language)
                    .child(about),
            )
    }
}

/// Kartu bagian: sama dengan kartu standar di seluruh aplikasi.
fn card(p: &Palette) -> Div {
    palette::card(p)
}

fn card_title(text: &str, _p: &Palette) -> Div {
    palette::kicker(text)
}

fn row_label<'a>(label: &'a str, p: &Palette) -> Div {
    div()
        .text_size(px(12.))
        .text_color(p.ink_secondary)
        .child(label.to_string())
}

/// Baris label kiri, nilai mono kanan.
#[allow(dead_code)] // dipakai kalau kartu Tentang kembali menampilkan baris nilai
fn row(label: &str, value: String, p: &Palette) -> Div {
    h_flex()
        .w_full()
        .justify_between()
        .items_center()
        .gap(px(12.))
        .child(row_label(label, p))
        .child(
            div()
                .truncate()
                .text_size(px(11.5))
                .font_family(palette::MONO)
                .text_color(p.ink)
                .child(value),
        )
}

fn chip_text(text: impl Into<SharedString>, bg: Hsla, fg: Hsla) -> Div {
    palette::chip_mono(text, bg, fg)
}

/// Pil tema. Sengaja memakai closure mentah (bukan `cx.listener`):
/// `palette::set_dark` butuh `&mut App`, dan handler gpui-kit menerima
/// `&mut App` — `Theme::update` me-refresh semua window.
fn theme_pill(
    id: &'static str,
    label: &'static str,
    active: bool,
    want_dark: bool,
    p: &Palette,
) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(14.))
        .h(px(32.))
        .flex()
        .items_center()
        .rounded_full()
        .cursor_pointer()
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .when(active, |s| {
            s.bg(p.brand_soft)
                .text_color(p.brand_text)
                .font_weight(FontWeight::SEMIBOLD)
        })
        .when(!active, |s| {
            s.bg(p.canvas)
                .border_1()
                .border_color(p.line)
                .text_color(p.ink_secondary)
        })
        .child(label)
        .on_click(move |_, _, cx| palette::set_dark(want_dark, cx))
}

fn lang_pill(
    id: &'static str,
    label: &'static str,
    active: bool,
    lang: Lang,
    p: &Palette,
    cx: &mut Context<SettingsView>,
) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(14.))
        .h(px(32.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .when(active, |s| {
            s.bg(p.brand_soft)
                .text_color(p.brand_text)
                .font_weight(FontWeight::SEMIBOLD)
        })
        .when(!active, |s| {
            s.bg(p.surface)
                .border_1()
                .border_color(p.line)
                .text_color(p.ink_secondary)
                .hover(|s| s.border_color(p.line_strong))
        })
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| {
            if this.lang != lang {
                this.lang = lang;
                cx.notify();
            }
        }))
}

/// Pilihan skala tampilan. Nilainya global (bukan state view), jadi cukup
/// panggil `palette::set_scale` lalu minta semua jendela menggambar ulang.
fn scale_pill(id: &'static str, value: f32, active: bool, p: &Palette) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(54.))
        .flex()
        .justify_center()
        .py(px(5.))
        .rounded(px(8.))
        .text_size(px(12.))
        .font_family(palette::MONO)
        .cursor_pointer()
        .when(active, |s| {
            s.bg(p.brand_soft)
                .text_color(p.brand_text)
                .font_weight(FontWeight::SEMIBOLD)
        })
        .when(!active, |s| {
            s.bg(p.surface)
                .border_1()
                .border_color(p.line)
                .text_color(p.ink_secondary)
                .hover(|s| s.border_color(p.line_strong))
        })
        .child(format!("{:.0}%", value * 100.))
        .on_click(move |_ev, _window, cx: &mut App| {
            palette::set_scale(value);
            cx.refresh_windows();
        })
}

/// Buka URL di browser sistem. Sama seperti tombol "buka folder" di layar
/// Providers: pakai perintah OS, tanpa menambah dependency.
fn open_url(url: &str) {
    #[cfg(target_os = "linux")]
    let cmd = "xdg-open";
    #[cfg(target_os = "macos")]
    let cmd = "open";
    #[cfg(target_os = "windows")]
    let cmd = "explorer";
    let _ = std::process::Command::new(cmd).arg(url).spawn();
}
