//! Pembacaan data harness lewat `hakonfig_core::api`.
//!
//! Tidak ada logika konfigurasi di sini: semua datang dari crate core yang sama
//! dengan `hakonfig-cli`.

use std::sync::OnceLock;
use std::time::Instant;

use hakonfig_core::api;
use hakonfig_core::api::TargetInfo;
use hakonfig_core::engine::catalog::{self as harness_catalog, HarnessCatalogEntry};
use hakonfig_core::engine::model::{HarnessInfo, HarnessSnapshot, Notice};

pub struct HarnessEntry {
    pub id: String,
    pub name: String,
    pub installed: bool,
    pub experimental: bool,
    pub provider_count: usize,
    pub connected_count: usize,
    pub version: Option<String>,
    pub config_path: String,
    pub snapshot: Option<HarnessSnapshot>,
    pub error: Option<String>,
    /// (baca config, deteksi versi tool) dalam milidetik.
    pub timings: (u128, u128),
}

impl HarnessEntry {
    /// Baca config saja. `harness_version()` sengaja TIDAK dipanggil di sini:
    /// dia spawn proses `<bin> --version` (±1.000 ms di mesin ini), dan itu
    /// membuat frame pertama menunggu pekerjaan yang tidak dibutuhkan layar.
    ///
    /// `info` datang dari `catalog()` supaya satu-satunya pemanggil
    /// `list_harnesses()` adalah pemilik daftar, bukan setiap entry.
    pub fn load(info: HarnessInfo) -> Self {
        let t_read = Instant::now();
        let (snapshot, error) = match api::read_harness(info.id.clone()) {
            Ok(snap) => (Some(snap), None),
            Err(e) => (None, Some(e)),
        };
        let read_ms = t_read.elapsed().as_millis();

        Self {
            timings: (read_ms, 0),
            version: None,
            config_path: info
                .files
                .first()
                .map(|f| f.path.clone())
                .unwrap_or_default(),
            id: info.id,
            name: info.name,
            installed: info.installed,
            experimental: info.experimental,
            provider_count: info.provider_count,
            connected_count: info.connected_count,
            snapshot,
            error,
        }
    }

    pub fn model_count(&self) -> usize {
        self.snapshot
            .as_ref()
            .map(|s| s.providers.iter().map(|p| p.models.len()).sum())
            .unwrap_or(0)
    }
}

/// Notice untuk satu harness: hal di config yang membuat provider/model tidak
/// terlihat harness. Dibaca terpisah karena biayanya ±25 ms per harness —
/// hanya untuk harness yang sedang dibuka.
pub fn load_notices(harness: String) -> Vec<Notice> {
    api::list_notices(Some(harness)).unwrap_or_default()
}

/// Probe versi tool di background, terpisah dari pembacaan config.
///
/// Diukur: 4 harness = ±1.000 ms, dan 604 ms di antaranya `omp` (pembungkus
/// Node). Karena itu hasilnya datang belakangan, bukan menahan frame pertama.
pub fn probe_versions(ids: Vec<String>) -> Vec<(String, Option<String>, u128)> {
    ids.into_iter()
        .map(|id| {
            let t = Instant::now();
            let version = api::harness_version(&id);
            (id, version, t.elapsed().as_millis())
        })
        .collect()
}

/// Semua harness yang dikenal core, untuk picker "Tambah harness baru".
pub fn catalog() -> Vec<HarnessInfo> {
    api::list_harnesses()
}

/// Entri katalog yang baru bisa dipasang (belum punya adapter), mis. Claude
/// Code, Codex CLI, Gemini CLI. Daftar ini yang mengisi bagian pemasangan di
/// picker "Tambah harness baru".
pub fn planned_catalog() -> Vec<HarnessCatalogEntry> {
    harness_catalog::all()
        .into_iter()
        .filter(|entry| entry.kind == "planned")
        .collect()
}

/// Home pengguna lain (mis. akun agent di VPS) yang punya harness terpasang.
/// Aplikasi desktop hanya mengelola home miliknya sendiri, tapi keberadaan
/// home lain perlu disebut supaya harness tidak terlihat "hilang".
pub fn targets() -> &'static [TargetInfo] {
    static TARGETS: OnceLock<Vec<TargetInfo>> = OnceLock::new();
    TARGETS.get_or_init(api::list_targets).as_slice()
}

/// Harness yang tampil di sidebar: yang sudah punya config/binary, ditambah
/// yang pernah dipilih pengguna lewat picker. Instalasi baru tanpa config dan
/// tanpa pilihan = daftar kosong.
pub fn load_all(added: &[String]) -> (Vec<HarnessEntry>, u128) {
    let started = Instant::now();
    let entries: Vec<HarnessEntry> = api::list_harnesses()
        .into_iter()
        .filter(|h| h.installed || added.iter().any(|id| id == &h.id))
        .map(|h| {
            let t = Instant::now();
            let entry = HarnessEntry::load(h);
            eprintln!(
                "[hakonfig]   {}: {} ms baca config — {} provider, {} model",
                entry.id,
                t.elapsed().as_millis(),
                entry.provider_count,
                entry.model_count()
            );
            entry
        })
        .collect();
    (entries, started.elapsed().as_millis())
}
