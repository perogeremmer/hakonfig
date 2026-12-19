# Kontrak UI ↔ Core (native GPUI)

Aplikasi desktop (`app/`) memanggil `hakonfig_core::api` **langsung** — tidak
ada IPC, tidak ada DTO serde perantara, tidak ada webview. Sumber kebenaran tipe
adalah `crates/core/src/api.rs` dan `crates/core/src/engine/model.rs`.

Dokumen ini mencatat aturan perilaku yang harus dipegang UI. Semua poin di
bawah diwarisi dari kontrak lama dan tetap berlaku.

---

## Tipe yang dipakai UI

```rust
HarnessInfo { id, name, installed, experimental, files: Vec<ConfigFileInfo>,
              notes, provider_count, connected_count, read_error, home, user }
HarnessSnapshot { files, providers: Vec<ProviderSummary>, default_provider,
                  default_model, warnings, /* ... */ }
ProviderSummary { id, name, base_url, api, has_key, key_stored, key_display,
                  key_mode, key_env, enabled, can_toggle, models: Vec<ModelSummary> }
ModelSummary { id, name, context_window, max_tokens, reasoning }
Notice { code, harness, provider, message, fix: Option<String>, destructive }
PreviewResult { files: Vec<FileDiff>, warnings, will_create, will_modify }
ApplyResult { files_written, warnings, notices, /* ... */ }
```

`EditOp` yang dikenal: `Upsert(ProviderDraft)`, `SetModels { provider_id, models }`,
`SetKey { provider_id, key, key_mode }`, `SetDefault { provider_id, model_id }`,
`SetEnabled { provider_id, enabled }`, `Remove { provider_id }`,
`ForgetKey { provider_id }`.

---

## Aturan perilaku

- `harness_version()` menjalankan `<bin> --version` lewat shell login (timeout
  4 s) dan mengembalikan `None` bila tidak terdeteksi. UI **tidak boleh**
  menahannya di jalur frame pertama; baca config dulu, probe versi di
  background (`app/src/data.rs`).
- `apply_edit` boleh dipanggil walau tidak ada perubahan; ia mengembalikan
  `files_written: []` tanpa membuat backup.
- `apply_edit` sudah merapikan sendiri hal yang bisa dirapikan: scope
  `enabledModels` Pi dilebarkan dan provider yang ditulis dikeluarkan dari
  daftar disable OMP/OpenCode, tampil sebagai diff biasa pada file settings.
  `notices` yang tersisa (mis. id bentrok dengan provider bawaan) tetap
  dikembalikan; notice dengan `fix` bukan `None` **wajib** ditawarkan sebagai
  tombol yang memanggil `fix_notice`, bukan hanya dicetak sebagai teks.
- Notice dengan `destructive = true` (menghapus kredensial) selalu lewat dialog
  konfirmasi eksplisit sebelum `fix_notice` dijalankan.
- `fix_notice` hanya menerima notice yang masih ada; notice yang sudah beres
  ditolak dengan error, jadi tombolnya aman ditekan dua kali.
- Aksi per provider wajib terpisah: **change key** (`SetKey`), **choose models**
  (`SetModels`), dan **set as default** (`SetDefault`). Jangan memakai `Upsert`
  untuk salah satunya, karena itu memaksa UI mengirim ulang seluruh draft
  (termasuk key) hanya untuk mengganti satu hal.
- `SetModels` mengirim daftar lengkap: model yang tidak disertakan berarti
  dihapus (backup tetap dibuat). `SetKey` menolak provider yang belum ada.
- `SetModels` tidak didukung Hermes (config-nya memang tidak menyimpan daftar
  model); backend mengembalikan error yang menjelaskan itu.
- Form provider: untuk provider yang id-nya ada di `ProviderPreset` (katalog
  Hakonfig) **dan** `base_url`/`api`/`name` masih sama dengan katalog, form
  hanya menampilkan API key + model. Endpoint ditampilkan sebagai kartu info
  (read-only) dan payload `Upsert` tetap mengirim nilai katalog. Provider custom
  (id tidak dikenal) tetap memakai form lengkap.
- Form provider custom: `Jenis API` berupa combo box (bukan input teks bebas)
  dengan default `openai-completions`. Opsi baru ditambahkan di
  `CUSTOM_APIS` (`app/src/views/add.rs`) saat dukungannya siap; nilai provider
  lama yang belum ada di daftar tetap ditampilkan dan dipertahankan saat edit.
- `ProviderPreset.models` boleh kosong; UI membiarkan pengguna mengisi lewat
  **Sync model** sebelum menyimpan.
- Mode env memakai nama variabel `<PROVIDER_ID>_API_KEY` (aturan `env_name_from`
  di backend). UI menampilkan nama itu, bukan `envVar` dari preset, supaya hint
  dan isi config tidak pernah berbeda.
- `Upsert` **tanpa** `key` berarti "jangan sentuh kredensial": `apiKey`,
  `options.apiKey`, `env[]`, `.env` yang sudah ada dibiarkan apa adanya. Hanya
  `Upsert` **dengan** `key` yang menulis ulang kredensial. Jadi mengganti nama
  atau daftar model tidak pernah menghapus API key pengguna.
- `test_connection` / `fetch_models` memakai `key` yang dikirim UI; bila `key`
  kosong dan `harness_id` + `provider_id` diisi, backend membaca key tersimpan
  di config lewat `Adapter::stored_key`. Key mentah tidak pernah dikirim balik
  ke UI, jadi UI cukup mengosongkan `key` bila `ProviderSummary.has_key` true.
- `restore_backup` menyalin ulang isi backup ke config; file yang sekarang
  di-backup lebih dulu oleh core. UI selalu meminta konfirmasi.
- Install/uninstall harness menjalankan perintah dari
  `crates/core/presets/harnesses.json` (bukan input pengguna), lewat shell
  login, dengan batas waktu 600 s. UI menampilkan perintahnya dan log
  streaming; uninstall selalu lewat konfirmasi.

---

## Preferensi aplikasi

Disimpan oleh `app/src/prefs.rs` di `$XDG_CONFIG_HOME/hakonfig/prefs` (default
`~/.config/hakonfig/prefs`), sebagai baris `kunci=nilai`:

| Kunci | Nilai | Default | Efek |
|---|---|---|---|
| `theme` | `light` \| `dark` | `light` | Palet terang/gelap (`palette.rs`) |
| `lang` | `id` \| `en` | `id` | Bahasa UI (`i18n.rs`) |
| `scale` | `0.8`–`2.0` | `1.15` | Skala tampilan (`palette::px`) |
| `harness` | id harness (berulang) | — | Harness yang pernah dipilih lewat picker |

Variabel lingkungan untuk screenshot/pengujian: `HAKONFIG_DARK=1`,
`HAKONFIG_SCALE=1.3`.

## i18n

- Teks Indonesia ditulis apa adanya di kode dan dibungkus `i18n::tr(cx, "...")`.
  `i18n.rs` memetakan teks itu ke English; teks yang belum ada di tabel tampil
  dalam Bahasa Indonesia (tidak pernah menampilkan kunci mentah).
- Bahasa Indonesia adalah default; pilihan English disimpan di `prefs`.
- Label statis wajib lewat `tr`; kalimat dinamis memakai `tr` untuk fragmen
  tetapnya (`format!("{}: {error}", tr(cx, "Gagal"))`).

## Tema & skala

- Token warna ada di `app/src/palette.rs` (`Palette::light()` / `Palette::dark()`);
  palet yang sama dipasang ke token gpui-kit lewat `palette::apply_theme`.
- Semua ukuran layar memakai `crate::palette::px` (bukan `gpui_kit::px`) supaya
  ikut skala tampilan. Halaman Pengaturan sengaja memakai `gpui_kit::px` mentah
  agar tombol skala tidak bergeser saat skala diubah.
