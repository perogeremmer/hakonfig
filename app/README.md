# Hakonfig desktop (GPUI Kit)

UI native Hakonfig untuk Rust, dibangun di atas **GPUI Kit** (`gpui-kit 0.10`,
`gpui-pre 0.3`). Tidak ada webview, tidak ada IPC, tidak ada DTO serde antara
engine dan UI: semua data dibaca dan ditulis lewat `hakonfig_core::api` yang
sama dengan `hakonfig-cli`.

| | |
|---|---|
| ![Providers](docs/ui-light.png) | ![Tema gelap](docs/ui-dark.png) |
| ![Tambah 1](docs/ui-add-1.png) | ![Tambah 2](docs/ui-add-2.png) |
| ![Tambah 3](docs/ui-add-3.png) | ![Pratinjau diff](docs/ui-add-3.png) |
| ![Aksi provider](docs/ui-actions.png) | ![Edit provider](docs/ui-edit.png) |
| ![Riwayat](docs/ui-history.png) | ![Pengaturan](docs/ui-settings.png) |

Tangkapan layar instalasi baru (`HOME` kosong) ada di `../docs/fresh-install/`:
`fresh-providers.png`, `fresh-picker.png`, `fresh-harness.png`,
`fresh-settings.png` plus versi `-dark`. Dibuat ulang dengan
`./shot.sh --fresh` (tambah `--dark`).

## Jalankan

```sh
cargo run -p hakonfig     # dari root repo; butuh Rust 1.100.1 (rust-toolchain.toml)

./bench.sh                # ukuran binary, dependency sistem, startup, RSS
```

Linux: `libxcb`, `libxkbcommon`, `libxkbcommon-x11` (dev). `build.rs` menyediakan
taut lokal kalau paket dev `libxkbcommon-x11` belum terpasang.

Variabel lingkungan untuk pengujian/screenshot:

- `HAKONFIG_DARK=1` — mulai dalam tema gelap.
- `HAKONFIG_SCALE=1.3` — paksa skala tampilan (0.8–2.0).

Preferensi (tema, bahasa, skala, daftar harness yang pernah dipilih) disimpan
di `$XDG_CONFIG_HOME/hakonfig/prefs` (default `~/.config/hakonfig/prefs`).

## Struktur

```
src/main.rs      bootstrap: font, tema, jendela
src/app.rs       state + shell (top bar, sidebar, overlay, toast)
src/data.rs      pembacaan harness lewat hakonfig_core::api
src/package.rs   install/uninstall harness lewat package manager (log streaming)
src/prefs.rs     preferensi pengguna
src/net.rs       pembungkus tes koneksi (reqwest butuh reaktor tokio)
src/palette.rs   token warna, tema gpui-kit, skala tampilan
src/i18n.rs      terjemahan ID/EN
src/logos.rs     logo provider + mark Hakonfig (raster SVG)
src/views/       satu file per layar
assets/fonts/    Plus Jakarta Sans + JetBrains Mono (dibundel, OFL)
assets/providers logo provider (dibundel via rust-embed)
```

## Temuan GPUI Kit yang mahal kalau ditemukan ulang

- Butuh **Rust ≥ 1.96**: `gpui-pre 0.3.12` memakai `std::hint::cold_path` (1.95)
  dan `Option::map_or_default` di crate macOS (stabil 1.96); crate-nya tidak
  mendeklarasikan `rust-version`, jadi compiler lama gagal dengan pesan samar.
- `h_flex()` = row **+ items_center**; butuh `items_stretch()` untuk layout penuh.
- `Button::primary()` memakai token `button_primary` dari tema bawaan, bukan
  `ThemeColor` yang kita timpa → warnanya salah. Solusi: `palette::brand_button`.
- Closure dialog dipanggil berulang dan `Div` tidak `Clone` → bangun elemen di
  dalam closure.
- `Theme::update` butuh `&mut App`, sedangkan `cx.listener` hanya memberi
  `&mut Context<Self>`; handler tombol gpui-kit menerima `&mut App`, jadi tombol
  tema memakai closure mentah.
- Konstruktor view harus menerima `&mut Window` kalau ingin `InputState`.
- `gpui_kit::assets::Assets` hanya memuat ikon yang terdaftar di
  `default-icons.txt`; ikon di luar daftar tampil kosong tanpa error.
