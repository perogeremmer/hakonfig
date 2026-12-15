//! Terjemahan UI (ID/EN).
//!
//! Cara kerja: setiap label ditulis apa adanya dalam bahasa Indonesia di kode,
//! lalu dibungkus [`t`]. Kalau bahasa aktif Indonesia, teks aslinya
//! dikembalikan; kalau English, dicari padanannya di tabel di bawah.
//!
//! Kenapa bukan tabel key (`t("add_provider")`)? Karena teks Indonesia sudah
//! tersebar di ±100 tempat; memakai teksnya sendiri sebagai kunci membuat diff
//! lebih kecil, tidak ada kunci hilang, dan kalau ada label baru yang belum
//! diterjemahkan, UI tetap menampilkan sesuatu yang masuk akal (bahasa
//! Indonesia), bukan `add_provider` mentah.
//!
//! Pilihan bahasa disimpan sebagai global GPUI (dan di `prefs`), jadi view
//! mana pun bisa membacanya tanpa menembus state `App`.

use gpui_kit::*;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Lang {
    #[default]
    Id,
    En,
}

impl Lang {
    #[allow(dead_code)] // dipakai kalau pemilih bahasa dipindah ke top bar
    pub fn label(self) -> &'static str {
        match self {
            Lang::Id => "Indonesia",
            Lang::En => "English",
        }
    }

    fn is_en(self) -> bool {
        matches!(self, Lang::En)
    }
}

#[derive(Clone, Copy, Default)]
struct UiLang(Lang);

impl Global for UiLang {}

/// Pasang bahasa awal. Wajib dipanggil sekali di `main` sebelum render:
/// `read_global` panik kalau global-nya belum ada.
pub fn init(cx: &mut App) {
    if cx.try_global::<UiLang>().is_none() {
        cx.set_global(UiLang(Lang::Id));
    }
}

pub fn lang(cx: &impl AppContext) -> Lang {
    cx.read_global(|l: &UiLang, _| l.0)
}

pub fn set_lang(want: Lang, cx: &mut App) {
    if cx.try_global::<UiLang>().map(|l| l.0) == Some(want) {
        return;
    }
    cx.set_global(UiLang(want));
    crate::prefs::set_lang(match want {
        Lang::Id => "id",
        Lang::En => "en",
    });
    cx.refresh_windows();
}

/// Terjemahkan satu label tanpa `cx` (dipakai di luar render, mis. saat
/// menyiapkan teks untuk toast). Karena bahasa butuh context, versi ini
/// memakai bahasa default; di render selalu pakai [`tr`].
#[allow(dead_code)]
pub fn t(id: &'static str) -> &'static str {
    id
}

/// Versi yang sadar bahasa: dipakai di render, karena `t` butuh `cx`.
pub fn tr(cx: &impl AppContext, id: &'static str) -> &'static str {
    if !lang(cx).is_en() {
        return id;
    }
    en(id)
}

/// Tabel padanan Indonesia → English. Kalau sebuah label tidak ada di sini,
/// teks Indonesia dikembalikan (lihat [`tr`]).
fn en(id: &'static str) -> &'static str {
    match id {
        // ---------------------------------------------------------- shell
        "Tambah provider" => "Add provider",
        "Riwayat" => "History",
        "Pengaturan" => "Settings",
        "Providers" => "Providers",
        "Cari provider…" => "Search providers…",
        "Cari model…" => "Search models…",
        "Belum ada harness" => "No harness yet",
        "Pilih tool yang mau diatur lewat tombol di bawah." => {
            "Pick a tool to configure using the button below."
        }
        "Tambah harness baru" => "Add new harness",
        "belum terpasang" => "not installed",
        "terpasang" => "installed",
        "sudah di daftar" => "already listed",
        "eksperimental" => "experimental",
        "Pilih model default" => "Select default model",
        "Tidak ada model yang cocok." => "No matching model.",
        "Kosongkan pencarian atau pilih provider lain." => {
            "Clear the search or pick another provider."
        }
        "Batal" => "Cancel",
        "Hapus" => "Delete",
        "Perlu key" => "Needs key",
        "RINGKASAN" => "SUMMARY",
        "Config" => "Config",
        "Perubahan menulis config dan membuat backup otomatis." => {
            "Changes write config and create a backup automatically."
        }
        "HARNESS" => "HARNESS",
        "Lupakan kredensial" => "Forget credential",
        "Kredensial dilupakan" => "Credential forgotten",
        "Hapus provider" => "Delete provider",
        "Edit provider" => "Edit provider",
        "Kelola model" => "Manage models",
        "Jadikan model default" => "Set as default model",
        "Nonaktifkan" => "Disable",
        "Aktifkan" => "Enable",
        "endpoint, key, dan model · nama/id terkunci" => {
            "endpoint, key, and models · name/id locked"
        }
        "model terpasang" => "models installed",
        "pilih model default harness" => "pick the harness default model",
        "sembunyikan dari harness · bisa diaktifkan lagi" => {
            "hide from harness · can be enabled again"
        }
        "tampilkan lagi di harness · config tetap utuh" => {
            "show in harness again · config untouched"
        }
        "hapus key tersimpan · backup dulu" => "remove stored key · backup first",
        "hapus entry dari config · backup dulu" => "remove entry from config · backup first",
        "Aksi langsung menulis config; backup dibuat otomatis sebelum penulisan." => {
            "Actions write config directly; a backup is created before writing."
        }
        "Model ini yang dipakai harness saat tidak ada model yang ditentukan per sesi." => {
            "This model is used by the harness when no per-session model is set."
        }
        "Aksi" => "Actions",
        "AKSI" => "ACTIONS",

        // ------------------------------------------------------- providers
        "Semua" => "All",
        "Punya key" => "Has key",
        "Tanpa key" => "No key",
        "Nonaktif" => "Disabled",
        "Tool yang sudah punya config terdeteksi otomatis." => {
            "Tools that already have a config are detected automatically."
        }
        "Membaca konfigurasi harness…" => "Reading harness config…",
        "perlu dibereskan manual" => "needs a manual fix",
        "TEMUAN" => "FINDINGS",
        "Perbaiki temuan" => "Fix finding",
        "Temuan diperbaiki" => "Finding fixed",
        "Belum ada provider di harness ini." => "No providers in this harness yet.",
        "Tidak ada provider yang cocok." => "No matching provider.",
        "Tambahkan provider lewat form tiga langkah." => "Add one using the provider form.",
        "Coba kata kunci lain, misalnya nama provider." => {
            "Try another keyword, for example the provider name."
        }
        "Setiap perubahan menulis config dan membuat backup otomatis." => {
            "Every change writes config and creates a backup automatically."
        }
        "provider baru untuk harness ini" => "new provider for this harness",
        "Tambah provider dan riwayat backup" => "Add a provider and browse backups",
        "kredensial" => "credential",
        "ada" => "present",
        "belum ada" => "missing",
        "BERKAS CONFIG" => "CONFIG FILES",
        "Belum diatur — pilih model yang dipakai harness." => {
            "Not set — pick the model this harness uses."
        }
        "Pilih" => "Choose",
        "Ganti" => "Change",
        "key tersimpan" => "key stored",
        "tanpa key" => "no key",
        "reasoning" => "reasoning",
        "model lain" => "more models",
        "DEFAULT MODEL" => "DEFAULT MODEL",
        "model" => "models",
        "Config dibaca ulang" => "Config reloaded",
        "dibaca ulang" => "reloaded",

        // ------------------------------------------------------------ add
        "Tempel API key…" => "Paste API key…",
        "Nama tampilan" => "Display name",
        "Pilih harness aktif terlebih dahulu." => "Select an active harness first.",
        "Pilih minimal satu model." => "Pick at least one model.",
        "Terapkan perubahan" => "Apply changes",
        "Terapkan" => "Apply",
        "Menulis…" => "Writing…",
        "Kembali" => "Back",
        "Pilih provider" => "Pick a provider",
        "Isi sendiri id, base URL, dan jenis API." => "Enter your own id, base URL, and API kind.",
        "Klik kartu untuk lanjut ke langkah 2." => "Click a card to continue to step 2.",
        "Tidak ada preset yang cocok. Gunakan kartu Custom." => {
            "No matching preset. Use the Custom card."
        }
        "Nama" => "Name",
        "Simpan key" => "Save key",
        "belum ada di env" => "not in env",
        "tersimpan sebagai {}" => "stored as {}",
        "Berjalan di background; tidak menyentuh file." => {
            "Runs in the background; it does not touch files."
        }
        "Gagal" => "Failed",
        "CONTOH MODEL" => "SAMPLE MODELS",
        "Pilih semua" => "Select all",
        "Kosongkan" => "Clear",
        "Sync model" => "Sync models",
        "Menyinkron…" => "Syncing…",
        "Sync gagal" => "Sync failed",
        "Belum ada daftar model." => "No model list yet.",
        "Tidak ada model yang cocok dengan pencarian." => "No model matches your search.",
        "Pratinjau diff" => "Preview diff",
        "Pratinjau dulu; penulisan lewat tombol Terapkan." => {
            "Preview first; writing happens via the Apply button."
        }
        "Pratinjau perubahan" => "Preview changes",
        "Ubah key, endpoint, dan model provider yang sudah ada." => {
            "Change the key, endpoint, and models of an existing provider."
        }
        "Pilih preset, isi key, lalu tentukan model yang dipakai." => {
            "Pick a preset, enter the key, then choose the models to use."
        }
        "Provider custom" => "Custom provider",
        "ID provider" => "Provider ID",
        "Skala tampilan" => "Display scale",
        "Jenis API" => "API kind",
        "Base URL" => "Base URL",
        "Key" => "Key",
        "Model" => "Models",
        "file baru" => "new files",
        "file diubah" => "files changed",
        "file ditulis" => "files written",

        // -------------------------------------------------------- history
        "Membaca backup…" => "Reading backups…",
        "Belum ada backup" => "No backups yet",
        "Backup dibuat otomatis setiap kali Hakonfig menulis config." => {
            "A backup is created every time Hakonfig writes config."
        }
        "RIWAYAT" => "HISTORY",
        "Muat ulang" => "Reload",
        "Backup" => "Backup",
        "backup tersimpan" => "backups saved",
        "tiap penulisan config membuat satu" => "one per config write",
        "Restore backup" => "Restore backup",
        "Backup dipulihkan" => "Backup restored",
        "Restore" => "Restore",
        "Restore menyalin ulang isi backup ke config; file sekarang di-backup dulu." => {
            "Restore copies the backup contents back into the config; the current files are backed up first."
        }
        "berkas" => "files",
        "hilang" => "missing",

        // -------------------------------------------------- install / package
        "Install" => "Install",
        "Uninstall" => "Uninstall",
        "dihapus" => "removed",
        "Install gagal" => "Install failed",
        "Uninstall gagal" => "Uninstall failed",
        "tidak ada perintah install otomatis" => "no automatic install command",
        "tidak ada perintah uninstall otomatis" => "no automatic uninstall command",
        "Menjalankan perintah…" => "Running command…",
        "Selesai" => "Done",
        "Belum ada output." => "No output yet.",
        "ditambahkan" => "added",
        "lainnya" => "more",
        "key" => "keys",
        "Model default" => "Default model",
        "Terhubung" => "Connected",
        "dipilih" => "selected",
        "MODE API KEY" => "API KEY MODE",
        "Pakai environment" => "Use an environment variable",
        "MEMUAT" => "LOADING",
        "HOME LAIN" => "OTHER HOMES",
        "Aplikasi desktop hanya mengelola home milikmu; harness di home user lain dikelola lewat CLI:" => {
            "The desktop app only manages your own home; harnesses in other users' homes are managed via the CLI:"
        }
        "Tutup" => "Close",
        "Harness di-uninstall" => "Harness uninstalled",
        "Pilih tool yang mau diatur. Yang sudah punya config langsung terdeteksi." => {
            "Pick the tool to configure. Tools that already have a config are detected automatically."
        }
        "kembalikan config ke versi sebelumnya" => "restore config to a previous version",
        "Hakonfig mengatur provider untuk tool seperti Pi, OMP, OpenCode, dan Hermes. Tambahkan satu untuk mulai." => {
            "Hakonfig sets up providers for tools like Pi, OMP, OpenCode, and Hermes. Add one to start."
        }

        // ------------------------------------------------------- settings
        "Tema, bahasa, dan informasi aplikasi." => "Theme, language, and app information.",
        "Tampilan" => "Appearance",
        "Terang" => "Light",
        "Gelap" => "Dark",
        "Bahasa" => "Language",
        "Tentang" => "About",
        "Kode sumber" => "Source code",
        other => other,
    }
}
