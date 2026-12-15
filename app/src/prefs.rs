//! Preferensi pengguna: tema, bahasa, skala tampilan, dan daftar harness yang
//! pernah dipilih lewat "Tambah harness baru".
//!
//! Disimpan sebagai teks `kunci=nilai` di direktori config pengguna
//! (`$XDG_CONFIG_HOME/hakonfig/prefs`, default `~/.config/hakonfig/prefs`).
//! Kalau direktori itu tidak bisa ditulis, aksi tetap berlaku untuk sesi ini:
//! preferensi adalah kenyamanan, bukan syarat untuk memakai aplikasi.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

fn config_base() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        && dir.is_absolute()
    {
        return dir;
    }
    #[cfg(windows)]
    if let Some(dir) = std::env::var_os("APPDATA").map(PathBuf::from) {
        return dir;
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join(".config")
}

fn file() -> PathBuf {
    config_base().join("hakonfig").join("prefs")
}

/// Isi file yang sudah dibaca; ditulis ulang setiap kali ada perubahan.
struct Store {
    dark: bool,
    lang: String,
    scale: f32,
    added: Vec<String>,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            dark: false,
            lang: "id".into(),
            scale: 1.15,
            added: Vec::new(),
        }
    }
}

impl Store {
    fn parse(text: &str) -> Self {
        let mut store = Self::default();
        for line in text.lines() {
            let line = line.trim();
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            match key.trim() {
                "theme" => store.dark = value.trim() == "dark",
                "lang" => store.lang = value.trim().to_string(),
                "scale" => {
                    if let Ok(v) = value.trim().parse::<f32>() {
                        store.scale = v.clamp(0.8, 2.0);
                    }
                }
                "harness" => {
                    let id = value.trim();
                    if !id.is_empty() && !store.added.iter().any(|known| known == id) {
                        store.added.push(id.to_string());
                    }
                }
                _ => {}
            }
        }
        store
    }

    fn render(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "theme={}\n",
            if self.dark { "dark" } else { "light" }
        ));
        out.push_str(&format!("lang={}\n", self.lang));
        out.push_str(&format!("scale={}\n", self.scale));
        for id in &self.added {
            out.push_str(&format!("harness={id}\n"));
        }
        out
    }
}

static STORE: Mutex<Option<Store>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    let mut guard = STORE.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        let loaded = fs::read_to_string(file())
            .map(|text| Store::parse(&text))
            .unwrap_or_default();
        *guard = Some(loaded);
    }
    let store = guard.as_mut().expect("store baru saja diisi");
    // Bandingkan sebelum/sesudah: memuat nilai yang sama (mis. skala saat
    // startup) tidak boleh membuat file preferensi padahal belum ada.
    let before = store.render();
    let result = f(store);
    let rendered = store.render();
    drop(guard);
    if rendered != before {
        save(&rendered);
    }
    result
}

fn save(text: &str) {
    let path = file();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Err(error) = fs::write(&path, text) {
        eprintln!(
            "[hakonfig] gagal menyimpan preferensi ({}): {error}",
            path.display()
        );
    }
}

/// Baca preferensi sekali di awal tanpa menulis ulang file.
pub fn load() -> (bool, String, f32, Vec<String>) {
    let guard = STORE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(store) = guard.as_ref() {
        return (
            store.dark,
            store.lang.clone(),
            store.scale,
            store.added.clone(),
        );
    }
    drop(guard);
    let text = fs::read_to_string(file()).unwrap_or_default();
    let store = Store::parse(&text);
    let result = (
        store.dark,
        store.lang.clone(),
        store.scale,
        store.added.clone(),
    );
    let mut guard = STORE.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        *guard = Some(store);
    }
    result
}

pub fn set_dark(dark: bool) {
    with(|store| store.dark = dark);
}

pub fn set_lang(lang: &str) {
    let lang = lang.to_string();
    with(|store| store.lang = lang);
}

pub fn set_scale(scale: f32) {
    with(|store| store.scale = scale.clamp(0.8, 2.0));
}

pub fn added() -> Vec<String> {
    with(|store| store.added.clone())
}

pub fn add_harness(id: &str) {
    let id = id.to_string();
    with(|store| {
        if !store.added.iter().any(|known| known == &id) {
            store.added.push(id);
        }
    });
}
