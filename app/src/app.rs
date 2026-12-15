//! State aplikasi: daftar harness, harness terpilih, navigasi, dan shell UI
//! (top bar + sidebar). Isi tiap layar ada di `views/`.

use std::sync::OnceLock;
use std::time::Instant;

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    WindowExt as _, h_flex,
    input::{InputEvent, InputState},
    notification::Notification,
    v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::*;
use hakonfig_core::api;
use hakonfig_core::engine::model::{EditOp, Notice, ProviderSummary};

use crate::data::{HarnessEntry, catalog, load_all, load_notices, planned_catalog, probe_versions};
use crate::logos;
use crate::package;
use crate::palette::px;
use crate::palette::{self, Palette};
use crate::prefs;
use crate::views::{
    add::{AddEvent, AddView},
    history::{HistoryEvent, HistoryView},
    providers::{self, Filter},
    settings::SettingsView,
};

/// Diisi `main()`, dibaca render pertama: angka "sampai frame pertama terlihat".
pub static PROCESS_START: OnceLock<Instant> = OnceLock::new();

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Providers,
    Add,
    History,
    Settings,
}

impl Nav {
    /// Label tab. Layar dan harness sengaja dipisah: tab di atas, harness di
    /// sidebar kiri — dua daftar di kolom yang sama bikin bingung.
    pub fn label(self) -> &'static str {
        match self {
            Nav::Providers => "Providers",
            Nav::Add => "Tambah provider",
            Nav::History => "Riwayat",
            Nav::Settings => "Pengaturan",
        }
    }

    /// Label untuk tampilan (mengikuti bahasa aktif).
    pub fn label_in(self, cx: &impl AppContext) -> &'static str {
        crate::i18n::tr(cx, self.label())
    }

    #[allow(dead_code)] // dipakai view lain untuk id elemen
    pub fn slug(self) -> &'static str {
        match self {
            Nav::Providers => "providers",
            Nav::Add => "add",
            Nav::History => "history",
            Nav::Settings => "settings",
        }
    }
}

/// Dialog konfirmasi berbasis overlay milik `App`. Dialog bawaan gpui-kit
/// butuh root `Root`, sementara aplikasi membuka `App` langsung sebagai root.
pub struct ConfirmState {
    pub title: String,
    pub body: String,
    pub ok_text: &'static str,
    pub success: &'static str,
    pub action: ConfirmAction,
}

/// Apa yang dijalankan setelah tombol konfirmasi ditekan.
#[derive(Clone)]
pub enum ConfirmAction {
    Edit(EditOp),
    Restore {
        backup_id: String,
    },
    FixNotice {
        code: String,
        provider: String,
    },
    Uninstall {
        harness_id: String,
        name: String,
        command: String,
    },
}

/// Apa yang sedang dijalankan package manager.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InstallKind {
    Install,
    Uninstall,
}

/// Modal log untuk install/uninstall harness.
pub struct InstallState {
    pub name: String,
    pub command: String,
    pub kind: InstallKind,
    pub lines: Vec<String>,
    pub running: bool,
    pub result: Option<package::InstallResult>,
}

/// Pesan dari thread package manager ke UI.
enum PackageMsg {
    Line(String),
    Done(package::InstallResult),
}

pub struct App {
    pub entries: Vec<HarnessEntry>,
    pub selected: usize,
    pub nav: Nav,
    /// Harness yang dipilih lewat picker meski belum punya config; dipersist
    /// oleh `state` supaya daftar kiri tidak kosong lagi setelah restart.
    pub added: Vec<String>,
    /// Picker "Tambah harness baru" sedang terbuka.
    pub picker: bool,
    /// Menu aksi provider: (id, nama).
    pub actions: Option<(String, String)>,
    pub confirm: Option<ConfirmState>,
    pub install: Option<InstallState>,
    pub query: Entity<InputState>,
    pub query_text: String,
    pub filter: Filter,
    /// Notice milik harness aktif saja (dibaca di background).
    pub notices: Vec<Notice>,
    pub load_ms: u128,
    pub data_ready_ms: Option<u128>,
    /// Versi tool katalog `planned` (mis. claude-code), diisi di background
    /// oleh probe yang sama dengan adapter: (id, versi). `None` = belum terpasang.
    pub planned_versions: Vec<(String, Option<String>)>,
    /// Picker model default sedang terbuka; `model_provider` membatasi ke satu
    /// provider (dipakai dari menu kartu provider).
    pub model_picker: bool,
    pub model_provider: Option<String>,
    pub model_query: Entity<InputState>,
    pub model_query_text: String,
    /// Pesan yang menunggu ditampilkan sebagai toast di render berikutnya.
    toast: Option<String>,
    /// Toast ini peringatan (kuning), bukan sukses.
    toast_warn: bool,
    first_frame: bool,
    pub add: Entity<AddView>,
    pub history: Entity<HistoryView>,
    pub settings: Entity<SettingsView>,
    _subs: Vec<Subscription>,
    _load: Option<Task<()>>,
    _load_notices: Option<Task<()>>,
    _apply: Option<Task<()>>,
    _install_task: Option<Task<()>>,
}

impl App {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Dua tahap, dan pembagiannya disengaja:
        //
        // 1. Baca config (diukur 34 ms untuk 4 harness) DIBLOKIR di sini, supaya
        //    frame pertama sudah berisi data, bukan layar "Memuat…".
        // 2. Probe versi tool (`<bin> --version`, ±1.000 ms) jalan di background.
        //
        // Sebelumnya semuanya di background: data baru muncul di 884 ms, jadi
        // pengguna melihat layar kosong lebih lama daripada menunggu 34 ms.
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Cari provider…"));
        let model_query = cx.new(|cx| InputState::new(window, cx).placeholder("Cari model…"));
        let mut _subs = vec![
            cx.subscribe_in(&query, window, {
                let query = query.clone();
                move |this, _, ev: &InputEvent, _, cx| {
                    if matches!(ev, InputEvent::Change) {
                        this.query_text = query.read(cx).value().to_string();
                        cx.notify();
                    }
                }
            }),
            cx.subscribe_in(&model_query, window, {
                let model_query = model_query.clone();
                move |this, _, ev: &InputEvent, _, cx| {
                    if matches!(ev, InputEvent::Change) {
                        this.model_query_text = model_query.read(cx).value().to_string();
                        cx.notify();
                    }
                }
            }),
        ];

        let added = prefs::added();
        let (entries, load_ms) = load_all(&added);
        let data_ready_ms = PROCESS_START.get().map(|s| s.elapsed().as_millis());
        eprintln!(
            "[hakonfig] config siap setelah {:?} ms (baca {} ms, {} harness, {} model)",
            data_ready_ms.unwrap_or_default(),
            load_ms,
            entries.len(),
            entries.iter().map(HarnessEntry::model_count).sum::<usize>()
        );

        // Ketiga view menerima `&mut Window` seperti `App::new`: tanpa itu view
        // tidak bisa membuat `InputState` (kotak teks) karena konstruktornya
        // butuh window. Kontrak: `XView::new(window, cx)`.
        let add = cx.new(|cx| AddView::new(window, cx));
        let history = cx.new(|cx| HistoryView::new(window, cx));
        let settings = cx.new(|cx| SettingsView::new(window, cx));
        _subs.push(cx.subscribe(&add, |this, _, event: &AddEvent, cx| {
            let AddEvent::Applied { message } = event;
            this.toast = Some(message.clone());
            this.nav = Nav::Providers;
            this.reload(cx);
            cx.notify();
        }));
        _subs.push(cx.subscribe(&history, |this, _, event: &HistoryEvent, cx| {
            let HistoryEvent::RestoreRequested { backup_id } = event;
            this.request_restore(backup_id.clone(), cx);
        }));

        let planned_versions: Vec<(String, Option<String>)> = planned_catalog()
            .into_iter()
            .map(|entry| (entry.id, None))
            .collect();
        let mut ids: Vec<String> = entries.iter().map(|e| e.id.clone()).collect();
        ids.extend(planned_versions.iter().map(|(id, _)| id.clone()));
        let _load = Some(cx.spawn(async move |this, cx| {
            // Tahap 2: probe versi tool, tanpa menahan UI.
            let versions = cx
                .background_spawn(async move { probe_versions(ids) })
                .await;
            this.update(cx, |this, cx| {
                for (id, version, ms) in versions {
                    if let Some(entry) = this.entries.iter_mut().find(|e| e.id == id) {
                        entry.version = version.clone();
                        entry.timings.1 = ms;
                    }
                    if let Some((_, planned_version)) = this
                        .planned_versions
                        .iter_mut()
                        .find(|(planned, _)| planned == &id)
                    {
                        *planned_version = version;
                    }
                }
                if let Some(start) = PROCESS_START.get() {
                    eprintln!(
                        "[hakonfig] versi tool siap setelah {} ms",
                        start.elapsed().as_millis()
                    );
                }
                this.sync_views(cx);
                cx.notify();
            })
            .ok();
        }));

        Self {
            entries,
            selected: 0,
            nav: Nav::Providers,
            added,
            picker: false,
            actions: None,
            confirm: None,
            install: None,
            query,
            query_text: String::new(),
            filter: Filter::All,
            notices: Vec::new(),
            load_ms,
            data_ready_ms,
            planned_versions,
            model_picker: false,
            model_provider: None,
            model_query,
            model_query_text: String::new(),
            toast: None,
            toast_warn: false,
            first_frame: false,
            add,
            history,
            settings,
            _subs,
            _load,
            _load_notices: None,
            _apply: None,
            _install_task: None,
        }
    }

    pub fn active(&self) -> Option<&HarnessEntry> {
        self.entries.get(self.selected)
    }

    pub fn active_id(&self) -> String {
        self.active().map(|e| e.id.clone()).unwrap_or_default()
    }

    /// (indeks asli, provider) — indeks asli dipakai untuk mengubah state lokal.
    pub fn visible_providers(&self) -> Vec<(usize, ProviderSummary)> {
        let Some(snap) = self.active().and_then(|e| e.snapshot.as_ref()) else {
            return Vec::new();
        };
        let needle = self.query_text.trim().to_lowercase();
        let mut list: Vec<(usize, ProviderSummary)> = snap
            .providers
            .iter()
            .enumerate()
            .filter(|(_, p)| self.filter.matches(p))
            .filter(|(_, p)| {
                needle.is_empty()
                    || p.id.to_lowercase().contains(&needle)
                    || p.name.to_lowercase().contains(&needle)
            })
            .map(|(ix, p)| (ix, p.clone()))
            .collect();
        list.sort_by(|a, b| {
            b.1.models
                .len()
                .cmp(&a.1.models.len())
                .then(a.1.id.cmp(&b.1.id))
        });
        list
    }

    fn sync_views(&mut self, cx: &mut Context<Self>) {
        let harness = self.active_id();
        if !harness.is_empty() {
            let task = cx.spawn(async move |this, cx| {
                let notices = cx
                    .background_spawn(async move { load_notices(harness) })
                    .await;
                this.update(cx, |this, cx| {
                    this.notices = notices;
                    cx.notify();
                })
                .ok();
            });
            self._load_notices = Some(task);
        }
        let id = self.active_id();
        self.add.update(cx, |v, cx| v.set_harness(id.clone(), cx));
        self.history.update(cx, |v, cx| v.set_harness(id, cx));
    }

    pub fn select(&mut self, ix: usize, cx: &mut Context<Self>) {
        if ix == self.selected {
            return;
        }
        // Selama form Tambah/Edit terbuka, harness dikunci: mengganti harness
        // akan mereset form dan melempar pengguna ke langkah 1.
        if self.nav == Nav::Add {
            self.toast = Some(
                "Form provider sedang terbuka — klik Providers untuk membatalkannya \
                 sebelum pindah harness."
                    .to_string(),
            );
            self.toast_warn = true;
            cx.notify();
            return;
        }
        self.selected = ix;
        self.query_text.clear();
        self.sync_views(cx);
        cx.notify();
    }

    pub fn open_picker(&mut self, cx: &mut Context<Self>) {
        self.picker = true;
        self.model_picker = false;
        cx.notify();
    }

    pub fn close_picker(&mut self, cx: &mut Context<Self>) {
        self.picker = false;
        cx.notify();
    }

    /// Pilih satu harness dari picker. Harness yang sudah punya config hanya
    /// dipilih; yang belum ada ditambahkan ke daftar dan ke state.
    pub fn add_harness(&mut self, id: String, cx: &mut Context<Self>) {
        self.picker = false;
        if self.nav == Nav::Add {
            self.toast = Some(
                "Form provider sedang terbuka — klik Providers untuk membatalkannya \
                 sebelum pindah harness."
                    .to_string(),
            );
            self.toast_warn = true;
            cx.notify();
            return;
        }
        let known = self.entries.iter().any(|e| e.id == id);
        let name = catalog()
            .into_iter()
            .find(|h| h.id == id)
            .map(|h| h.name)
            .unwrap_or_else(|| id.clone());

        if !known {
            prefs::add_harness(&id);
            if !self.added.iter().any(|added| added == &id) {
                self.added.push(id.clone());
            }
            let added = self.added.clone();
            let (entries, ms) = load_all(&added);
            self.entries = entries;
            self.load_ms = ms;
        }

        if let Some(ix) = self.entries.iter().position(|e| e.id == id) {
            self.selected = ix;
        }
        self.nav = Nav::Providers;
        self.sync_views(cx);
        if !known {
            self.toast = Some(format!("{name} ditambahkan"));
        }
        cx.notify();
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.data_ready_ms = None;
        let added = self.added.clone();
        let task = cx.spawn(async move |this, cx| {
            let (entries, ms) = cx.background_spawn(async move { load_all(&added) }).await;
            this.update(cx, |this, cx| {
                this.entries = entries;
                this.load_ms = ms;
                this.data_ready_ms = PROCESS_START.get().map(|s| s.elapsed().as_millis());
                this.selected = this.selected.min(this.entries.len().saturating_sub(1));
                this.toast = Some(format!(
                    "{} · {} ms",
                    crate::i18n::tr(cx, "Config dibaca ulang"),
                    this.load_ms
                ));
                this.sync_views(cx);
                cx.notify();
            })
            .ok();
        });
        self._load = Some(task);
        cx.notify();
    }

    pub fn set_nav(&mut self, nav: Nav, window: &mut Window, cx: &mut Context<Self>) {
        // Meninggalkan form Tambah lewat tombol Providers = membatalkan form,
        // supaya tidak ada key/model setengah jadi yang tertinggal.
        if nav == Nav::Providers && self.nav == Nav::Add {
            self.add.update(cx, |view, cx| view.abandon(window, cx));
        }
        self.nav = nav;
        cx.notify();
    }

    /// Baca ulang config setelah menulis, tanpa kehilangan harness terpilih.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        let keep = self.active_id();
        let added = self.added.clone();
        let versions: Vec<(String, Option<String>, u128)> = self
            .entries
            .iter()
            .map(|entry| (entry.id.clone(), entry.version.clone(), entry.timings.1))
            .collect();
        let (mut entries, ms) = load_all(&added);
        for entry in &mut entries {
            if let Some((_, version, probe_ms)) = versions.iter().find(|(id, _, _)| id == &entry.id)
            {
                entry.version = version.clone();
                entry.timings.1 = *probe_ms;
            }
        }
        self.entries = entries;
        self.load_ms = ms;
        self.data_ready_ms = PROCESS_START.get().map(|s| s.elapsed().as_millis());
        self.selected = self
            .entries
            .iter()
            .position(|entry| entry.id == keep)
            .unwrap_or(0);
        self.sync_views(cx);
        // `set_harness` tidak memuat ulang bila harness sama, padahal setelah
        // menulis/restore justru ada backup baru yang harus tampil.
        self.history.update(cx, |view, cx| view.refetch(cx));
        cx.notify();
    }

    /// Tulis satu `EditOp` di background. Core membuat backup sebelum menulis,
    /// jadi setiap aksi di sini tetap bisa di-restore lewat layar Riwayat.
    pub fn apply_op(&mut self, op: EditOp, success: &'static str, cx: &mut Context<Self>) {
        let harness = self.active_id();
        if harness.is_empty() {
            return;
        }
        self._apply = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { api::apply_edit(harness, op) })
                .await;
            this.update(cx, |this, cx| match result {
                Ok(applied) => {
                    let mut message = format!(
                        "{success} · {} {}",
                        applied.files_written.len(),
                        crate::i18n::tr(cx, "file ditulis")
                    );
                    if !applied.warnings.is_empty() {
                        message.push_str(&format!(
                            " · {} {}",
                            applied.warnings.len(),
                            crate::i18n::tr(cx, "peringatan")
                        ));
                    }
                    this.toast = Some(message);
                    this.reload(cx);
                }
                Err(error) => {
                    this.toast = Some(format!("{}: {error}", crate::i18n::tr(cx, "Gagal")));
                    cx.notify();
                }
            })
            .ok();
        }));
        cx.notify();
    }

    /// Tampilkan konfirmasi overlay untuk aksi yang menghapus data.
    pub fn confirm_op(
        &mut self,
        title: String,
        body: String,
        ok_text: &'static str,
        op: EditOp,
        success: &'static str,
        cx: &mut Context<Self>,
    ) {
        self.actions = None;
        self.confirm = Some(ConfirmState {
            title,
            body,
            ok_text,
            success,
            action: ConfirmAction::Edit(op),
        });
        cx.notify();
    }

    /// Minta konfirmasi sebelum menyalin ulang backup ke config.
    pub fn request_restore(&mut self, backup_id: String, cx: &mut Context<Self>) {
        let harness = self
            .active()
            .map(|entry| entry.name.clone())
            .unwrap_or_default();
        let title = format!("{} {}", crate::i18n::tr(cx, "Restore backup"), backup_id);
        let body = format!(
            "Backup {} akan menyalin ulang isi config {} ke kondisi saat backup dibuat. File yang sekarang di-backup lebih dulu.",
            backup_id, harness
        );
        self.actions = None;
        self.confirm = Some(ConfirmState {
            title,
            body,
            ok_text: "Restore",
            success: "Backup dipulihkan",
            action: ConfirmAction::Restore { backup_id },
        });
        cx.notify();
    }

    /// Terapkan perbaikan otomatis untuk satu notice. Tindakan destruktif
    /// (menghapus kredensial) selalu lewat konfirmasi lebih dulu.
    pub fn fix_notice(
        &mut self,
        code: String,
        provider: String,
        fix_label: String,
        destructive: bool,
        cx: &mut Context<Self>,
    ) {
        if destructive {
            let title = format!("{} {}", crate::i18n::tr(cx, "Perbaiki temuan"), provider);
            let body = format!(
                "Tindakan '{}' akan menghapus kredensial tersimpan milik {}. Kredensial tidak bisa dibuat ulang otomatis; config di-backup lebih dulu.",
                fix_label, provider
            );
            self.confirm = Some(ConfirmState {
                title,
                body,
                ok_text: "Perbaiki",
                success: "Temuan diperbaiki",
                action: ConfirmAction::FixNotice { code, provider },
            });
            cx.notify();
            return;
        }
        self.run_fix_notice(code, provider, cx);
    }

    fn run_fix_notice(&mut self, code: String, provider: String, cx: &mut Context<Self>) {
        let harness = self.active_id();
        if harness.is_empty() {
            return;
        }
        self._apply = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { api::fix_notice(harness, code, provider) })
                .await;
            this.update(cx, |this, cx| match result {
                Ok(applied) => {
                    this.toast = Some(format!(
                        "{} · {} {}",
                        crate::i18n::tr(cx, "Temuan diperbaiki"),
                        applied.files_written.len(),
                        crate::i18n::tr(cx, "file ditulis")
                    ));
                    this.reload(cx);
                }
                Err(error) => {
                    this.toast = Some(format!("{}: {error}", crate::i18n::tr(cx, "Gagal")));
                    this.toast_warn = true;
                    cx.notify();
                }
            })
            .ok();
        }));
        cx.notify();
    }

    fn run_restore(&mut self, backup_id: String, cx: &mut Context<Self>) {
        let harness = self.active_id();
        if harness.is_empty() {
            return;
        }
        self._apply = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { api::restore_backup(harness, backup_id) })
                .await;
            this.update(cx, |this, cx| match result {
                Ok(applied) => {
                    this.toast = Some(format!(
                        "{} · {} {}",
                        crate::i18n::tr(cx, "Backup dipulihkan"),
                        applied.files_written.len(),
                        crate::i18n::tr(cx, "file ditulis")
                    ));
                    this.reload(cx);
                }
                Err(error) => {
                    this.toast = Some(format!("{}: {error}", crate::i18n::tr(cx, "Gagal")));
                    this.toast_warn = true;
                    cx.notify();
                }
            })
            .ok();
        }));
        cx.notify();
    }

    /// Mulai install harness di background, dengan log streaming.
    pub fn start_install(&mut self, harness_id: String, name: String, cx: &mut Context<Self>) {
        let Some(command) = package::install_command(&harness_id) else {
            self.toast = Some(format!(
                "{}: {name}",
                crate::i18n::tr(cx, "tidak ada perintah install otomatis")
            ));
            self.toast_warn = true;
            cx.notify();
            return;
        };
        self.start_install_command(harness_id, name, command, true, cx);
    }

    /// Minta konfirmasi sebelum uninstall harness yang sedang dibuka.
    pub fn request_uninstall(&mut self, cx: &mut Context<Self>) {
        let Some(entry) = self.active() else {
            return;
        };
        let harness_id = entry.id.clone();
        let name = entry.name.clone();
        let Some(command) = package::uninstall_command(&harness_id) else {
            self.toast = Some(format!(
                "{}: {name}",
                crate::i18n::tr(cx, "tidak ada perintah uninstall otomatis")
            ));
            self.toast_warn = true;
            cx.notify();
            return;
        };
        self.actions = None;
        self.confirm = Some(ConfirmState {
            title: format!("{} {name}", crate::i18n::tr(cx, "Uninstall")),
            body: format!(
                "Perintah uninstall untuk {name} akan dijalankan: {command}. Config harness tetap disimpan dan bisa dipakai lagi setelah dipasang ulang."
            ),
            ok_text: "Uninstall",
            success: "Harness di-uninstall",
            action: ConfirmAction::Uninstall {
                harness_id,
                name,
                command,
            },
        });
        cx.notify();
    }

    fn start_install_command(
        &mut self,
        harness_id: String,
        name: String,
        command: String,
        is_install: bool,
        cx: &mut Context<Self>,
    ) {
        self.picker = false;
        self.actions = None;
        self.install = Some(InstallState {
            name: name.clone(),
            command: command.clone(),
            kind: if is_install {
                InstallKind::Install
            } else {
                InstallKind::Uninstall
            },
            lines: Vec::new(),
            running: true,
            result: None,
        });

        let (tx, rx) = std::sync::mpsc::channel::<PackageMsg>();
        let worker_id = harness_id.clone();
        let worker_command = command.clone();
        std::thread::spawn(move || {
            let line_tx = tx.clone();
            let result = package::execute(&worker_id, &worker_command, move |line| {
                let _ = line_tx.send(PackageMsg::Line(line.to_string()));
            });
            let _ = tx.send(PackageMsg::Done(result));
        });

        let task = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(120))
                    .await;
                let mut finished = false;
                let mut batch: Vec<String> = Vec::new();
                let mut done: Option<package::InstallResult> = None;
                while let Ok(msg) = rx.try_recv() {
                    match msg {
                        PackageMsg::Line(line) => batch.push(line),
                        PackageMsg::Done(result) => {
                            finished = true;
                            done = Some(result);
                        }
                    }
                }
                let done_ok = done.as_ref().map(|result| result.ok);
                this.update(cx, |this, cx| {
                    if let Some(state) = &mut this.install {
                        state.lines.extend(batch);
                        if state.lines.len() > 400 {
                            let overflow = state.lines.len() - 400;
                            state.lines.drain(..overflow);
                        }
                        if let Some(result) = done {
                            state.running = false;
                            state.result = Some(result);
                        }
                        cx.notify();
                    }
                    if let Some(ok) = done_ok {
                        if ok {
                            this.toast = Some(if is_install {
                                format!("{name} {}", crate::i18n::tr(cx, "terpasang"))
                            } else {
                                format!("{name} {}", crate::i18n::tr(cx, "dihapus"))
                            });
                        } else {
                            this.toast = Some(if is_install {
                                format!("{}: {name}", crate::i18n::tr(cx, "Install gagal"))
                            } else {
                                format!("{}: {name}", crate::i18n::tr(cx, "Uninstall gagal"))
                            });
                            this.toast_warn = true;
                        }
                        this.reload(cx);
                    }
                })
                .ok();
                if finished {
                    break;
                }
            }
        });
        self._install_task = Some(task);
        cx.notify();
    }

    /// Buka picker model default; `provider` membatasi daftar ke satu provider.
    pub fn open_model_picker(
        &mut self,
        provider: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.picker = false;
        self.model_picker = true;
        self.model_provider = provider;
        self.model_query_text.clear();
        self.model_query
            .update(cx, |state, cx| state.set_value("", window, cx));
        cx.notify();
    }

    pub fn close_model_picker(&mut self, cx: &mut Context<Self>) {
        self.model_picker = false;
        cx.notify();
    }

    pub fn choose_default_model(
        &mut self,
        provider_id: String,
        model_id: String,
        cx: &mut Context<Self>,
    ) {
        self.model_picker = false;
        self.apply_op(
            EditOp::SetDefault {
                provider_id,
                model_id,
            },
            "Model default diperbarui",
            cx,
        );
    }

    /// Masuk ke form Tambah provider dengan data provider yang sudah ada.
    pub fn edit_provider(
        &mut self,
        provider: &ProviderSummary,
        step: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.add
            .update(cx, |view, cx| view.begin_edit(provider, step, window, cx));
        self.nav = Nav::Add;
        cx.notify();
    }

    /// Buka menu aksi untuk satu provider (overlay shell, bukan dialog gpui).
    pub fn open_provider_actions(&mut self, provider: &ProviderSummary, cx: &mut Context<Self>) {
        self.actions = Some((provider.id.clone(), provider.name.clone()));
        cx.notify();
    }

    /// Dispatcher untuk baris menu kartu provider di layar Providers.
    pub fn provider_action(
        &mut self,
        provider_id: String,
        code: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(provider) = self
            .active()
            .and_then(|entry| entry.snapshot.as_ref())
            .and_then(|snapshot| {
                snapshot
                    .providers
                    .iter()
                    .find(|provider| provider.id == provider_id)
            })
            .cloned()
        else {
            return;
        };
        self.actions = None;
        match code {
            0 => self.edit_provider(&provider, 2, window, cx),
            1 => self.edit_provider(&provider, 3, window, cx),
            2 => self.open_model_picker(Some(provider.id.clone()), window, cx),
            3 if provider.can_toggle => {
                let success = if provider.enabled {
                    "Provider dinonaktifkan"
                } else {
                    "Provider diaktifkan"
                };
                self.apply_op(
                    EditOp::SetEnabled {
                        provider_id: provider.id.clone(),
                        enabled: !provider.enabled,
                    },
                    success,
                    cx,
                );
            }
            4 => {
                let title = format!(
                    "{} {}",
                    crate::i18n::tr(cx, "Lupakan kredensial"),
                    provider.name
                );
                let body = format!(
                    "Kredensial tersimpan untuk `{}` akan dihapus. Harness berhenti \
                     menawarkan provider ini bila tidak ada sumber key lain. File \
                     config tetap di-backup.",
                    provider.id
                );
                self.confirm_op(
                    title,
                    body,
                    "Lupakan",
                    EditOp::ForgetKey {
                        provider_id: provider.id.clone(),
                    },
                    crate::i18n::tr(cx, "Kredensial dilupakan"),
                    cx,
                );
            }
            5 => {
                let title = format!("{} {}", crate::i18n::tr(cx, "Hapus"), provider.name);
                let body = format!(
                    "Entry provider `{}` beserta modelnya akan dihapus dari config. \
                     Backup dibuat sebelum penulisan.",
                    provider.id
                );
                self.confirm_op(
                    title,
                    body,
                    "Hapus",
                    EditOp::Remove {
                        provider_id: provider.id.clone(),
                    },
                    crate::i18n::tr(cx, "Provider dihapus"),
                    cx,
                );
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------- shell

impl Render for App {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.first_frame {
            self.first_frame = true;
            if let Some(start) = PROCESS_START.get() {
                eprintln!(
                    "[hakonfig] frame pertama setelah {} ms",
                    start.elapsed().as_millis()
                );
            }
        }
        // Toast diantre dari event handler (yang tidak punya &mut App), lalu
        // dipush di sini karena `push_notification` butuh window + App.
        if let Some(msg) = self.toast.take() {
            let note = if self.toast_warn {
                self.toast_warn = false;
                Notification::warning(msg)
            } else {
                Notification::success(msg)
            };
            window.push_notification(note, cx);
        }
        let p = palette::palette(cx);
        let body = match self.nav {
            Nav::Providers => providers::render(self, &p, cx).into_any_element(),
            Nav::Add => self.add.clone().into_any_element(),
            Nav::History => self.history.clone().into_any_element(),
            Nav::Settings => self.settings.clone().into_any_element(),
        };

        let mut root = v_flex()
            .relative()
            .size_full()
            .bg(p.canvas)
            .text_color(p.ink)
            .child(self.topbar(&p, cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(self.sidebar(&p, cx))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .when(self.nav != Nav::Providers, |s| {
                                s.child(self.back_bar(&p, cx))
                            })
                            .child(body),
                    ),
            );
        if self.picker {
            root = root.child(self.picker_overlay(&p, cx));
        }
        if self.model_picker {
            root = root.child(self.model_picker_overlay(&p, cx));
        }
        if let Some((provider_id, provider_name)) = self.actions.clone() {
            root = root.child(self.actions_overlay(provider_id, provider_name, &p, cx));
        }
        if self.confirm.is_some() {
            root = root.child(self.confirm_overlay(&p, cx));
        }
        if self.install.is_some() {
            root = root.child(self.install_overlay(&p, cx));
        }
        root
    }
}

impl App {
    /// Layar selain Providers dibuka dari kotak aksi di layar Providers atau
    /// dari ikon cog (Pengaturan), jadi jalan pulangnya harus selalu ada.
    fn back_bar(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .flex_shrink_0()
            .px(px(24.))
            .pt(px(16.))
            .pb(px(2.))
            .gap(px(10.))
            .items_center()
            .child(
                h_flex()
                    .id("back-providers")
                    .gap(px(7.))
                    .px(px(11.))
                    .h(px(32.))
                    .flex()
                    .items_center()
                    .rounded(px(9.))
                    .cursor_pointer()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.ink_secondary)
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .hover(|s| s.bg(p.surface_muted).text_color(p.ink))
                    .child(IconName::ArrowLeft)
                    .child("Providers")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.set_nav(Nav::Providers, window, cx)),
                    ),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.ink)
                    .child(self.nav.label_in(cx)),
            )
            .child(div().flex_1())
    }

    fn topbar(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .flex_shrink_0()
            .px(px(20.))
            .h(px(56.))
            .gap(px(11.))
            .items_center()
            .bg(p.surface)
            .border_b_1()
            .border_color(p.line)
            // Tile netral + mark asli (bukan huruf H): aturan brand tidak
            // membolehkan mark diwarnai ulang, jadi tile-nya yang jadi kanvas.
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(32.))
                    .flex_shrink_0()
                    .rounded(px(9.))
                    .bg(p.surface_muted)
                    .border_1()
                    .border_color(p.line)
                    .child(logos::mark(cx, palette::dark(cx), 22.)),
            )
            .child(
                h_flex().gap(px(9.)).items_baseline().child(
                    div()
                        .text_size(px(16.))
                        .font_weight(FontWeight::BOLD)
                        .child("Hakonfig"),
                ),
            )
            .child(div().flex_1())
            .child(
                div()
                    .id("open-settings")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(34.))
                    .rounded(px(9.))
                    .cursor_pointer()
                    .text_size(px(17.))
                    .text_color(if self.nav == Nav::Settings {
                        p.brand_text
                    } else {
                        p.ink_secondary
                    })
                    .when(self.nav == Nav::Settings, |s| s.bg(p.brand_soft))
                    .when(self.nav != Nav::Settings, |s| s.hover(|s| s.bg(p.canvas)))
                    .child(IconName::Settings)
                    .on_click(
                        cx.listener(|this, _, window, cx| this.set_nav(Nav::Settings, window, cx)),
                    ),
            )
    }

    fn sidebar(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = palette::dark(cx);
        let mut items = v_flex().gap(px(3.)).px(px(10.));
        for (ix, entry) in self.entries.iter().enumerate() {
            let selected = ix == self.selected;
            items = items.child(
                h_flex()
                    .id(("harness", ix))
                    .px(px(10.))
                    .h(px(44.))
                    .gap(px(10.))
                    .items_center()
                    .rounded(px(10.))
                    .when(selected, |s| s.bg(p.surface).shadow_2xs())
                    .when(!selected, |s| {
                        s.hover(|s| s.bg(p.surface)).border_1().border_color(p.line)
                    })
                    .on_click(cx.listener(move |this, _, _, cx| this.select(ix, cx)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(26.))
                            .flex_shrink_0()
                            .rounded(px(7.))
                            .bg(if selected { p.brand_soft } else { p.neutral_bg })
                            .child(logos::logo(cx, dark, &entry.id, 17.)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(1.))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(palette::type_scale::BODY))
                                    .font_weight(if selected {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(if selected { p.ink } else { p.ink_secondary })
                                    .child(entry.name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(p.ink_muted)
                                    .truncate()
                                    .child(if entry.installed {
                                        format!(
                                            "{} provider · {} key",
                                            entry.provider_count, entry.connected_count
                                        )
                                    } else {
                                        crate::i18n::tr(cx, "belum terpasang").to_string()
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .px(px(7.))
                            .h(px(20.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(if selected { p.brand_soft } else { p.neutral_bg })
                            .text_color(if selected { p.brand_text } else { p.ink_muted })
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(entry.provider_count.to_string()),
                    ),
            );
        }

        // Instalasi baru: tidak ada config dan belum ada pilihan, jadi kolom
        // kiri benar-benar kosong dan satu-satunya jalan masuk adalah tombol.
        let empty = self.entries.is_empty();
        let body = if empty {
            v_flex()
                .flex_1()
                .justify_center()
                .px(px(18.))
                .gap(px(6.))
                .items_center()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(34.))
                        .rounded(px(10.))
                        .bg(p.neutral_bg)
                        .text_color(p.ink_muted)
                        .text_size(px(16.))
                        .child(IconName::SquareTerminal),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(crate::i18n::tr(cx, "Belum ada harness")),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(p.ink_muted)
                        .text_center()
                        .child(crate::i18n::tr(
                            cx,
                            "Pilih tool yang mau diatur lewat tombol di bawah.",
                        )),
                )
                .into_any_element()
        } else {
            items.into_any_element()
        };

        v_flex()
            .w(px(258.))
            .flex_shrink_0()
            .bg(p.surface_muted)
            .border_r_1()
            .border_color(p.line)
            .child(
                h_flex()
                    .px(px(20.))
                    .pt(px(16.))
                    .pb(px(10.))
                    .gap(px(8.))
                    .items_baseline()
                    .child(palette::kicker("HARNESS"))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(p.ink_muted)
                            .child(format!("{} {}", self.entries.len(), "terpasang")),
                    ),
            )
            .child(body)
            .when(!empty, |s| s.child(div().flex_1()))
            .when(!empty, |s| s.child(self.sidebar_summary(p, cx)))
            .child(
                h_flex()
                    .id("add-harness")
                    .mx(px(10.))
                    .mb(px(10.))
                    .when(!empty, |s| s.mt(px(4.)))
                    .when(empty, |s| s.mb(px(16.)))
                    .px(px(12.))
                    .h(px(38.))
                    .gap(px(8.))
                    .items_center()
                    .rounded(px(10.))
                    .border_1()
                    .border_dashed()
                    .border_color(p.line_strong)
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if empty { p.brand_text } else { p.ink_secondary })
                    .cursor_pointer()
                    .hover(|s| s.bg(p.surface).border_color(p.brand))
                    .child(IconName::Plus)
                    .child(crate::i18n::tr(cx, "Tambah harness baru"))
                    .on_click(cx.listener(|this, _, _, cx| this.open_picker(cx))),
            )
            .child(
                v_flex()
                    .px(px(20.))
                    .py(px(13.))
                    .gap(px(5.))
                    .border_t_1()
                    .border_color(p.line)
                    .child(
                        v_flex()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.ink_secondary)
                                    .child("Hakonfig"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_family(palette::MONO)
                                    .text_color(p.ink_muted)
                                    .child(format!("v{}", crate::VERSION)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .line_height(relative(1.45))
                            .text_color(p.ink_muted)
                            .child("Set up the AI Provider your harness doesn't ship with"),
                    ),
            )
    }

    /// Ringkasan harness aktif di kaki sidebar.
    ///
    /// Sebelumnya bagian bawah sidebar kosong total (87% kanvas kosong di
    /// situ) padahal informasinya tersedia: jumlah provider, key, model, dan
    /// lokasi config. Sekarang ruang kosong itu dipakai untuk hal yang
    /// benar-benar membantu, bukan decoration.
    fn sidebar_summary(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(entry) = self.active() else {
            return div().into_any_element();
        };
        let with_key = entry
            .snapshot
            .as_ref()
            .map(|s| s.providers.iter().filter(|pr| pr.has_key).count())
            .unwrap_or(entry.connected_count);
        let models = entry.model_count();

        // Provider yang belum punya key = hal yang paling perlu dikerjakan
        // pengguna, jadi bukan sekadar angka: ditofil daftar.
        let without_key: Vec<String> = entry
            .snapshot
            .as_ref()
            .map(|s| {
                s.providers
                    .iter()
                    .filter(|pr| !pr.has_key)
                    .map(|pr| pr.name.clone())
                    .collect()
            })
            .unwrap_or_default();

        let mut stats = v_flex().gap(px(7.));
        for (label, value) in [
            ("Provider", entry.provider_count.to_string()),
            ("Punya key", with_key.to_string()),
            ("Model", models.to_string()),
        ] {
            stats = stats.child(
                h_flex()
                    .gap(px(8.))
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(11.5))
                            .text_color(p.ink_muted)
                            .child(label),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.ink)
                            .child(value),
                    ),
            );
        }

        // Daftar provider yang belum punya key: isi ruang yang tadinya kosong
        // dengan hal yang benar-benar harus dikerjakan.
        let mut todo = v_flex().gap(px(5.));
        for name in without_key.iter().take(4) {
            todo = todo.child(
                h_flex()
                    .gap(px(7.))
                    .items_center()
                    .child(
                        div()
                            .w(px(5.))
                            .h(px(5.))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(p.warn_text),
                    )
                    .child(
                        div()
                            .truncate()
                            .flex_1()
                            .text_size(px(11.5))
                            .text_color(p.ink_secondary)
                            .child(name.clone()),
                    ),
            );
        }
        let todo_more = without_key.len().saturating_sub(4);

        v_flex()
            .mx(px(10.))
            .mb(px(10.))
            .p(px(13.))
            .gap(px(11.))
            .rounded(px(12.))
            .bg(p.surface)
            .border_1()
            .border_color(p.line)
            .shadow_2xs()
            .child(
                h_flex()
                    .gap(px(8.))
                    .items_center()
                    .child(palette::kicker("RINGKASAN"))
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font_family(palette::MONO)
                            .text_color(p.ink_muted)
                            .child(entry.name.clone()),
                    ),
            )
            .child(stats)
            .when(!without_key.is_empty(), |s| {
                s.child(
                    v_flex()
                        .gap(px(6.))
                        .child(
                            h_flex()
                                .gap(px(7.))
                                .items_center()
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.warn_text)
                                        .child(crate::i18n::tr(cx, "Perlu key")),
                                )
                                .child(div().flex_1())
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(p.ink_muted)
                                        .child(format!("{}", without_key.len())),
                                ),
                        )
                        .child(todo)
                        .when(todo_more > 0, |s| {
                            s.child(
                                div()
                                    .pl(px(12.))
                                    .text_size(px(10.5))
                                    .text_color(p.ink_muted)
                                    .child(format!(
                                        "+{todo_more} {}",
                                        crate::i18n::tr(cx, "lainnya")
                                    )),
                            )
                        }),
                )
            })
            .child(div().h(px(1.)).w_full().bg(p.line))
            .child(
                h_flex()
                    .gap(px(7.))
                    .items_center()
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(p.ink_muted)
                            .child("Config"),
                    )
                    .child(
                        div()
                            .truncate()
                            .flex_1()
                            .text_size(px(10.))
                            .font_family(palette::MONO)
                            .text_color(p.ink_muted)
                            .child(
                                std::path::Path::new(&entry.config_path)
                                    .file_name()
                                    .map(|s| s.to_string_lossy().to_string())
                                    .unwrap_or_else(|| entry.config_path.clone()),
                            ),
                    ),
            )
            .child(
                div()
                    .text_size(px(10.5))
                    .line_height(relative(1.4))
                    .text_color(p.ink_muted)
                    .child(crate::i18n::tr(
                        cx,
                        "Perubahan menulis config dan membuat backup otomatis.",
                    )),
            )
            .into_any_element()
    }

    /// Modal pemilih harness. Menampilkan seluruh harness yang dikenal core;
    /// yang sudah terpasang ditandai, yang sudah ada di sidebar tidak
    /// diduplikasi saat diklik.
    fn picker_overlay(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = palette::dark(cx);
        let mut options = v_flex().gap(px(4.));
        for info in catalog() {
            let id = info.id.clone();
            let already = self.entries.iter().any(|e| e.id == info.id);
            let selected = self.active().map(|e| e.id == info.id).unwrap_or(false);
            let chip = if already {
                (
                    crate::i18n::tr(cx, "sudah di daftar"),
                    p.brand_soft,
                    p.brand_text,
                )
            } else if info.installed {
                (crate::i18n::tr(cx, "terpasang"), p.ok_bg, p.ok_text)
            } else {
                (
                    crate::i18n::tr(cx, "belum terpasang"),
                    p.neutral_bg,
                    p.neutral_text,
                )
            };
            let installable = !info.installed && package::install_command(&info.id).is_some();
            let install_id = info.id.clone();
            let install_name = info.name.clone();

            options = options.child(
                h_flex()
                    .id(ElementId::Name(format!("pick-{id}").into()))
                    .px(px(12.))
                    .h(px(52.))
                    .gap(px(12.))
                    .items_center()
                    .rounded(px(11.))
                    .border_1()
                    .border_color(if selected { p.brand } else { p.line })
                    .cursor_pointer()
                    .hover(|s| s.bg(p.canvas))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(26.))
                            .flex_shrink_0()
                            .rounded(px(7.))
                            .bg(if selected { p.brand_soft } else { p.neutral_bg })
                            .child(logos::logo(cx, dark, &info.id, 18.)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(1.))
                            .child(
                                h_flex()
                                    .gap(px(6.))
                                    .items_center()
                                    .child(
                                        div()
                                            .text_size(px(palette::type_scale::BODY))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.ink)
                                            .child(info.name.clone()),
                                    )
                                    .when(info.experimental, |s| {
                                        s.child(
                                            div()
                                                .px(px(5.))
                                                .py(px(1.))
                                                .rounded_full()
                                                .bg(p.warn_bg)
                                                .text_color(p.warn_text)
                                                .text_size(px(9.5))
                                                .child(crate::i18n::tr(cx, "eksperimental")),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(11.5))
                                    .text_color(p.ink_muted)
                                    .child(info.notes.clone()),
                            ),
                    )
                    .when(installable, |s| {
                        s.child(
                            div()
                                .id(ElementId::Name(format!("install-{install_id}").into()))
                                .px(px(11.))
                                .h(px(28.))
                                .flex()
                                .items_center()
                                .rounded(px(8.))
                                .bg(p.brand_soft)
                                .text_color(p.brand_text)
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .cursor_pointer()
                                .hover(|s| s.bg(p.brand).text_color(p.on_brand))
                                .child(crate::i18n::tr(cx, "Install"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.start_install(
                                        install_id.clone(),
                                        install_name.clone(),
                                        cx,
                                    );
                                })),
                        )
                    })
                    .child(palette::chip(chip.0, chip.1, chip.2))
                    .on_click(cx.listener(move |this, _, _, cx| this.add_harness(id.clone(), cx))),
            );
        }

        // Harness yang baru bisa dipasang (belum punya adapter): baris ini hanya
        // menawarkan Install, bukan memilih harness.
        let id_lang = crate::i18n::lang(cx) == crate::i18n::Lang::Id;
        for entry in planned_catalog() {
            if self.entries.iter().any(|known| known.id == entry.id) {
                continue;
            }
            let version = self
                .planned_versions
                .iter()
                .find(|(id, _)| id == &entry.id)
                .and_then(|(_, version)| version.clone());
            let installable = version.is_none() && package::install_command(&entry.id).is_some();
            let description = if id_lang {
                entry
                    .description_id
                    .clone()
                    .unwrap_or_else(|| entry.description.clone())
            } else {
                entry.description.clone()
            };
            let install_id = entry.id.clone();
            let install_name = entry.name.clone();
            let chip = if version.is_some() {
                (crate::i18n::tr(cx, "terpasang"), p.ok_bg, p.ok_text)
            } else {
                (
                    crate::i18n::tr(cx, "belum terpasang"),
                    p.neutral_bg,
                    p.neutral_text,
                )
            };
            options = options.child(
                h_flex()
                    .id(ElementId::Name(format!("pick-{}", entry.id).into()))
                    .px(px(12.))
                    .h(px(52.))
                    .gap(px(12.))
                    .items_center()
                    .rounded(px(11.))
                    .border_1()
                    .border_color(p.line)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(26.))
                            .flex_shrink_0()
                            .rounded(px(7.))
                            .bg(p.neutral_bg)
                            .child(logos::logo(cx, dark, &entry.id, 18.)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(1.))
                            .child(
                                h_flex()
                                    .gap(px(6.))
                                    .items_center()
                                    .child(
                                        div()
                                            .text_size(px(palette::type_scale::BODY))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.ink)
                                            .child(entry.name.clone()),
                                    )
                                    .when_some(version.clone(), |s, value| {
                                        s.child(
                                            div()
                                                .text_size(px(10.))
                                                .font_family(palette::MONO)
                                                .text_color(p.ink_muted)
                                                .child(value),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(11.5))
                                    .text_color(p.ink_muted)
                                    .child(description),
                            ),
                    )
                    .when(installable, |s| {
                        s.child(
                            div()
                                .id(ElementId::Name(format!("install-{install_id}").into()))
                                .px(px(11.))
                                .h(px(28.))
                                .flex()
                                .items_center()
                                .rounded(px(8.))
                                .bg(p.brand_soft)
                                .text_color(p.brand_text)
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .cursor_pointer()
                                .hover(|s| s.bg(p.brand).text_color(p.on_brand))
                                .child(crate::i18n::tr(cx, "Install"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.start_install(
                                        install_id.clone(),
                                        install_name.clone(),
                                        cx,
                                    );
                                })),
                        )
                    })
                    .child(palette::chip(chip.0, chip.1, chip.2)),
            );
        }

        div()
            .id("picker-backdrop")
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(black().opacity(0.4))
            .on_click(cx.listener(|this, _, _, cx| this.close_picker(cx)))
            .child(
                v_flex()
                    .id("picker-card")
                    .w(px(500.))
                    .gap(px(12.))
                    .p(px(18.))
                    .rounded(px(16.))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .shadow_lg()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .items_start()
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_size(px(14.))
                                            .font_weight(FontWeight::BOLD)
                                            .child(crate::i18n::tr(cx, "Tambah harness baru")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .text_color(p.ink_muted)
                                            .child(crate::i18n::tr(
                                                cx,
                                                "Pilih tool yang mau diatur. Yang sudah punya config langsung terdeteksi.",
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .id("picker-close")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(24.))
                                    .rounded(px(7.))
                                    .cursor_pointer()
                                    .text_color(p.ink_muted)
                                    .hover(|s| s.bg(p.canvas).text_color(p.ink))
                                    .child(IconName::Close)
                                    .on_click(cx.listener(|this, _, _, cx| this.close_picker(cx))),
                            ),
                    )
                    .child(
                        v_flex()
                            .id("picker-scroll")
                            .max_h(px(460.))
                            .overflow_y_scroll()
                            .child(options),
                    ),
            )
    }

    /// Overlay pemilih model default. Daftar diambil dari snapshot harness
    /// aktif, jadi yang bisa dipilih hanya model yang benar-benar ada di config.
    fn model_picker_overlay(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.model_query_text.trim().to_lowercase();
        let snapshot = self.active().and_then(|entry| entry.snapshot.as_ref());
        let current =
            snapshot.and_then(|s| s.default_provider.clone().zip(s.default_model.clone()));
        let filter_name = self.model_provider.as_ref().and_then(|id| {
            snapshot.and_then(|s| {
                s.providers
                    .iter()
                    .find(|provider| &provider.id == id)
                    .map(|provider| provider.name.clone())
            })
        });

        let mut rows = v_flex().gap(px(1.));
        let mut shown = 0usize;
        if let Some(snapshot) = snapshot {
            for provider in &snapshot.providers {
                for model in &provider.models {
                    if !crate::picker::default_model_candidate(
                        provider,
                        model,
                        self.model_provider.as_deref(),
                        &query,
                    ) {
                        continue;
                    }
                    shown += 1;
                    let is_current =
                        current
                            .as_ref()
                            .is_some_and(|(default_provider, default_model)| {
                                default_provider == &provider.id && default_model == &model.id
                            });
                    let provider_id = provider.id.clone();
                    let model_id = model.id.clone();
                    rows = rows.child(
                        h_flex()
                            .id(ElementId::Name(
                                format!("pick-model-{}-{}", provider.id, model.id).into(),
                            ))
                            .px(px(11.))
                            .h(px(40.))
                            .gap(px(10.))
                            .items_center()
                            .rounded(px(9.))
                            .cursor_pointer()
                            .when(is_current, |s| s.bg(p.brand_soft))
                            .when(!is_current, |s| s.hover(|s| s.bg(p.canvas)))
                            .child(
                                div()
                                    .w(px(118.))
                                    .flex_shrink_0()
                                    .truncate()
                                    .text_size(px(11.))
                                    .text_color(p.ink_muted)
                                    .child(provider.name.clone()),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .truncate()
                                            .text_size(px(12.5))
                                            .font_family(palette::MONO)
                                            .text_color(p.ink)
                                            .child(model.id.clone()),
                                    )
                                    .when_some(model.name.clone(), |s, name| {
                                        s.child(
                                            div()
                                                .truncate()
                                                .text_size(px(9.5))
                                                .text_color(p.ink_muted)
                                                .child(name),
                                        )
                                    }),
                            )
                            .when(is_current, |s| {
                                s.child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(p.brand_text)
                                        .child(IconName::Check),
                                )
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.choose_default_model(provider_id.clone(), model_id.clone(), cx)
                            })),
                    );
                }
            }
        }

        if shown == 0 {
            rows = rows.child(
                v_flex()
                    .py(px(24.))
                    .items_center()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .child(crate::i18n::tr(cx, "Tidak ada model yang cocok.")),
                    )
                    .child(div().text_size(px(10.5)).text_color(p.ink_muted).child(
                        crate::i18n::tr(cx, "Kosongkan pencarian atau pilih provider lain."),
                    )),
            );
        }

        let title = match &filter_name {
            Some(name) => format!("{} · {name}", crate::i18n::tr(cx, "Model default")),
            None => crate::i18n::tr(cx, "Pilih model default").to_string(),
        };

        div()
            .id("model-picker-backdrop")
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(black().opacity(0.4))
            .on_click(cx.listener(|this, _, _, cx| this.close_model_picker(cx)))
            .child(
                v_flex()
                    .id("model-picker-card")
                    .w(px(560.))
                    .gap(px(12.))
                    .p(px(18.))
                    .rounded(px(16.))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .shadow_lg()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .items_start()
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_size(px(14.))
                                            .font_weight(FontWeight::BOLD)
                                            .child(title),
                                    )
                                    .child(
                                        div().text_size(px(10.5)).text_color(p.ink_muted).child(
                                            "Model ini yang dipakai harness saat tidak \
                                                 ada model yang ditentukan per sesi.",
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .id("model-picker-close")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(24.))
                                    .rounded(px(7.))
                                    .cursor_pointer()
                                    .text_color(p.ink_muted)
                                    .hover(|s| s.bg(p.canvas).text_color(p.ink))
                                    .child(IconName::Close)
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.close_model_picker(cx)),
                                    ),
                            ),
                    )
                    .child(palette::text_input(p, &self.model_query, IconName::Search))
                    .child(
                        v_flex()
                            .id("model-picker-scroll")
                            .max_h(px(420.))
                            .overflow_y_scroll()
                            .child(rows),
                    ),
            )
    }

    /// Overlay menu aksi provider. Barisnya sama dengan `provider_actions`,
    /// dipakai bersama dispatcher agar tidak ada aksi yang hanya tampil.
    fn actions_overlay(
        &self,
        provider_id: String,
        provider_name: String,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let provider = self
            .active()
            .and_then(|entry| entry.snapshot.as_ref())
            .and_then(|snapshot| {
                snapshot
                    .providers
                    .iter()
                    .find(|provider| provider.id == provider_id)
            })
            .cloned();

        let mut rows = v_flex().gap(px(2.));
        if let Some(provider) = &provider {
            for (code, label, hint) in provider_actions(provider) {
                let id = provider_id.clone();
                rows = rows.child(
                    v_flex()
                        .id(ElementId::Name(format!("action-{code}-{id}").into()))
                        .px(px(12.))
                        .py(px(9.))
                        .rounded(px(10.))
                        .cursor_pointer()
                        .hover(|s| s.bg(p.canvas))
                        .child(
                            div()
                                .text_size(px(palette::type_scale::BODY))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.ink)
                                .child(label),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_family(palette::MONO)
                                .text_color(p.ink_muted)
                                .child(hint),
                        )
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.provider_action(id.clone(), code, window, cx)
                        })),
                );
            }
        }

        div()
            .id("actions-backdrop")
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(black().opacity(0.4))
            .on_click(cx.listener(|this, _, _, cx| {
                this.actions = None;
                cx.notify();
            }))
            .child(
                v_flex()
                    .id("actions-card")
                    .w(px(460.))
                    .gap(px(8.))
                    .p(px(18.))
                    .rounded(px(16.))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .shadow_lg()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .items_center()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(24.))
                                    .flex_shrink_0()
                                    .rounded(px(7.))
                                    .bg(p.brand_soft)
                                    .child(logos::logo(cx, palette::dark(cx), &provider_id, 16.)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::BOLD)
                                    .child(provider_name.clone()),
                            )
                            .child(
                                div()
                                    .id("actions-close")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(24.))
                                    .rounded(px(7.))
                                    .cursor_pointer()
                                    .text_color(p.ink_muted)
                                    .hover(|s| s.bg(p.canvas).text_color(p.ink))
                                    .child(IconName::Close)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.actions = None;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(div().text_size(px(10.5)).text_color(p.ink_muted).child(
                        "Aksi langsung menulis config; backup dibuat \
                                 otomatis sebelum penulisan.",
                    ))
                    .child(rows),
            )
    }

    /// Modal log install/uninstall: perintah yang dijalankan, status, dan
    /// output package manager baris per baris.
    fn install_overlay(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(state) = &self.install else {
            return div().into_any_element();
        };
        let title = match state.kind {
            InstallKind::Install => {
                format!("{} {}", crate::i18n::tr(cx, "Install"), state.name)
            }
            InstallKind::Uninstall => {
                format!("{} {}", crate::i18n::tr(cx, "Uninstall"), state.name)
            }
        };
        let running = state.running;
        let status_ok = state.result.as_ref().map(|result| result.ok);
        let status_text = match (running, status_ok) {
            (true, _) => crate::i18n::tr(cx, "Menjalankan perintah…").to_string(),
            (false, Some(true)) => crate::i18n::tr(cx, "Selesai").to_string(),
            (false, Some(false)) => crate::i18n::tr(cx, "Gagal").to_string(),
            (false, None) => String::new(),
        };
        let status_color = match status_ok {
            Some(true) => p.ok_text,
            Some(false) => p.danger,
            None => p.ink_secondary,
        };
        let mut log = v_flex().gap(px(1.));
        for line in &state.lines {
            log = log.child(
                div()
                    .text_size(px(10.5))
                    .font_family(palette::MONO)
                    .text_color(p.ink_secondary)
                    .child(line.clone()),
            );
        }
        if state.lines.is_empty() {
            log = log.child(
                div()
                    .text_size(px(10.5))
                    .text_color(p.ink_muted)
                    .child(crate::i18n::tr(cx, "Belum ada output.")),
            );
        }

        div()
            .id("install-backdrop")
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(black().opacity(0.4))
            .on_click(cx.listener(|this, _, _, cx| {
                if !this.install.as_ref().is_some_and(|state| state.running) {
                    this.install = None;
                    cx.notify();
                }
            }))
            .child(
                v_flex()
                    .id("install-card")
                    .w(px(540.))
                    .gap(px(12.))
                    .p(px(18.))
                    .rounded(px(16.))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .shadow_lg()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .text_size(px(palette::type_scale::HEADING))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.ink)
                            .child(title),
                    )
                    .child(
                        div()
                            .px(px(10.))
                            .py(px(8.))
                            .rounded(px(8.))
                            .bg(p.surface_muted)
                            .border_1()
                            .border_color(p.line)
                            .text_size(px(11.))
                            .font_family(palette::MONO)
                            .text_color(p.ink_secondary)
                            .child(state.command.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(status_color)
                            .child(status_text),
                    )
                    .child(
                        div()
                            .id("install-log")
                            .h(px(180.))
                            .overflow_y_scroll()
                            .p(px(10.))
                            .rounded(px(8.))
                            .bg(p.canvas)
                            .border_1()
                            .border_color(p.line)
                            .child(log),
                    )
                    .child(
                        h_flex().justify_end().child(
                            palette::soft_button(p, "install-close", crate::i18n::tr(cx, "Tutup"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if !this.install.as_ref().is_some_and(|state| state.running) {
                                        this.install = None;
                                        cx.notify();
                                    }
                                })),
                        ),
                    ),
            )
            .into_any_element()
    }

    /// Overlay konfirmasi untuk aksi destruktif.
    fn confirm_overlay(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(state) = &self.confirm else {
            return div().into_any_element();
        };
        let title = state.title.clone();
        let body = state.body.clone();
        let ok_text = state.ok_text;
        let success = state.success;
        let action = state.action.clone();

        div()
            .id("confirm-backdrop")
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(black().opacity(0.4))
            .on_click(cx.listener(|this, _, _, cx| {
                this.confirm = None;
                cx.notify();
            }))
            .child(
                v_flex()
                    .id("confirm-card")
                    .w(px(460.))
                    .gap(px(12.))
                    .p(px(18.))
                    .rounded(px(16.))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .shadow_lg()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .text_size(px(palette::type_scale::HEADING))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.ink)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(relative(1.5))
                            .text_color(p.ink_secondary)
                            .child(body),
                    )
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .justify_end()
                            .child(
                                palette::soft_button(
                                    p,
                                    "confirm-cancel",
                                    crate::i18n::tr(cx, "Batal"),
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.confirm = None;
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(palette::brand_button(p, "confirm-ok", ok_text).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.confirm = None;
                                    match action.clone() {
                                        ConfirmAction::Edit(op) => {
                                            this.apply_op(op, success, cx);
                                        }
                                        ConfirmAction::Restore { backup_id } => {
                                            this.run_restore(backup_id, cx);
                                        }
                                        ConfirmAction::FixNotice { code, provider } => {
                                            this.run_fix_notice(code, provider, cx);
                                        }
                                        ConfirmAction::Uninstall {
                                            harness_id,
                                            name,
                                            command,
                                        } => {
                                            this.start_install_command(
                                                harness_id, name, command, false, cx,
                                            );
                                        }
                                    }
                                }),
                            )),
                    ),
            )
            .into_any_element()
    }
}

/// Baris menu yang tersedia untuk satu provider. Dipakai overlay aksi supaya
/// aksi yang tidak relevan (mis. key env tidak bisa dilupakan) tidak muncul.
fn provider_actions(provider: &ProviderSummary) -> Vec<(u8, String, String)> {
    let mut actions: Vec<(u8, String, String)> = vec![
        (
            0,
            "Edit provider".into(),
            "endpoint, key, dan model · nama/id terkunci".into(),
        ),
        (
            1,
            "Kelola model".into(),
            format!("{} model terpasang", provider.models.len()),
        ),
    ];
    if !provider.models.is_empty() {
        actions.push((
            2,
            "Jadikan model default".into(),
            "pilih model default harness".into(),
        ));
    }
    if provider.can_toggle {
        let (label, hint) = if provider.enabled {
            (
                "Nonaktifkan",
                "sembunyikan dari harness · bisa diaktifkan lagi",
            )
        } else {
            ("Aktifkan", "tampilkan lagi di harness · config tetap utuh")
        };
        actions.push((3, label.to_string(), hint.to_string()));
    }
    if provider.key_stored {
        actions.push((
            4,
            "Lupakan kredensial".into(),
            "hapus key tersimpan · backup dulu".into(),
        ));
    }
    actions.push((
        5,
        "Hapus provider".into(),
        "hapus entry dari config · backup dulu".into(),
    ));
    actions
}
