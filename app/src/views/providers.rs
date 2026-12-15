//! Layar Providers: header harness, kartu default model, grid kartu provider,
//! pencarian, dan footer status. Semua data dari `App` (yang membacanya lewat
//! `hakonfig_core::api`).

use gpui_kit::assets::IconName;
use gpui_kit::component::{Sizable, h_flex, switch::Switch, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;
use hakonfig_core::engine::model::{EditOp, ProviderSummary};

use crate::app::{App, Nav};
use crate::data::HarnessEntry;
use crate::logos;
use crate::package;
use crate::palette::px;
use crate::palette::{self, Palette};

/// Filter cepat di atas grid provider.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    WithKey,
    NoKey,
    Disabled,
}

impl Filter {
    /// Label tampilan sesuai bahasa aktif.
    pub fn label_in(self, cx: &impl AppContext) -> &'static str {
        crate::i18n::tr(cx, self.label())
    }

    pub fn label(self) -> &'static str {
        match self {
            Filter::All => "Semua",
            Filter::WithKey => "Punya key",
            Filter::NoKey => "Tanpa key",
            Filter::Disabled => "Nonaktif",
        }
    }

    pub fn matches(self, provider: &ProviderSummary) -> bool {
        match self {
            Filter::All => true,
            Filter::WithKey => provider.has_key,
            Filter::NoKey => !provider.has_key,
            Filter::Disabled => !provider.enabled,
        }
    }
}

pub fn render(app: &App, p: &Palette, cx: &mut Context<App>) -> impl IntoElement {
    let mut column = v_flex().w_full().gap(px(14.));

    if app.entries.is_empty() {
        return v_flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .p(px(20.))
            .items_center()
            .justify_center()
            .child(
                v_flex()
                    .w(px(420.))
                    .gap(px(8.))
                    .items_center()
                    .p(px(26.))
                    .rounded(px(16.))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(44.))
                            .rounded(px(12.))
                            .bg(p.brand_soft)
                            .text_color(p.brand_text)
                            .text_size(px(20.))
                            .child(IconName::SquareTerminal),
                    )
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::BOLD)
                            .child(crate::i18n::tr(cx, "Belum ada harness")),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.ink_secondary)
                            .text_center()
                            .child(crate::i18n::tr(
                                cx,
                                "Hakonfig mengatur provider untuk tool seperti Pi, OMP, OpenCode, dan Hermes. Tambahkan satu untuk mulai.",
                            )),
                    )
                    .child(
                        div()
                            .pt(px(4.))
                            .child(
                                palette::brand_button(
                                    p,
                                    "empty-add-harness",
                                    crate::i18n::tr(cx, "Tambah harness baru"),
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open_picker(cx)
                                })),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(p.ink_muted)
                            .child(crate::i18n::tr(cx, "Tool yang sudah punya config terdeteksi otomatis.")),
                    ),
            );
    }

    let Some(entry) = app.active() else {
        return v_flex().flex_1().min_w_0().min_h_0().p(px(20.)).child(
            column
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(p.ink_muted)
                        .child(crate::i18n::tr(cx, "MEMUAT")),
                )
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(crate::i18n::tr(cx, "Membaca konfigurasi harness…")),
                ),
        );
    };

    column = column.child(harness_header(app, p, entry, cx));

    let targets = crate::data::targets();
    if !targets.is_empty() {
        let mut rows = v_flex().gap(px(2.));
        for target in targets {
            rows = rows.child(div().text_size(px(11.5)).text_color(p.ink_secondary).child(
                format!(
                    "{} ({}): {}",
                    target.user,
                    target.home,
                    target.harnesses.join(", ")
                ),
            ));
        }
        let command = format!("hakonfig-cli --target {} providers", targets[0].user);
        column = column.child(
            palette::card(p).child(
                v_flex()
                    .gap(px(6.))
                    .child(palette::kicker("HOME LAIN"))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .line_height(relative(1.5))
                            .text_color(p.ink_secondary)
                            .child(crate::i18n::tr(
                                cx,
                                "Aplikasi desktop hanya mengelola home milikmu; harness di home user lain dikelola lewat CLI:",
                            )),
                    )
                    .child(rows)
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font_family(palette::MONO)
                            .text_color(p.ink_muted)
                            .child(command),
                    ),
            ),
        );
    }

    if let Some(err) = &entry.error {
        column = column.child(
            div()
                .p(px(12.))
                .rounded(px(10.))
                .bg(p.warn_bg)
                .text_color(p.warn_text)
                .text_size(px(12.))
                .child(err.clone()),
        );
    }

    column = column.child(config_files_card(entry, p, cx));
    column = column.child(actions_card(app, p, cx));

    if !app.notices.is_empty() {
        let mut list = v_flex().gap(px(4.));
        for notice in &app.notices {
            let code = notice.code.clone();
            let provider = notice.provider.clone();
            let fix_label = notice.fix.clone().unwrap_or_default();
            let destructive = notice.destructive;
            let has_fix = notice.fix.is_some();
            list = list.child(
                h_flex()
                    .gap(px(8.))
                    .items_start()
                    .child(
                        div()
                            .w(px(6.))
                            .h(px(6.))
                            .mt(px(5.))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(if destructive { p.danger } else { p.warn_text }),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(p.warn_text)
                                    .child(notice.message.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .font_family(palette::MONO)
                                    .text_color(p.ink_muted)
                                    .child(format!("{} · {}", notice.provider, notice.harness)),
                            ),
                    )
                    .when(has_fix, |s| {
                        s.child(
                            div()
                                .id(ElementId::Name(
                                    format!("notice-fix-{code}-{provider}").into(),
                                ))
                                .px(px(10.))
                                .h(px(28.))
                                .flex()
                                .items_center()
                                .flex_shrink_0()
                                .rounded(px(8.))
                                .border_1()
                                .cursor_pointer()
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .when(destructive, |s| {
                                    s.bg(p.danger).border_color(p.danger).text_color(p.on_brand)
                                })
                                .when(!destructive, |s| {
                                    s.bg(p.surface)
                                        .border_color(p.line)
                                        .text_color(p.ink_secondary)
                                        .hover(|s| {
                                            s.bg(p.surface_muted).border_color(p.line_strong)
                                        })
                                })
                                .child(fix_label.clone())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.fix_notice(
                                        code.clone(),
                                        provider.clone(),
                                        fix_label.clone(),
                                        destructive,
                                        cx,
                                    )
                                })),
                        )
                    }),
            );
        }
        column = column.child(
            v_flex()
                .gap(px(4.))
                .p(px(10.))
                .rounded(px(12.))
                .bg(p.warn_bg)
                .border_1()
                .border_color(p.warn_text.opacity(0.25))
                .child(
                    h_flex().gap(px(6.)).items_center().child(
                        div()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.warn_text)
                            .child(format!(
                                "{} {}",
                                app.notices.len(),
                                crate::i18n::tr(cx, "TEMUAN")
                            )),
                    ),
                )
                .child(list),
        );
    }

    let default = entry
        .snapshot
        .as_ref()
        .and_then(|s| s.default_provider.clone().zip(s.default_model.clone()));
    column = column.child(default_model_card(p, default.as_ref(), cx));

    let providers = app.visible_providers();
    column = column.child(
        h_flex()
            .gap(px(10.))
            .items_center()
            .child(
                div()
                    .text_size(px(palette::type_scale::HEADING))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.ink)
                    .child("Providers"),
            )
            .child(palette::chip(
                entry.provider_count.to_string(),
                p.neutral_bg,
                p.neutral_text,
            ))
            .child(div().flex_1())
            .child(
                div()
                    .w(px(300.))
                    .child(palette::text_input(p, &app.query, IconName::Search)),
            ),
    );

    let mut chips = h_flex().gap(px(6.)).items_center().pb(px(2.));
    for filter in [
        Filter::All,
        Filter::WithKey,
        Filter::NoKey,
        Filter::Disabled,
    ] {
        let active = app.filter == filter;
        chips = chips.child(
            div()
                .id(ElementId::Name(format!("filter-{}", filter.label()).into()))
                .px(px(11.))
                .h(px(30.))
                .flex()
                .items_center()
                .rounded_full()
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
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
                .child(filter.label_in(cx))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.filter = filter;
                    cx.notify();
                })),
        );
    }
    column = column.child(chips);

    let mut grid = h_flex().flex_wrap().gap(px(14.)).items_start();
    if providers.is_empty() && entry.error.is_none() {
        grid = grid.child(
            v_flex()
                .w_full()
                .py(px(48.))
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(px(palette::type_scale::BODY))
                        .font_weight(FontWeight::MEDIUM)
                        .child(if app.query_text.trim().is_empty() {
                            crate::i18n::tr(cx, "Belum ada provider di harness ini.")
                        } else {
                            crate::i18n::tr(cx, "Tidak ada provider yang cocok.")
                        }),
                )
                .child(div().text_size(px(11.5)).text_color(p.ink_muted).child(
                    if app.query_text.trim().is_empty() {
                        crate::i18n::tr(cx, "Tambahkan provider lewat form tiga langkah.")
                    } else {
                        crate::i18n::tr(cx, "Coba kata kunci lain, misalnya nama provider.")
                    },
                )),
        );
    }
    for (ix, provider) in providers {
        grid = grid.child(provider_card(app, p, ix, provider, cx));
    }
    column = column.child(grid);

    column = column.child(
        h_flex()
            .flex_shrink_0()
            .pt(px(4.))
            .gap(px(6.))
            .items_center()
            .text_size(px(10.5))
            .text_color(p.ink_muted)
            .child(crate::i18n::tr(
                cx,
                "Setiap perubahan menulis config dan membuat backup otomatis.",
            )),
    );

    // Seluruh halaman yang menggulir. Sebelumnya hanya grid provider yang
    // punya `overflow_y_scroll`, sehingga pada harness besar (pi: 5 provider,
    // 322 model) kartu di atas memakan seluruh tinggi dan grid-nya menyusut
    // sampai tak bisa digulir sama sekali.
    // Revamp: area konten dibatasi lebar comfortable (820 px) supaya baris
    // tidak terlalu panjang di layar besar, dan justify_center supaya kolom
    // konten tidak menempel tepi kiri saat jendela lebar.
    v_flex()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .px(px(24.))
        .py(px(20.))
        .child(
            v_flex()
                .id("providers-scroll")
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_y_scroll()
                .child(
                    v_flex()
                        .w_full()
                        .max_w(px(1180.))
                        .mx_auto()
                        .gap(px(14.))
                        .child(column),
                ),
        )
}

/// Kotak aksi: tiga layar lain dibuka dari sini, bukan dari sidebar atau tab
/// di atas. Sidebar tetap khusus memilih harness.
fn actions_card(_app: &App, p: &Palette, cx: &mut Context<App>) -> impl IntoElement {
    let rows: [(Nav, IconName, &'static str, &'static str); 2] = [
        (
            Nav::Add,
            IconName::Plus,
            crate::i18n::tr(cx, "Tambah provider"),
            crate::i18n::tr(cx, "provider baru untuk harness ini"),
        ),
        (
            Nav::History,
            IconName::Undo,
            crate::i18n::tr(cx, "Riwayat"),
            crate::i18n::tr(cx, "kembalikan config ke versi sebelumnya"),
        ),
    ];

    let card = v_flex()
        .gap(px(10.))
        .p(px(16.))
        .rounded(px(14.))
        .bg(p.surface)
        .border_1()
        .border_color(p.line)
        .shadow_sm()
        .child(
            h_flex()
                .px(px(2.))
                .gap(px(8.))
                .items_center()
                .child(palette::kicker("AKSI"))
                .child(div().flex_1())
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(p.ink_muted)
                        .child(crate::i18n::tr(cx, "Tambah provider dan riwayat backup")),
                ),
        );

    // Dua aksi berdampingan supaya tidak memakan tinggi layar. Tombolnya
    // dibuat tinggi (46 px) dengan ikon besar supaya jelas bisa diklik.
    let mut row = h_flex().gap(px(10.)).items_stretch();
    for (nav, icon, label, hint) in rows {
        row = row.child(
            h_flex()
                .id(ElementId::Name(format!("act-{}", nav.label()).into()))
                .flex_1()
                .min_w_0()
                .gap(px(11.))
                .px(px(12.))
                .h(px(48.))
                .rounded(px(10.))
                .items_center()
                .cursor_pointer()
                .bg(p.surface_muted)
                .border_1()
                .border_color(p.line)
                .hover(|s| s.bg(p.brand_soft).border_color(p.brand))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(28.))
                        .flex_shrink_0()
                        .rounded(px(8.))
                        .bg(p.brand_soft)
                        .text_color(p.brand_text)
                        .text_size(px(15.))
                        .child(icon),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(1.))
                        .child(
                            div()
                                .text_size(px(palette::type_scale::BODY))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.ink)
                                .child(label),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(11.5))
                                .text_color(p.ink_muted)
                                .child(hint),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(15.))
                        .text_color(p.ink_muted)
                        .child("›"),
                )
                .on_click(cx.listener(move |this, _, window, cx| this.set_nav(nav, window, cx))),
        );
    }

    card.child(row)
}

fn harness_header(
    _app: &App,
    p: &Palette,
    entry: &HarnessEntry,
    cx: &mut Context<App>,
) -> impl IntoElement {
    let dark = palette::dark(cx);
    v_flex()
        .gap(px(5.))
        .child(
            h_flex()
                .gap(px(13.))
                .items_center()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(42.))
                        .flex_shrink_0()
                        .rounded(px(12.))
                        .bg(p.brand_soft)
                        .child(logos::logo(cx, dark, &entry.id, 30.)),
                )
                .child(
                    h_flex()
                        .gap(px(10.))
                        .items_center()
                        .child(
                            div()
                                .text_size(px(palette::type_scale::TITLE))
                                .font_weight(FontWeight::BOLD)
                                .line_height(relative(1.2))
                                .text_color(p.ink)
                                .child(entry.name.clone()),
                        )
                        .when_some(entry.version.clone(), |s, v| {
                            s.child(
                                div()
                                    .px(px(8.))
                                    .py(px(2.))
                                    .rounded_full()
                                    .bg(p.neutral_bg)
                                    .text_color(p.neutral_text)
                                    .text_size(px(10.5))
                                    .font_family(palette::MONO)
                                    .child(v),
                            )
                        })
                        .child(div().text_size(px(12.5)).text_color(p.ink_secondary).child(
                            format!(
                                "{} provider · {} model",
                                entry.provider_count,
                                entry.model_count()
                            ),
                        ))
                        .when(entry.experimental, |s| {
                            s.child(
                                div()
                                    .px(px(7.))
                                    .py(px(1.))
                                    .rounded_full()
                                    .bg(p.warn_bg)
                                    .text_color(p.warn_text)
                                    .text_size(px(10.5))
                                    .child(crate::i18n::tr(cx, "eksperimental")),
                            )
                        }),
                )
                .child(div().flex_1())
                .when(
                    entry.installed && package::uninstall_command(&entry.id).is_some(),
                    |s| {
                        s.child(
                            div()
                                .id("uninstall-harness")
                                .px(px(11.))
                                .h(px(30.))
                                .flex()
                                .items_center()
                                .rounded(px(8.))
                                .cursor_pointer()
                                .bg(p.surface)
                                .border_1()
                                .border_color(p.line)
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.ink_secondary)
                                .hover(|s| s.bg(p.surface_muted).border_color(p.line_strong))
                                .child(crate::i18n::tr(cx, "Uninstall"))
                                .on_click(cx.listener(|this, _, _, cx| this.request_uninstall(cx))),
                        )
                    },
                )
                .when(
                    !entry.installed && package::install_command(&entry.id).is_some(),
                    |s| {
                        let id = entry.id.clone();
                        let name = entry.name.clone();
                        s.child(
                            div()
                                .id("install-harness")
                                .px(px(11.))
                                .h(px(30.))
                                .flex()
                                .items_center()
                                .rounded(px(8.))
                                .cursor_pointer()
                                .bg(p.brand_soft)
                                .text_color(p.brand_text)
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .hover(|s| s.bg(p.brand).text_color(p.on_brand))
                                .child(crate::i18n::tr(cx, "Install"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.start_install(id.clone(), name.clone(), cx)
                                })),
                        )
                    },
                )
                // Tombol teks "Refresh" diganti ikon: aksi ini sering dipakai
                // dan maknanya sudah jelas dari simbolnya.
                .child(
                    div()
                        .id("refresh")
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(32.))
                        .rounded(px(9.))
                        .cursor_pointer()
                        .text_size(px(16.))
                        .text_color(p.ink_secondary)
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .hover(|s| s.bg(p.surface_muted).text_color(p.ink))
                        .child(IconName::RotateCw)
                        .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
                ),
        )
        .child(
            h_flex().pl(px(55.)).gap(px(12.)).items_center().child(
                div()
                    .truncate()
                    .flex_1()
                    .text_size(px(11.))
                    .font_family(palette::MONO)
                    .text_color(p.ink_muted)
                    .child(entry.config_path.clone()),
            ),
        )
}

/// Berkas config yang dikelola harness ini, dengan tombol buka folder.
///
/// Membuka folder memakai perintah OS (`xdg-open`/`open`/`explorer`) — sama
/// seperti tombol "open folder" di GUI web, tanpa menambah dependency.
fn config_files_card(entry: &HarnessEntry, p: &Palette, cx: &mut Context<App>) -> impl IntoElement {
    let files = entry
        .snapshot
        .as_ref()
        .map(|s| s.files.clone())
        .unwrap_or_default();

    // Hanya role `models` yang disembunyikan: isinya sudah tampil di kartu
    // provider dan model default, jadi barisnya mubazir.
    //
    // JANGAN menyaring `settings`: pada OMP dan Pi justru `settings.json` yang
    // memuat daftar provider — menyaringnya membuat kartu ini kosong sama
    // sekali (pernah terjadi). Role berbeda tiap harness, jadi patokannya
    // hanya `models`.
    let files: Vec<_> = files
        .into_iter()
        .filter(|file| file.role != "models")
        .collect();

    let mut rows = v_flex().gap(px(2.));
    for file in files {
        let dir = std::path::Path::new(&file.path)
            .parent()
            .map(|d| d.display().to_string())
            .unwrap_or_else(|| file.path.clone());
        rows = rows.child(
            h_flex()
                .id(ElementId::Name(format!("open-{}", file.path).into()))
                .gap(px(8.))
                .items_center()
                .px(px(10.))
                .h(px(32.))
                .rounded(px(8.))
                .cursor_pointer()
                .hover(|s| s.bg(p.surface_muted))
                .on_click(move |_, _, _| open_folder(&dir))
                .child(
                    div()
                        .w(px(110.))
                        .flex_shrink_0()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.ink_secondary)
                        .child(file.role.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(10.5))
                        .font_family(palette::MONO)
                        .text_color(p.ink_muted)
                        .child(file.path.clone()),
                )
                .when(file.sensitive, |s| {
                    s.child(
                        div()
                            .px(px(5.))
                            .rounded(px(4.))
                            .bg(p.warn_bg)
                            .text_color(p.warn_text)
                            .text_size(px(9.))
                            .child(crate::i18n::tr(cx, "kredensial")),
                    )
                })
                .child(palette::chip(
                    if file.exists {
                        crate::i18n::tr(cx, "ada")
                    } else {
                        crate::i18n::tr(cx, "belum ada")
                    },
                    if file.exists { p.ok_bg } else { p.neutral_bg },
                    if file.exists {
                        p.ok_text
                    } else {
                        p.neutral_text
                    },
                ))
                // Barisnya sendiri sudah bisa diklik (membuka folder), jadi
                // tidak perlu teks "buka folder" di setiap baris — cukup
                // chevron sebagai petunjuk halus.
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(13.))
                        .text_color(p.ink_muted)
                        .child("›"),
                ),
        );
    }

    v_flex()
        .w_full()
        .gap(px(10.))
        .p(px(16.))
        .rounded(px(14.))
        .bg(p.surface)
        .border_1()
        .border_color(p.line)
        .shadow_sm()
        .child(
            h_flex()
                .px(px(2.))
                .gap(px(10.))
                .items_center()
                .child(palette::kicker(crate::i18n::tr(cx, "BERKAS CONFIG"))),
        )
        .child(rows)
}

impl App {
    /// Menu aksi provider dirender sebagai overlay di `App` (dialog bawaan
    /// gpui-kit butuh root `Root`, sementara aplikasi memasang `App` langsung).
    fn show_actions(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
        provider: &ProviderSummary,
    ) {
        self.open_provider_actions(provider, cx);
    }
}

fn open_folder(dir: &str) {
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(dir).spawn();
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(dir).spawn();
}

fn default_model_card(
    p: &Palette,
    default: Option<&(String, String)>,
    cx: &mut Context<App>,
) -> impl IntoElement {
    let has_default = default.is_some();
    v_flex()
        .w_full()
        .gap(px(10.))
        .p(px(16.))
        .rounded(px(14.))
        .bg(p.surface)
        .border_1()
        .border_color(p.line)
        .shadow_sm()
        .child(palette::kicker("DEFAULT MODEL"))
        .child(
            h_flex()
                .gap(px(8.))
                .items_center()
                .when_some(default, |s, (provider, model)| {
                    s.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            .size(px(18.))
                            .child(logos::logo(cx, palette::dark(cx), provider, 16.)),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(palette::type_scale::BODY))
                            .font_family(palette::MONO)
                            .text_color(p.ink)
                            .child(model.clone()),
                    )
                })
                .when(!has_default, |s| {
                    s.child(div().text_size(px(11.5)).text_color(p.ink_muted).child(
                        crate::i18n::tr(cx, "Belum diatur — pilih model yang dipakai harness."),
                    ))
                })
                .child(div().flex_1())
                .child(
                    palette::soft_button(
                        p,
                        "default-change",
                        if has_default {
                            crate::i18n::tr(cx, "Ganti")
                        } else {
                            crate::i18n::tr(cx, "Pilih")
                        },
                    )
                    .on_click(
                        cx.listener(|this, _, window, cx| this.open_model_picker(None, window, cx)),
                    ),
                ),
        )
}

fn provider_card(
    app: &App,
    p: &Palette,
    ix: usize,
    provider: ProviderSummary,
    cx: &mut Context<App>,
) -> impl IntoElement {
    let _ = app;
    let dark = palette::dark(cx);
    let key_mode_env = provider.key_mode == "env";
    let enabled = provider.enabled;

    let (key_label, key_bg, key_fg) = if key_mode_env {
        (
            format!(
                "env · {}",
                provider.key_env.clone().unwrap_or_else(|| "—".into())
            ),
            p.neutral_bg,
            p.neutral_text,
        )
    } else if provider.has_key {
        (
            crate::i18n::tr(cx, "✓ key tersimpan").to_string(),
            p.ok_bg,
            p.ok_text,
        )
    } else {
        (
            crate::i18n::tr(cx, "tanpa key").to_string(),
            p.neutral_bg,
            p.neutral_text,
        )
    };

    v_flex()
        .id(format!("provider-{}", provider.id))
        .w(px(300.))
        .gap(px(9.))
        .p(px(14.))
        .rounded(px(14.))
        .bg(p.surface)
        .border_1()
        .border_color(p.line)
        .shadow_sm()
        .hover(|s| s.border_color(p.line_strong))
        .when(!enabled, |s| s.opacity(0.62))
        .child(
            h_flex()
                .gap(px(9.))
                .items_center()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(32.))
                        .flex_shrink_0()
                        .rounded(px(9.))
                        .bg(p.brand_soft)
                        .child(logos::logo(cx, dark, &provider.id, 22.)),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(
                            h_flex()
                                .gap(px(5.))
                                .items_center()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(palette::type_scale::HEADING))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.ink)
                                        .child(provider.name.clone()),
                                )
                                .when(!enabled, |s| {
                                    s.child(
                                        div()
                                            .px(px(5.))
                                            .rounded(px(4.))
                                            .bg(p.neutral_bg)
                                            .text_color(p.neutral_text)
                                            .text_size(px(9.5))
                                            .child(crate::i18n::tr(cx, "nonaktif")),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(10.5))
                                .font_family(palette::MONO)
                                .text_color(p.ink_muted)
                                .child(provider.id.clone()),
                        ),
                )
                .child(
                    div()
                        .id(ElementId::Name(format!("menu-{}", provider.id).into()))
                        .px(px(5.))
                        .py(px(0.))
                        .rounded(px(6.))
                        .text_size(px(13.))
                        .text_color(p.ink_muted)
                        .cursor_pointer()
                        .hover(|s| s.bg(p.surface_muted).text_color(p.ink))
                        .child("…")
                        .on_click(cx.listener({
                            let provider = provider.clone();
                            move |this, _, window, cx| {
                                this.show_actions(window, cx, &provider);
                            }
                        })),
                )
                .child(
                    Switch::new(("sw", ix))
                        .small()
                        .checked(enabled)
                        .when(!provider.can_toggle, |s| s.opacity(0.4))
                        .on_change(cx.listener({
                            let provider_id = provider.id.clone();
                            let can_toggle = provider.can_toggle;
                            move |this, checked: &bool, _, cx| {
                                if !can_toggle {
                                    return;
                                }
                                let success = if *checked {
                                    "Provider diaktifkan"
                                } else {
                                    "Provider dinonaktifkan"
                                };
                                this.apply_op(
                                    EditOp::SetEnabled {
                                        provider_id: provider_id.clone(),
                                        enabled: *checked,
                                    },
                                    success,
                                    cx,
                                );
                            }
                        })),
                ),
        )
        .child(div().h(px(1.)).w_full().bg(p.line))
        .child(
            h_flex()
                .gap(px(6.))
                .items_center()
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(p.ink_secondary)
                        .child(format!(
                            "{} {}",
                            provider.models.len(),
                            crate::i18n::tr(cx, "model")
                        )),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .px(px(6.))
                        .py(px(2.))
                        .rounded(px(5.))
                        .bg(key_bg)
                        .text_color(key_fg)
                        .text_size(px(9.5))
                        .child(key_label),
                ),
        )
        // Daftar model: 3 baris penuh, bukan 2 model yang dipotong. Ini yang
        // mengisi ruang kosong di kartu dan langsung memberi info berguna.
        .when(!provider.models.is_empty(), |s| {
            let mut list = v_flex().gap(px(4.));
            for model in provider.models.iter().take(3) {
                let name = model.name.clone().unwrap_or_else(|| model.id.clone());
                list = list.child(
                    h_flex()
                        .gap(px(6.))
                        .items_center()
                        .child(
                            div()
                                .w(px(4.))
                                .h(px(4.))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(p.line_strong),
                        )
                        .child(
                            div()
                                .truncate()
                                .flex_1()
                                .text_size(px(11.))
                                .font_family(palette::MONO)
                                .text_color(p.ink_secondary)
                                .child(name),
                        )
                        .when(model.reasoning, |s| {
                            s.child(palette::chip("reasoning", p.warn_bg, p.warn_text))
                        }),
                );
            }
            let rest = provider.models.len().saturating_sub(3);
            if rest > 0 {
                list = list.child(
                    div()
                        .pl(px(10.))
                        .text_size(px(10.5))
                        .text_color(p.ink_muted)
                        .child(format!("+{rest} {}", crate::i18n::tr(cx, "model lain"))),
                );
            }
            s.child(list)
        })
        .child(
            div()
                .truncate()
                .text_size(px(10.))
                .font_family(palette::MONO)
                .text_color(p.ink_muted)
                .child(provider.base_url.clone().unwrap_or_else(|| "—".into())),
        )
}
