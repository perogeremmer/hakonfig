//! Layar "Tambah provider": form tiga langkah (preset → key → model).
//!
//! Memakai `api::list_presets`, `api::preview_edit`, dan (setelah pengguna
//! menekan Terapkan) `api::apply_edit`. Core yang membuat backup sebelum
//! menulis; view ini tidak pernah menulis file config sendiri.

use std::collections::{HashMap, HashSet};

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    h_flex,
    input::{InputEvent, InputState},
    v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::*;
use hakonfig_core::api;
use hakonfig_core::engine::model::ProviderPreset;
use hakonfig_core::engine::model::{
    EditOp, KeyMode, ModelDraft, ProviderDraft, ProviderSummary, TestResult,
};

use crate::logos;
use crate::palette::px;
use crate::palette::{self, Palette};

/// Aturan core: `<PROVIDER_ID>_API_KEY`, huruf besar, `-` → `_`.
fn env_var_name(id: &str) -> String {
    format!("{}_API_KEY", id.to_uppercase().replace('-', "_"))
}

/// Bentuk API key yang lazim untuk provider ini, untuk placeholder.
fn key_placeholder(provider_id: &str) -> &'static str {
    match provider_id.trim().to_ascii_lowercase().as_str() {
        "anthropic" => "sk-ant-...",
        "gemini" | "google-generative-ai" => "AIza...",
        "groq" => "gsk_...",
        "openrouter" => "sk-or-v1-...",
        "xai" => "xai-...",
        "cerebras" => "csk-...",
        "nvidia" => "nvapi-...",
        "fireworks" => "fw_...",
        _ => "sk-...",
    }
}

fn mask_key(key: &str) -> String {
    let tail: String = key
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("••••{tail}")
}

fn fmt_window(n: u64) -> String {
    if n >= 1_000_000 {
        let m = n as f64 / 1_000_000.0;
        if (m - m.round()).abs() < 0.05 {
            format!("{}M ctx", m.round() as u64)
        } else {
            format!("{:.1}M ctx", m)
        }
    } else if n >= 1_000 {
        format!("{}k ctx", n / 1_000)
    } else {
        format!("{} ctx", n)
    }
}

fn chip(_p: &Palette, text: String, bg: Hsla, fg: Hsla) -> impl IntoElement {
    palette::chip(text, bg, fg)
}

fn field(p: &Palette, label: &str, input: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.ink_secondary)
                .child(label.to_string()),
        )
        .child(input)
}

/// Tipe API yang ditawarkan untuk provider custom. Untuk sekarang hanya
/// endpoint OpenAI-compatible; tambahkan opsi lain di sini saat dukungannya
/// menyusul (mis. `anthropic-messages`).
const CUSTOM_APIS: &[&str] = &["openai-completions"];

fn default_custom_api() -> String {
    CUSTOM_APIS[0].to_string()
}

/// Opsi combo Jenis API: daftar yang didukung, ditambah nilai provider saat
/// ini bila berbeda supaya edit provider lama tidak diam-diam mengganti
/// nilainya.
fn custom_api_options(current: &str) -> Vec<String> {
    let mut options: Vec<String> = CUSTOM_APIS.iter().map(|api| api.to_string()).collect();
    let current = current.trim();
    if !current.is_empty() && !options.iter().any(|api| api == current) {
        options.push(current.to_string());
    }
    options
}

/// Combo box Jenis API untuk provider custom.
///
/// Ditulis tangan (bukan komponen dialog gpui-kit) karena aplikasi tidak
/// memakai root `Root`; daftar opsi mengembang di bawah trigger agar tidak
/// terpotong scroll container form.
fn api_combo(
    p: &Palette,
    value: &str,
    options: &[String],
    open: bool,
    cx: &mut Context<AddView>,
) -> impl IntoElement {
    let trigger = h_flex()
        .id("custom-api-trigger")
        .h(px(38.))
        .w_full()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .px(px(12.))
        .rounded(px(10.))
        .bg(p.surface)
        .border_1()
        .border_color(if open { p.brand } else { p.line })
        .cursor_pointer()
        .hover(|s| s.border_color(p.line_strong))
        .child(
            h_flex()
                .gap(px(8.))
                .items_center()
                .min_w_0()
                .child(
                    div()
                        .text_size(px(14.))
                        .text_color(p.ink_muted)
                        .child(IconName::Network),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(palette::type_scale::BODY))
                        .font_family(palette::MONO)
                        .text_color(p.ink)
                        .child(value.to_string()),
                ),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.ink_muted)
                .child(if open {
                    IconName::ChevronUp
                } else {
                    IconName::ChevronDown
                }),
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.custom_api_open = !this.custom_api_open;
            cx.notify();
        }));

    let mut menu = v_flex()
        .id("custom-api-menu")
        .gap(px(2.))
        .p(px(4.))
        .rounded(px(10.))
        .bg(p.surface)
        .border_1()
        .border_color(p.line)
        .shadow_sm();
    for option in options {
        let selected = option == value;
        let picked = option.clone();
        menu = menu.child(
            h_flex()
                .id(ElementId::Name(format!("custom-api-opt-{option}").into()))
                .items_center()
                .justify_between()
                .gap(px(8.))
                .px(px(10.))
                .py(px(8.))
                .rounded(px(7.))
                .cursor_pointer()
                .when(selected, |s| s.bg(p.brand_soft))
                .hover(|s| s.bg(p.canvas))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_family(palette::MONO)
                        .text_color(if selected { p.brand_text } else { p.ink })
                        .child(option.clone()),
                )
                .when(selected, |s| {
                    s.child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.brand_text)
                            .child(IconName::Check),
                    )
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.custom_api = picked.clone();
                    this.custom_api_open = false;
                    cx.notify();
                })),
        );
    }

    v_flex()
        .gap(px(6.))
        .child(trigger)
        .when(open, |s| s.child(menu))
}

/// Dipancarkan setelah `apply_edit` berhasil, supaya `App` memuat ulang
/// config dan menampilkan toast tanpa view ini perlu tahu tentang `App`.
#[derive(Clone, Debug)]
pub enum AddEvent {
    Applied { message: String },
}

pub struct AddView {
    pub harness: String,
    step: u8,
    presets: Vec<ProviderPreset>,
    picked: Option<usize>,
    custom: bool,
    /// Diisi saat form dibuka untuk provider yang sudah ada.
    editing: Option<String>,
    edit_models: Vec<ModelDraft>,
    pending_op: Option<EditOp>,
    applying: bool,
    confirming: bool,
    _apply_task: Option<Task<()>>,

    search: Entity<InputState>,
    _search_sub: Subscription,
    search_text: String,

    key_input: Entity<InputState>,
    _key_sub: Subscription,
    key_text: String,
    key_mode_env: bool,

    model_query_input: Entity<InputState>,
    _model_sub: Subscription,
    model_query: String,

    custom_id: Entity<InputState>,
    custom_name: Entity<InputState>,
    custom_base: Entity<InputState>,
    /// Nilai combo Jenis API untuk provider custom.
    custom_api: String,
    custom_api_open: bool,

    test: Option<Result<TestResult, String>>,
    testing: bool,
    _test_task: Option<Task<()>>,
    /// Hasil crate::i18n::tr(cx, "Sync model") dari endpoint; mengalahkan daftar preset/terpasang.
    synced: Vec<ModelDraft>,
    syncing: bool,
    sync_error: Option<String>,
    /// Auto-sync hanya sekali per sesi form (bukan setiap kembali ke step 3).
    auto_sync_done: bool,
    _sync_task: Option<Task<()>>,

    selected_models: HashSet<String>,
    preview: Option<PreviewState>,
    _preview_task: Option<Task<()>>,
}

/// Ringkasan pratinjau: (baris tambah, baris hapus, nama berkas).
type PreviewState = Result<(usize, usize, Vec<String>), String>;

impl EventEmitter<AddEvent> for AddView {}

impl AddView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| {
            InputState::new(window, cx).placeholder(crate::i18n::tr(cx, "Cari provider…"))
        });
        let search_sub = {
            let st = search.clone();
            cx.subscribe_in(&search, window, move |this, _, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.search_text = st.read(cx).value().to_string();
                    cx.notify();
                }
            })
        };
        let key_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(crate::i18n::tr(cx, "Tempel API key…"))
        });
        let key_sub = {
            let st = key_input.clone();
            cx.subscribe_in(
                &key_input,
                window,
                move |this, _, ev: &InputEvent, _, cx| {
                    if matches!(ev, InputEvent::Change) {
                        this.key_text = st.read(cx).value().to_string();
                        cx.notify();
                    }
                },
            )
        };
        let model_query_input = cx
            .new(|cx| InputState::new(window, cx).placeholder(crate::i18n::tr(cx, "Cari model…")));
        let model_sub = {
            let st = model_query_input.clone();
            cx.subscribe_in(
                &model_query_input,
                window,
                move |this, _, ev: &InputEvent, _, cx| {
                    if matches!(ev, InputEvent::Change) {
                        this.model_query = st.read(cx).value().to_string();
                        cx.notify();
                    }
                },
            )
        };
        let custom_id = cx.new(|cx| InputState::new(window, cx).placeholder("mis. my-provider"));
        let custom_name = cx.new(|cx| {
            InputState::new(window, cx).placeholder(crate::i18n::tr(cx, "Nama tampilan"))
        });
        let custom_base =
            cx.new(|cx| InputState::new(window, cx).placeholder("https://api.example.com/v1"));

        Self {
            harness: String::new(),
            step: 1,
            presets: api::list_presets(),
            picked: None,
            custom: false,
            editing: None,
            edit_models: Vec::new(),
            pending_op: None,
            applying: false,
            confirming: false,
            _apply_task: None,
            search,
            _search_sub: search_sub,
            search_text: String::new(),
            key_input,
            _key_sub: key_sub,
            key_text: String::new(),
            key_mode_env: false,
            model_query_input,
            _model_sub: model_sub,
            model_query: String::new(),
            custom_id,
            custom_name,
            custom_base,
            custom_api: default_custom_api(),
            custom_api_open: false,
            test: None,
            testing: false,
            _test_task: None,
            synced: Vec::new(),
            syncing: false,
            sync_error: None,
            auto_sync_done: false,
            _sync_task: None,
            selected_models: HashSet::new(),
            preview: None,
            _preview_task: None,
        }
    }

    pub fn set_harness(&mut self, harness: String, cx: &mut Context<Self>) {
        if self.harness != harness {
            self.harness = harness;
            self.test = None;
            self.preview = None;
            self.pending_op = None;
            self.editing = None;
            self.edit_models.clear();
            self.applying = false;
            self.confirming = false;
            self.step = 1;
            cx.notify();
        }
    }

    /// Buang seluruh isi form; dipakai saat pengguna keluar ke Providers.
    pub fn abandon(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.step = 1;
        self.picked = None;
        self.custom = false;
        self.editing = None;
        self.edit_models.clear();
        self.test = None;
        self.testing = false;
        self.synced.clear();
        self.syncing = false;
        self.sync_error = None;
        self.preview = None;
        self.pending_op = None;
        self.applying = false;
        self.confirming = false;
        self.key_mode_env = false;
        self.key_text.clear();
        self.custom_api = default_custom_api();
        self.custom_api_open = false;
        self.selected_models.clear();
        self.search_text.clear();
        self.model_query.clear();
        self.key_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.custom_id
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.custom_name
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.custom_base
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.search
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.model_query_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        cx.notify();
    }

    /// Buka form dalam mode edit: field custom diisi data provider yang sudah
    /// ada, model terpasang dipilih, dan key hanya diganti kalau diisi ulang.
    pub fn begin_edit(
        &mut self,
        provider: &ProviderSummary,
        step: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editing = Some(provider.id.clone());
        self.edit_models = provider
            .models
            .iter()
            .map(|model| ModelDraft {
                id: model.id.clone(),
                name: model.name.clone(),
                context_window: model.context_window,
                max_tokens: model.max_tokens,
                reasoning: model.reasoning,
            })
            .collect();
        self.selected_models = provider.models.iter().map(|m| m.id.clone()).collect();
        // Provider yang ada di katalog ditampilkan sebagai kartu preset (identitas
        // read-only), sama seperti saat menambah. Hanya provider custom yang
        // memakai field, dan itu pun tanpa ID/nama yang bisa diubah.
        match self
            .presets
            .iter()
            .position(|preset| preset.id == provider.id)
        {
            Some(ix) => {
                self.picked = Some(ix);
                self.custom = false;
            }
            None => {
                self.picked = None;
                self.custom = true;
            }
        }
        self.step = step.clamp(2, 3);
        self.test = None;
        self.testing = false;
        self.synced.clear();
        self.syncing = false;
        self.sync_error = None;
        self.auto_sync_done = false;
        self.preview = None;
        self.pending_op = None;
        self.applying = false;
        self.confirming = false;
        self.key_text.clear();
        self.key_mode_env = provider.key_mode == "env";

        let id = provider.id.clone();
        let name = provider.name.clone();
        let base_url = provider.base_url.clone().unwrap_or_default();
        let api = provider
            .api
            .clone()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(default_custom_api);
        self.custom_api = api;
        self.custom_api_open = false;
        self.custom_id
            .update(cx, |state, cx| state.set_value(id, window, cx));
        self.custom_name
            .update(cx, |state, cx| state.set_value(name, window, cx));
        self.custom_base
            .update(cx, |state, cx| state.set_value(base_url, window, cx));
        self.key_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.sync_key_placeholder(window, cx);
        if self.step == 3 {
            self.maybe_auto_sync(cx);
        }
        cx.notify();
    }

    /// (id, name, base_url, api) — dari preset yang dipilih atau field Custom.
    fn provider_meta(&self, cx: &App) -> Option<(String, String, String, String)> {
        if self.custom {
            let id = self.custom_id.read(cx).value().trim().to_string();
            let name = self.custom_name.read(cx).value().trim().to_string();
            let base_url = self.custom_base.read(cx).value().trim().to_string();
            let api = self.custom_api.trim().to_string();
            let api = if api.is_empty() {
                default_custom_api()
            } else {
                api
            };
            if id.is_empty() || base_url.is_empty() {
                return None;
            }
            let name = if name.is_empty() { id.clone() } else { name };
            Some((id, name, base_url, api))
        } else {
            let pr = self.presets.get(self.picked?)?;
            Some((
                pr.id.clone(),
                pr.name.clone(),
                pr.base_url.clone(),
                pr.api.clone(),
            ))
        }
    }

    /// Daftar model untuk langkah 3: model terpasang (saat edit), preset,
    /// lalu fallback ke hasil tes koneksi.
    fn model_rows(&self) -> Vec<ModelDraft> {
        if !self.synced.is_empty() {
            return self.synced.clone();
        }
        if let Some(editing) = &self.editing {
            let mut rows = self.edit_models.clone();
            if let Some(preset) = self.presets.iter().find(|preset| &preset.id == editing) {
                for model in &preset.models {
                    if !rows.iter().any(|row| row.id == model.id) {
                        rows.push(ModelDraft {
                            id: model.id.clone(),
                            name: model.name.clone(),
                            context_window: model.context_window,
                            max_tokens: model.max_tokens,
                            reasoning: model.reasoning,
                        });
                    }
                }
            }
            return rows;
        }
        if !self.custom
            && let Some(pr) = self.picked.and_then(|ix| self.presets.get(ix))
            && !pr.models.is_empty()
        {
            return pr
                .models
                .iter()
                .map(|m| ModelDraft {
                    id: m.id.clone(),
                    name: m.name.clone(),
                    context_window: m.context_window,
                    max_tokens: m.max_tokens,
                    reasoning: m.reasoning,
                })
                .collect();
        }
        if let Some(Ok(tr)) = &self.test {
            return tr
                .models_sample
                .iter()
                .map(|id| ModelDraft {
                    id: id.clone(),
                    name: None,
                    context_window: None,
                    max_tokens: None,
                    reasoning: false,
                })
                .collect();
        }
        Vec::new()
    }

    /// Placeholder field key mengikuti bentuk key provider yang dipilih,
    /// supaya pengguna tahu gambaran key-nya (mis. `gsk_...`, `sk-ant-...`).
    fn sync_key_placeholder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let hint = if self.custom {
            let id = self.custom_id.read(cx).value().trim().to_string();
            key_placeholder(&id)
        } else {
            self.picked
                .and_then(|ix| self.presets.get(ix))
                .map(|preset| key_placeholder(&preset.id))
                .unwrap_or("sk-...")
        };
        let text = format!("Tempel API key… ({hint})");
        self.key_input
            .update(cx, |state, cx| state.set_placeholder(text, window, cx));
    }

    fn pick_preset(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.picked = Some(ix);
        self.custom = false;
        self.reset_flow();
        self.step = 2;
        self.sync_key_placeholder(window, cx);
    }

    fn pick_custom(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.picked = None;
        self.custom = true;
        self.reset_flow();
        self.custom_api = default_custom_api();
        self.custom_api_open = false;
        self.step = 2;
        self.sync_key_placeholder(window, cx);
    }

    fn reset_flow(&mut self) {
        self.test = None;
        self.testing = false;
        self.synced.clear();
        self.syncing = false;
        self.sync_error = None;
        self.auto_sync_done = false;
        self.preview = None;
        self.pending_op = None;
        self.editing = None;
        self.edit_models.clear();
        self.applying = false;
        self.confirming = false;
        self.key_mode_env = false;
        self.custom_api_open = false;
        self.selected_models.clear();
    }

    fn goto_step3(&mut self, cx: &mut Context<Self>) {
        self.selected_models = self.model_rows().iter().map(|m| m.id.clone()).collect();
        self.preview = None;
        self.custom_api_open = false;
        self.step = 3;
        // Daftar preset sering tertinggal dari endpoint (mis. DeepSeek chat /
        // reasoner lama). Langsung ambil daftar asli saat halaman model dibuka.
        self.maybe_auto_sync(cx);
    }

    fn run_test(&mut self, cx: &mut Context<Self>) {
        if self.testing {
            return;
        }
        let Some((id, _name, base_url, api_kind)) = self.provider_meta(cx) else {
            return;
        };
        let key = if self.key_mode_env {
            std::env::var(env_var_name(&id)).unwrap_or_default()
        } else {
            self.key_text.trim().to_string()
        };
        let harness = (!self.harness.is_empty()).then(|| self.harness.clone());
        self.testing = true;
        self.test = None;
        self._test_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    crate::net::test_connection(base_url, api_kind, key, harness, Some(id))
                })
                .await;
            this.update(cx, |this, cx| {
                this.test = Some(result);
                this.testing = false;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// Auto-sync saat halaman model pertama kali dibuka, hanya bila ada
    /// kredensial yang bisa dipakai. Gagal sync tetap menyisakan daftar preset.
    fn maybe_auto_sync(&mut self, cx: &mut Context<Self>) {
        if self.auto_sync_done || self.syncing {
            return;
        }
        self.auto_sync_done = true;
        let Some((id, _, _, _)) = self.provider_meta(cx) else {
            return;
        };
        let keyless = self
            .presets
            .iter()
            .find(|preset| preset.id == id)
            .map(|preset| !preset.key_required)
            .unwrap_or(false);
        let env_value = self
            .key_mode_env
            .then(|| std::env::var(env_var_name(&id)).ok())
            .flatten();
        let editing_stored = self.editing.is_some()
            && (!self.harness.is_empty())
            && api::stored_key(self.harness.clone(), id.clone())
                .ok()
                .is_some_and(|value| !value.is_empty());
        if !auto_sync_key_ready(
            self.key_text.trim(),
            env_value.as_deref(),
            editing_stored,
            keyless,
        ) {
            return;
        }
        self.run_sync(cx);
    }

    /// Ambil daftar model langsung dari endpoint provider yang sedang diisi.
    /// Metadata preset (nama/max token/reasoning) tetap dipakai untuk id yang
    /// dikenal; context window dari endpoint selalu menang.
    fn run_sync(&mut self, cx: &mut Context<Self>) {
        if self.syncing {
            return;
        }
        let Some((id, _name, base_url, api_kind)) = self.provider_meta(cx) else {
            self.sync_error = Some("Lengkapi dulu identitas provider.".to_string());
            cx.notify();
            return;
        };
        let harness = (!self.harness.is_empty()).then(|| self.harness.clone());
        let key = if self.key_mode_env {
            std::env::var(env_var_name(&id)).unwrap_or_default()
        } else if !self.key_text.trim().is_empty() {
            self.key_text.trim().to_string()
        } else {
            // Mode kelola model: key tidak diketik ulang, jadi pakai yang
            // tersimpan di config harness.
            match harness.clone() {
                Some(h) => api::stored_key(h, id.clone()).unwrap_or_default(),
                None => String::new(),
            }
        };
        let preset = self.presets.iter().find(|p| p.id == id).cloned();
        let provider_id = id.clone();
        self.syncing = true;
        self.sync_error = None;
        // Sync = GANTI, bukan tambah. Daftar lokal (model hasil config yang
        // sudah ada + katalog preset) dibuang dulu supaya hasil sync tidak
        // menempel di belakang model lama yang mungkin sudah tidak ada di
        // endpoint.
        self.synced.clear();
        self.edit_models.clear();
        self.selected_models.clear();
        self._sync_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let live = crate::net::fetch_models(
                        base_url,
                        api_kind,
                        key,
                        harness,
                        Some(provider_id.clone()),
                    )?;
                    let ids: Vec<String> = live.iter().map(|m| m.id.clone()).collect();
                    let hints = api::reasoning_hints(provider_id, ids).unwrap_or_default();
                    Ok::<_, String>((live, hints))
                })
                .await;
            this.update(cx, |this, cx| {
                this.syncing = false;
                match result {
                    Ok((live, hints)) => {
                        let hint_map: HashMap<String, bool> =
                            hints.into_iter().map(|h| (h.id, h.reasoning)).collect();
                        let mut rows = Vec::with_capacity(live.len());
                        for option in live {
                            let known = preset.as_ref().and_then(|preset| {
                                preset.models.iter().find(|model| model.id == option.id)
                            });
                            rows.push(ModelDraft {
                                id: option.id.clone(),
                                name: known.and_then(|model| model.name.clone()),
                                context_window: option
                                    .context_window
                                    .or_else(|| known.and_then(|model| model.context_window)),
                                max_tokens: known.and_then(|model| model.max_tokens),
                                reasoning: known.map(|model| model.reasoning).unwrap_or(false)
                                    || hint_map.get(&option.id).copied().unwrap_or(false),
                            });
                        }
                        // Hasil sync menggantikan seluruh daftar: pilihan
                        // direset ke model yang benar-benar ada di endpoint.
                        this.edit_models.clear();
                        this.selected_models = rows.iter().map(|m| m.id.clone()).collect();
                        this.synced = rows;
                        this.test = None;
                    }
                    Err(error) => {
                        // Gagal sync: daftar lama dipulihkan supaya pengguna
                        // tidak kehilangan konteks, tapi pesannya jelas.
                        this.sync_error = Some(error)
                    }
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn run_preview(&mut self, cx: &mut Context<Self>) {
        let Some((id, name, base_url, api_kind)) = self.provider_meta(cx) else {
            self.preview = Some(Err("Lengkapi dulu identitas provider.".to_string()));
            cx.notify();
            return;
        };
        if self.harness.is_empty() {
            self.preview = Some(Err(crate::i18n::tr(
                cx,
                "Pilih harness aktif terlebih dahulu.",
            )
            .to_string()));
            cx.notify();
            return;
        }
        let models: Vec<ModelDraft> = self
            .model_rows()
            .into_iter()
            .filter(|m| self.selected_models.contains(&m.id))
            .collect();
        if models.is_empty() {
            self.preview = Some(Err(
                crate::i18n::tr(cx, "Pilih minimal satu model.").to_string()
            ));
            cx.notify();
            return;
        }
        let draft = ProviderDraft {
            id,
            name,
            base_url,
            api: api_kind,
            key: if self.key_mode_env {
                None
            } else {
                Some(self.key_text.trim().to_string())
            },
            key_mode: Some(if self.key_mode_env {
                KeyMode::Env
            } else {
                KeyMode::Inline
            }),
            models,
        };
        let harness = self.harness.clone();
        self.preview = None;
        self.pending_op = Some(EditOp::Upsert(draft.clone()));
        self._preview_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    api::preview_edit(harness, EditOp::Upsert(draft))
                        .map(|pr| (pr.will_create.len(), pr.will_modify.len(), pr.warnings))
                })
                .await;
            this.update(cx, |this, cx| {
                this.preview = Some(result);
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// Konfirmasi sebelum menulis. Overlay dirender view ini karena dialog
    /// bawaan gpui-kit butuh root `Root`.
    fn confirm_apply(&mut self, cx: &mut Context<Self>) {
        if self.pending_op.is_none() || !matches!(self.preview, Some(Ok(_))) {
            return;
        }
        self.confirming = true;
        cx.notify();
    }

    fn confirm_overlay(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(op) = self.pending_op.clone() else {
            return div().into_any_element();
        };
        let Some(Ok((create, modify, warnings))) = self.preview.clone() else {
            return div().into_any_element();
        };

        let mut warn_rows = v_flex().gap(px(3.));
        for warning in &warnings {
            warn_rows = warn_rows.child(
                div()
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(6.))
                    .bg(p.warn_bg)
                    .text_color(p.warn_text)
                    .text_size(px(10.5))
                    .child(warning.clone()),
            );
        }

        div()
            .id("apply-backdrop")
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(black().opacity(0.4))
            .on_click(cx.listener(|this, _, _, cx| {
                this.confirming = false;
                cx.notify();
            }))
            .child(
                v_flex()
                    .id("apply-card")
                    .w(px(440.))
                    .gap(px(10.))
                    .p(px(14.))
                    .rounded(px(14.))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .shadow_lg()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .child(crate::i18n::tr(cx, "Terapkan perubahan")),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(p.ink_secondary)
                            .child(format!(
                                "{create} file baru, {modify} file diubah. Backup dibuat \
                                 sebelum penulisan."
                            )),
                    )
                    .when(!warnings.is_empty(), |s| s.child(warn_rows))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .justify_end()
                            .child(
                                palette::soft_button(
                                    p,
                                    "apply-cancel",
                                    crate::i18n::tr(cx, "Batal"),
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.confirming = false;
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                palette::brand_button(
                                    p,
                                    "apply-ok",
                                    crate::i18n::tr(cx, "Terapkan"),
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.confirming = false;
                                        this.apply_now(op.clone(), cx);
                                    },
                                )),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn apply_now(&mut self, op: EditOp, cx: &mut Context<Self>) {
        if self.harness.is_empty() || self.applying {
            return;
        }
        self.applying = true;
        let harness = self.harness.clone();
        self._apply_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { api::apply_edit(harness, op) })
                .await;
            this.update(cx, |this, cx| {
                this.applying = false;
                match result {
                    Ok(applied) => {
                        this.step = 1;
                        this.editing = None;
                        this.edit_models.clear();
                        this.pending_op = None;
                        this.preview = None;
                        this.selected_models.clear();
                        this.test = None;
                        this.key_text.clear();
                        let mut message = format!(
                            "{} {}",
                            applied.files_written.len(),
                            crate::i18n::tr(cx, "file ditulis")
                        );
                        if !applied.warnings.is_empty() {
                            message.push_str(&format!(" · {} peringatan", applied.warnings.len()));
                        }
                        cx.emit(AddEvent::Applied { message });
                    }
                    Err(error) => {
                        this.preview = Some(Err(error));
                    }
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn stepper(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let mut row = h_flex().gap(px(8.)).items_center();
        for (n, label) in [
            (1u8, crate::i18n::tr(cx, "Pilih provider")),
            (2, "Key"),
            (3, "Model"),
        ] {
            let active = self.step == n;
            let done = self.step > n;
            row = row
                .child(
                    h_flex()
                        .id(format!("step-{n}"))
                        .gap(px(8.))
                        .px(px(10.))
                        .h(px(34.))
                        .flex()
                        .items_center()
                        .rounded_full()
                        .text_size(px(12.5))
                        .font_weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .when(active, |s| s.bg(p.brand_soft).text_color(p.brand_text))
                        .when(!active, |s| {
                            s.bg(p.surface)
                                .border_1()
                                .border_color(p.line)
                                .text_color(if done { p.ink_secondary } else { p.ink_muted })
                        })
                        // Nomor langkah jadi lingkaran: cepat dipindai mata.
                        .child(
                            div()
                                .size(px(20.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .bg(if active { p.brand } else { p.surface_muted })
                                .text_color(if active { p.on_brand } else { p.ink_muted })
                                .text_size(px(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(n.to_string()),
                        )
                        .child(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            // Saat edit, langkah 1 (pilih provider) dikunci:
                            // identitas provider tidak boleh berganti.
                            if this.editing.is_some() && n == 1 {
                                return;
                            }
                            if n < this.step {
                                this.step = n;
                                cx.notify();
                            }
                        })),
                )
                .when(n < 3, |s| s.child(div().w(px(22.)).h(px(1.)).bg(p.line)));
        }
        row
    }

    fn step1(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = palette::dark(cx);
        let q = self.search_text.trim().to_lowercase();
        let mut grid = h_flex().w_full().flex_wrap().gap(px(10.)).items_start();
        let mut shown = 0usize;
        for (ix, pr) in self.presets.iter().enumerate() {
            if !q.is_empty() {
                let hay = format!("{} {}", pr.name, pr.id).to_lowercase();
                if !hay.contains(&q) {
                    continue;
                }
            }
            shown += 1;
            grid = grid.child(self.preset_card(p, ix, pr, cx));
        }
        grid = grid.child(
            v_flex()
                .id("preset-custom")
                .flex_grow(1.)
                .flex_basis(px(220.))
                .min_w(px(0.))
                .max_w(px(360.))
                .gap(px(6.))
                .p(px(12.))
                .rounded(px(12.))
                .bg(p.surface_muted)
                .border_1()
                .border_color(if self.custom { p.brand } else { p.line })
                .shadow_2xs()
                .hover(|s| s.border_color(p.line_strong))
                .child(
                    h_flex()
                        .gap(px(6.))
                        .items_center()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(30.))
                                .flex_shrink_0()
                                .rounded(px(8.))
                                .bg(p.neutral_bg)
                                .child(logos::logo(cx, dark, "custom", 20.)),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Custom…"),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .line_height(relative(1.45))
                        .text_color(p.ink_muted)
                        .child(crate::i18n::tr(
                            cx,
                            "Isi sendiri id, base URL, dan jenis API.",
                        )),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.pick_custom(window, cx);
                    cx.notify();
                })),
        );

        v_flex()
            .gap(px(12.))
            .child(
                h_flex()
                    .gap(px(10.))
                    .items_center()
                    .child(div().w(px(340.)).child(palette::text_input(
                        p,
                        &self.search,
                        IconName::Search,
                    )))
                    .child(chip(
                        p,
                        format!("{shown} preset"),
                        p.neutral_bg,
                        p.neutral_text,
                    ))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(p.ink_muted)
                            .child(crate::i18n::tr(cx, "Klik kartu untuk lanjut ke langkah 2.")),
                    ),
            )
            .when(shown == 0 && !q.is_empty(), |s| {
                s.child(
                    div()
                        .py(px(20.))
                        .text_size(px(12.))
                        .text_color(p.ink_muted)
                        .child(crate::i18n::tr(
                            cx,
                            "Tidak ada preset yang cocok. Gunakan kartu Custom.",
                        )),
                )
            })
            .child(grid)
    }

    fn preset_card(
        &self,
        p: &Palette,
        ix: usize,
        pr: &ProviderPreset,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = !self.custom && self.picked == Some(ix);
        let dark = palette::dark(cx);
        let (badge_bg, badge_fg) = match pr.badge.as_deref() {
            Some("free") => (p.ok_bg, p.ok_text),
            Some("local") => (p.brand_soft, p.brand_text),
            _ => (p.neutral_bg, p.neutral_text),
        };
        v_flex()
            .id(format!("preset-{}", pr.id))
            // Lebar mengikuti ruang: baris selalu penuh, tidak ada sisa di kanan.
            .flex_grow(1.)
            .flex_basis(px(240.))
            .min_w(px(0.))
            .max_w(px(380.))
            .gap(px(8.))
            .p(px(14.))
            .rounded(px(14.))
            .bg(p.surface)
            .border_1()
            .border_color(if selected { p.brand } else { p.line })
            .shadow_sm()
            .hover(|s| s.border_color(p.line_strong))
            .child(
                h_flex()
                    .gap(px(6.))
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(30.))
                            .flex_shrink_0()
                            .rounded(px(8.))
                            .bg(p.neutral_bg)
                            .child(logos::logo(cx, dark, &pr.id, 20.)),
                    )
                    .child(
                        div()
                            .truncate()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(palette::type_scale::HEADING))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.ink)
                            .child(pr.name.clone()),
                    )
                    .when_some(pr.badge.clone(), |s, b| {
                        s.child(chip(p, b, badge_bg, badge_fg))
                    }),
            )
            .child(
                div()
                    .truncate()
                    .text_size(px(10.5))
                    .font_family(palette::MONO)
                    .text_color(p.ink_muted)
                    .child(pr.id.clone()),
            )
            .child(
                h_flex()
                    .gap(px(6.))
                    .items_center()
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.ink_secondary)
                            .child(format!("{} model", pr.models.len())),
                    )
                    .when(!pr.key_required, |s| {
                        s.child(chip(p, "tanpa key".to_string(), p.ok_bg, p.ok_text))
                    }),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.pick_preset(ix, window, cx);
                cx.notify();
            }))
    }

    fn step2(
        &self,
        p: &Palette,
        meta: Option<&(String, String, String, String)>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = palette::dark(cx);
        let mut col = v_flex().w_full().gap(px(12.));

        if self.custom {
            let editing = self.editing.is_some();
            if editing {
                // ID dan nama provider yang sudah ada tidak boleh berubah:
                // key/backup dan referensi model memakai id itu.
                let id = self.custom_id.read(cx).value().to_string();
                let name = self.custom_name.read(cx).value().to_string();
                let name = if name.trim().is_empty() {
                    id.clone()
                } else {
                    name
                };
                col = col.child(
                    h_flex()
                        .gap(px(8.))
                        .items_center()
                        .p(px(13.))
                        .rounded(px(12.))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .shadow_2xs()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(32.))
                                .flex_shrink_0()
                                .rounded(px(8.))
                                .bg(p.neutral_bg)
                                .child(logos::logo(cx, dark, &id, 22.)),
                        )
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(FontWeight::BOLD)
                                .child(name),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(10.5))
                                .font_family(palette::MONO)
                                .text_color(p.ink_muted)
                                .child(id),
                        ),
                );
            } else {
                col = col
                    .child(
                        div()
                            .text_size(px(palette::type_scale::HEADING))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.ink)
                            .child(crate::i18n::tr(cx, "Provider custom")),
                    )
                    .child(field(
                        p,
                        crate::i18n::tr(cx, "ID provider"),
                        palette::text_input(p, &self.custom_id, IconName::SquareTerminal),
                    ))
                    .child(field(
                        p,
                        crate::i18n::tr(cx, "Nama"),
                        palette::text_input(p, &self.custom_name, IconName::CircleUser),
                    ));
            }
            let api_options = custom_api_options(&self.custom_api);
            col = col
                .child(field(
                    p,
                    "Base URL",
                    palette::text_input(p, &self.custom_base, IconName::Globe),
                ))
                .child(field(
                    p,
                    crate::i18n::tr(cx, "Jenis API"),
                    api_combo(p, &self.custom_api, &api_options, self.custom_api_open, cx),
                ));
        } else if let Some(pr) = self.picked.and_then(|ix| self.presets.get(ix)) {
            col = col.child(
                v_flex()
                    .gap(px(9.))
                    .p(px(14.))
                    .rounded(px(14.))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .shadow_sm()
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .items_center()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(36.))
                                    .flex_shrink_0()
                                    .rounded(px(10.))
                                    .bg(p.neutral_bg)
                                    .child(logos::logo(cx, dark, &pr.id, 24.)),
                            )
                            .child(
                                div()
                                    .text_size(px(palette::type_scale::HEADING))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.ink)
                                    .child(pr.name.clone()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(11.))
                                    .font_family(palette::MONO)
                                    .text_color(p.ink_muted)
                                    .child(pr.id.clone()),
                            ),
                    )
                    .child(
                        div()
                            .truncate()
                            .w_full()
                            .text_size(px(11.5))
                            .font_family(palette::MONO)
                            .text_color(p.ink_secondary)
                            .child(pr.base_url.clone()),
                    )
                    .child(
                        h_flex()
                            .gap(px(6.))
                            .items_center()
                            .child(chip(
                                p,
                                format!("api: {}", pr.api),
                                p.neutral_bg,
                                p.neutral_text,
                            ))
                            .when_some(pr.docs_url.clone(), |s, u| {
                                s.child(chip(p, u, p.neutral_bg, p.neutral_text))
                            }),
                    )
                    .when(!pr.notes.is_empty(), |s| {
                        s.child(
                            div()
                                .text_size(px(10.5))
                                .text_color(p.ink_muted)
                                .child(pr.notes.clone()),
                        )
                    }),
            );
        }

        let env_name = meta
            .map(|m| env_var_name(&m.0))
            .unwrap_or_else(|| "—".to_string());
        let env_present = meta
            .map(|m| {
                !std::env::var(env_var_name(&m.0))
                    .unwrap_or_default()
                    .is_empty()
            })
            .unwrap_or(false);
        col = col.child(
            v_flex()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.ink_muted)
                        .child(crate::i18n::tr(cx, "MODE API KEY")),
                )
                .child(
                    h_flex()
                        .gap(px(6.))
                        .items_center()
                        .child(
                            div()
                                .id("keymode-inline")
                                .px(px(10.))
                                .py(px(4.))
                                .rounded_full()
                                .text_size(px(11.5))
                                .when(!self.key_mode_env, |s| {
                                    s.bg(p.brand_soft)
                                        .text_color(p.brand_text)
                                        .font_weight(FontWeight::SEMIBOLD)
                                })
                                .when(self.key_mode_env, |s| {
                                    s.bg(p.surface)
                                        .border_1()
                                        .border_color(p.line)
                                        .text_color(p.ink_secondary)
                                })
                                .child(crate::i18n::tr(cx, "Simpan key"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.key_mode_env = false;
                                    this.test = None;
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .id("keymode-env")
                                .px(px(10.))
                                .py(px(4.))
                                .rounded_full()
                                .text_size(px(11.5))
                                .when(self.key_mode_env, |s| {
                                    s.bg(p.brand_soft)
                                        .text_color(p.brand_text)
                                        .font_weight(FontWeight::SEMIBOLD)
                                })
                                .when(!self.key_mode_env, |s| {
                                    s.bg(p.surface)
                                        .border_1()
                                        .border_color(p.line)
                                        .text_color(p.ink_secondary)
                                })
                                .child(crate::i18n::tr(cx, "Pakai environment"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.key_mode_env = true;
                                    this.test = None;
                                    cx.notify();
                                })),
                        )
                        .when(self.key_mode_env, |s| {
                            s.child(chip(p, env_name.clone(), p.neutral_bg, p.neutral_text))
                                .child(if env_present {
                                    chip(p, "terisi di env".to_string(), p.ok_bg, p.ok_text)
                                } else {
                                    chip(
                                        p,
                                        crate::i18n::tr(cx, "belum ada di env").to_string(),
                                        p.warn_bg,
                                        p.warn_text,
                                    )
                                })
                        }),
                ),
        );

        if self.key_mode_env {
            col = col.child(
                div()
                    .text_size(px(11.))
                    .text_color(p.ink_muted)
                    .child(format!(
                        "Key dibaca dari environment `{env_name}` saat tes koneksi; \
                         config hanya menyimpan nama variabel."
                    )),
            );
        } else {
            col = col.child(field(
                p,
                "API key",
                palette::text_input(p, &self.key_input, IconName::Asterisk),
            ));
            if !self.key_text.trim().is_empty() {
                col = col.child(
                    div()
                        .text_size(px(10.5))
                        .font_family(palette::MONO)
                        .text_color(p.ink_muted)
                        .child(format!(
                            "{} {}",
                            crate::i18n::tr(cx, "Tersimpan sebagai"),
                            mask_key(self.key_text.trim())
                        )),
                );
            }
        }

        col =
            col.child(
                h_flex()
                    .gap(px(8.))
                    .items_center()
                    .child(
                        crate::palette::brand_button(
                            p,
                            "test-conn",
                            if self.testing {
                                "Menguji…"
                            } else {
                                "Test & find models"
                            },
                        )
                        .when(self.testing, |s| s.opacity(0.5))
                        .on_click(cx.listener(|this, _, _, cx| {
                            if !this.testing {
                                this.run_test(cx);
                            }
                        })),
                    )
                    .child(div().text_size(px(10.5)).text_color(p.ink_muted).child(
                        crate::i18n::tr(cx, "Berjalan di background; tidak menyentuh file."),
                    )),
            );

        if let Some(res) = &self.test {
            col = col.child(self.test_panel(p, res, cx));
        }
        col
    }

    fn test_panel(
        &self,
        p: &Palette,
        res: &Result<TestResult, String>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (bg, fg, title) = match res {
            Ok(tr) if tr.ok => (
                p.ok_bg,
                p.ok_text,
                format!(
                    "✓ Terhubung{}",
                    match (tr.status, tr.latency_ms) {
                        (Some(st), Some(ms)) => format!(" · HTTP {st} · {ms} ms"),
                        (Some(st), None) => format!(" · HTTP {st}"),
                        (None, Some(ms)) => format!(" · {ms} ms"),
                        _ => String::new(),
                    }
                ),
            ),
            Ok(tr) => (
                p.warn_bg,
                p.warn_text,
                format!("✗ {} · {}", crate::i18n::tr(cx, "Gagal"), tr.message),
            ),
            Err(e) => (p.warn_bg, p.warn_text, format!("✗ Error · {e}")),
        };
        let mut panel = v_flex()
            .gap(px(6.))
            .w_full()
            .p(px(12.))
            .rounded(px(12.))
            .bg(bg)
            .child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child(title),
            );
        if let Ok(tr) = res {
            if !tr.message.is_empty() && tr.ok {
                panel = panel.child(
                    div()
                        .text_size(px(10.5))
                        .text_color(fg)
                        .child(tr.message.clone()),
                );
            }
            if !tr.models_sample.is_empty() {
                let sample: Vec<String> = tr.models_sample.iter().take(5).cloned().collect();
                panel = panel.child(
                    v_flex()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(10.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child(format!(
                                    "{} ({} / {})",
                                    crate::i18n::tr(cx, "CONTOH MODEL"),
                                    sample.len(),
                                    tr.models_sample.len()
                                )),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .font_family(palette::MONO)
                                .text_color(fg)
                                .child(sample.join("\n")),
                        ),
                );
            }
        }
        panel
    }

    fn step3(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.model_rows();
        let q = self.model_query.trim().to_lowercase();
        let visible: Vec<ModelDraft> = rows
            .iter()
            .filter(|m| {
                q.is_empty()
                    || m.id.to_lowercase().contains(&q)
                    || m.name.as_deref().unwrap_or("").to_lowercase().contains(&q)
            })
            .cloned()
            .collect();

        let mut col = v_flex().gap(px(12.));
        col = col.child(
            h_flex()
                .gap(px(9.))
                .items_center()
                .child(
                    crate::palette::soft_button(p, "sel-all", crate::i18n::tr(cx, "Pilih semua"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.selected_models =
                                this.model_rows().iter().map(|m| m.id.clone()).collect();
                            cx.notify();
                        })),
                )
                .child(
                    crate::palette::soft_button(p, "sel-none", crate::i18n::tr(cx, "Kosongkan"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.selected_models.clear();
                            cx.notify();
                        })),
                )
                .child(
                    crate::palette::soft_button(
                        p,
                        "sync-models",
                        if self.syncing {
                            crate::i18n::tr(cx, "Menyinkron…")
                        } else {
                            crate::i18n::tr(cx, "Sync model")
                        },
                    )
                    .when(self.syncing, |s| s.opacity(0.5))
                    .on_click(cx.listener(|this, _, _, cx| this.run_sync(cx))),
                )
                .child(chip(
                    p,
                    format!("{} / {} dipilih", self.selected_models.len(), rows.len()),
                    p.neutral_bg,
                    p.neutral_text,
                ))
                .child(div().flex_1())
                .child(div().w(px(260.)).child(palette::text_input(
                    p,
                    &self.model_query_input,
                    IconName::Search,
                ))),
        );

        if let Some(error) = &self.sync_error {
            col = col.child(
                div()
                    .text_size(px(10.5))
                    .text_color(p.warn_text)
                    .child(format!("{}: {error}", crate::i18n::tr(cx, "Sync gagal"))),
            );
        }

        if rows.is_empty() {
            col = col.child(
                v_flex()
                    .py(px(24.))
                    .gap(px(4.))
                    .items_center()
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .child(crate::i18n::tr(cx, "Belum ada daftar model.")),
                    )
                    .child(div().text_size(px(11.)).text_color(p.ink_muted).child(
                        "Tekan “Sync model” untuk mengambil daftar dari endpoint, \
                                 atau “Test & find models” di langkah 2.",
                    )),
            );
        } else if visible.is_empty() {
            col = col.child(
                div()
                    .py(px(18.))
                    .text_size(px(12.))
                    .text_color(p.ink_muted)
                    .child(crate::i18n::tr(
                        cx,
                        "Tidak ada model yang cocok dengan pencarian.",
                    )),
            );
        }
        for m in &visible {
            col = col.child(self.model_row(p, m, cx));
        }

        col = col
            .child(div().h(px(1.)).w_full().bg(p.line).my(px(4.)))
            .child(
                h_flex()
                    .gap(px(8.))
                    .items_center()
                    .child(
                        crate::palette::brand_button(
                            p,
                            "run-preview",
                            crate::i18n::tr(cx, "Pratinjau diff"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.run_preview(cx))),
                    )
                    .child(div().text_size(px(10.5)).text_color(p.ink_muted).child(
                        crate::i18n::tr(cx, "Pratinjau dulu; penulisan lewat tombol Terapkan."),
                    )),
            );
        col
    }

    fn model_row(&self, p: &Palette, m: &ModelDraft, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected_models.contains(&m.id);
        let mid = m.id.clone();
        h_flex()
            .id(format!("model-{}", m.id))
            .w_full()
            .gap(px(9.))
            .items_center()
            .px(px(11.))
            .py(px(8.))
            .rounded(px(10.))
            .bg(p.surface)
            .border_1()
            .border_color(if selected { p.brand } else { p.line })
            .hover(|s| s.border_color(p.line_strong))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(17.))
                    .flex_shrink_0()
                    .rounded(px(5.))
                    .text_size(px(10.5))
                    .when(selected, |s| {
                        s.bg(p.brand).text_color(p.on_brand).child("✓")
                    })
                    .when(!selected, |s| {
                        s.border_1()
                            .border_color(p.line_strong)
                            .text_color(p.ink_muted)
                    }),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(1.))
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.))
                            .font_family(palette::MONO)
                            .child(m.name.clone().unwrap_or_else(|| m.id.clone())),
                    )
                    .when(m.name.is_some(), |s| {
                        s.child(
                            div()
                                .truncate()
                                .text_size(px(10.))
                                .font_family(palette::MONO)
                                .text_color(p.ink_muted)
                                .child(m.id.clone()),
                        )
                    }),
            )
            .when_some(m.context_window, |s, n| {
                s.child(chip(p, fmt_window(n), p.neutral_bg, p.neutral_text))
            })
            .when(m.reasoning, |s| {
                s.child(chip(p, "reasoning".to_string(), p.warn_bg, p.warn_text))
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.selected_models.remove(&mid) {
                    this.selected_models.insert(mid.clone());
                }
                cx.notify();
            }))
    }

    fn preview_panel(
        &self,
        p: &Palette,
        res: &Result<(usize, usize, Vec<String>), String>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        match res {
            Ok((create, modify, warnings)) => v_flex()
                .gap(px(10.))
                .w_full()
                .p(px(16.))
                .rounded(px(14.))
                .bg(p.surface)
                .border_1()
                .border_color(p.line)
                .shadow_sm()
                .child(
                    h_flex()
                        .gap(px(8.))
                        .items_center()
                        .child(
                            div()
                                .text_size(px(palette::type_scale::BODY))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.ink)
                                .child(crate::i18n::tr(cx, "Pratinjau perubahan")),
                        )
                        .child(chip(p, format!("{create} file baru"), p.ok_bg, p.ok_text))
                        .child(chip(
                            p,
                            format!("{modify} file diubah"),
                            p.warn_bg,
                            p.warn_text,
                        ))
                        .child(div().flex_1())
                        .child(
                            palette::brand_button(
                                p,
                                "add-apply",
                                if self.applying {
                                    crate::i18n::tr(cx, "Menulis…")
                                } else {
                                    crate::i18n::tr(cx, "Terapkan")
                                },
                            )
                            .when(!self.applying, |s| {
                                s.on_click(cx.listener(|this, _, _, cx| this.confirm_apply(cx)))
                            }),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .line_height(relative(1.45))
                        .text_color(p.ink_muted)
                        .child(
                            "Pratinjau tidak menulis apa pun. Terapkan menulis config \
                             setelah dialog konfirmasi; backup dibuat otomatis.",
                        ),
                )
                .when(!warnings.is_empty(), |s| {
                    s.child(v_flex().gap(px(3.)).children(warnings.iter().map(|w| {
                        div()
                            .px(px(8.))
                            .py(px(4.))
                            .rounded(px(6.))
                            .bg(p.warn_bg)
                            .text_color(p.warn_text)
                            .text_size(px(10.5))
                            .child(w.clone())
                    })))
                }),
            Err(e) => div()
                .w_full()
                .p(px(12.))
                .rounded(px(12.))
                .bg(p.warn_bg)
                .text_color(p.warn_text)
                .text_size(px(11.5))
                .child(e.clone()),
        }
    }

    fn nav(&self, p: &Palette, meta_ok: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let step = self.step;
        h_flex()
            .flex_shrink_0()
            .gap(px(8.))
            .items_center()
            .when(step > 1 && self.editing.is_none(), |s| {
                s.child(
                    crate::palette::soft_button(p, "add-back", crate::i18n::tr(cx, "Kembali"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.step > 1 {
                                this.step -= 1;
                                this.custom_api_open = false;
                                this.preview = None;
                                cx.notify();
                            }
                        })),
                )
            })
            .child(div().flex_1())
            .when(step == 2, |s| {
                s.child(
                    crate::palette::brand_button(p, "add-next", "Lanjut")
                        .when(!meta_ok, |s| s.opacity(0.5))
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.provider_meta(cx).is_some() {
                                this.goto_step3(cx);
                                cx.notify();
                            }
                        })),
                )
            })
            .when(step == 3, |s| {
                s.child(
                    crate::palette::brand_button(
                        p,
                        "add-preview",
                        crate::i18n::tr(cx, "Pratinjau diff"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.run_preview(cx))),
                )
            })
    }
}

impl Render for AddView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = crate::palette::palette(cx);
        let meta = self.provider_meta(cx);

        let body = match self.step {
            1 => self.step1(&p, cx).into_any_element(),
            2 => self.step2(&p, meta.as_ref(), cx).into_any_element(),
            _ => self.step3(&p, cx).into_any_element(),
        };
        let editing = self.editing.is_some();

        let content = v_flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .px(px(24.))
            .py(px(20.))
            .gap(px(14.))
            .child(
                h_flex()
                    .gap(px(12.))
                    .items_center()
                    .child(palette::screen_head(
                        crate::i18n::tr(
                            cx,
                            if editing {
                                "Edit provider"
                            } else {
                                "Tambah provider"
                            },
                        ),
                        crate::i18n::tr(
                            cx,
                            if editing {
                                "Ubah key, endpoint, dan model provider yang sudah ada."
                            } else {
                                "Pilih preset, isi key, lalu tentukan model yang dipakai."
                            },
                        ),
                        &p,
                    ))
                    .child(div().flex_1()),
            )
            .child(self.stepper(&p, cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .child(
                        v_flex()
                            .id("add-scroll")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(body),
                    )
                    // Hasil pratinjau dipin di bawah: sebelumnya ia ikut
                    // ter-scroll sehingga tombol crate::i18n::tr(cx, "Pratinjau diff") terasa
                    // tidak melakukan apa pun.
                    .when_some(
                        self.preview.as_ref().filter(|_| self.step == 3),
                        |s, res| {
                            s.child(
                                div()
                                    .flex_shrink_0()
                                    .pt(px(6.))
                                    .child(self.preview_panel(&p, res, cx)),
                            )
                        },
                    ),
            )
            .child(self.nav(&p, meta.is_some(), cx));

        let mut root = v_flex()
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(content);
        if self.confirming {
            root = root.child(self.confirm_overlay(&p, cx));
        }
        root
    }
}

/// Auto-sync hanya berguna kalau endpoint bisa diautentikasi (atau memang
/// keyless). Tanpa key, daftar preset tetap dipakai sebagai fallback.
fn auto_sync_key_ready(
    typed_key: &str,
    env_key: Option<&str>,
    editing_stored: bool,
    keyless: bool,
) -> bool {
    !typed_key.trim().is_empty()
        || env_key.is_some_and(|value| !value.trim().is_empty())
        || editing_stored
        || keyless
}

#[cfg(test)]
mod tests {
    use super::{auto_sync_key_ready, custom_api_options, key_placeholder};

    #[test]
    fn auto_sync_needs_a_usable_credential_or_keyless_preset() {
        assert!(auto_sync_key_ready("sk-abc", None, false, false));
        assert!(auto_sync_key_ready("", Some("sk-env"), false, false));
        assert!(auto_sync_key_ready("", None, true, false));
        assert!(auto_sync_key_ready("", None, false, true));
        assert!(!auto_sync_key_ready("", None, false, false));
        assert!(!auto_sync_key_ready("   ", Some("  "), false, false));
    }

    #[test]
    fn custom_api_options_defaults_to_openai_completions_and_keeps_existing() {
        assert_eq!(custom_api_options(""), vec!["openai-completions"]);
        assert_eq!(
            custom_api_options("openai-completions"),
            vec!["openai-completions"]
        );
        assert_eq!(
            custom_api_options("anthropic-messages"),
            vec!["openai-completions", "anthropic-messages"]
        );
    }

    #[test]
    fn key_placeholder_follows_provider_shape() {
        assert_eq!(key_placeholder("groq"), "gsk_...");
        assert_eq!(key_placeholder("Anthropic"), "sk-ant-...");
        assert_eq!(key_placeholder("gemini"), "AIza...");
        assert_eq!(key_placeholder("openrouter"), "sk-or-v1-...");
        assert_eq!(key_placeholder("my-gateway"), "sk-...");
    }
}
