# Progres port GPUI Kit

Catatan kerja kronologis. **Setiap sesi kerja wajib menambah satu entri** di
bawah, termasuk yang gagal — kegagalan yang tidak dicatat akan diulang.

## Cara mencatat

1. Tambah entri baru di bagian **Log** (paling baru di atas), format:
   ```
   ### YYYY-MM-DD HH:MM · <siapa> · <ringkas>
   - Kerja: ...
   - File: ...
   - Verifikasi: `cargo build` hijau · screenshot `docs/xxx.png` · angka: ...
   - Kendala/next: ...
   ```
2. Perbarui tabel **Status** di `FEATURES.md` (ubah `[ ]` → `[~]` → `[x]`).
3. Kalau ada temuan soal GPUI Kit (API aneh, bug, jebakan), tulis di
   **Temuan** — itu yang paling mahal untuk ditemukan ulang.
4. Jangan menulis rencana panjang di sini. Rencana ada di `FEATURES.md`.

Sesi paralel menulis ke `progress/<nama>.md` masing-masing, lalu pemilik repo
menggabungkannya ke sini agar tidak ada konflik tulis.

## Cara menggabungkan hasil agent

Agent bekerja di worktree terpisah (`/tmp/gpui-<nama>`, branch `agent/<nama>`)
dan hanya boleh menyentuh `src/views/<nama>.rs` + `progress/<nama>.md`.

```sh
cd spike/gpui-kit
./merge-agent.sh add        # salin 2 file, tolak kalau agent menyentuh file lain, lalu build
# kalau hijau: tambah entri di PROGRESS.md, commit di spike/gpui-kit
```

## Status ringkas

| Area | Selesai | Total |
|---|---|---|
| Shell & navigasi | 5 | 5 |
| Providers | 7 | 9 |
| Tambah provider | 7 | 7 |
| Diff | 6 | 6 |
| Riwayat & backup | 2 | 2 |
| Halaman harness | 3 | 4 |
| Pengaturan | 5 | 5 |
| Lintas fitur | 1 | 5 |

## Verifikasi cepat

```sh
cd spike/gpui-kit
cargo build                                  # harus hijau
cargo run --release                          # jendela terbuka
./bench.sh --no-build                        # startup + RSS + ukuran binary
./window-startup.sh ./target/release/hakonfig-spike "spike gpui-kit" 3
# screenshot (butuh ImageMagick + xdotool, X11):
xdotool search --name "spike gpui-kit" | tail -1 | xargs -I{} import -window {} docs/ui-light.png
```

## Log

### 2026-11-24 15:15 · repo · logo di form tambah/edit provider
- Kerja: kartu preset di langkah 1, ringkasan provider di langkah 2, dan kartu
  Custom memakai `logos::logo` — sebelumnya hanya teks. `logos::logo` dibuat
  generik atas context view (`Deref<Target = App>`) supaya bisa dipanggil dari
  `Context<AddView>`, bukan hanya `Context<App>`.
- File: `src/views/add.rs`, `src/logos.rs`, screenshot `ui-add-*`,
  `fresh-add-*`.
- Verifikasi: `cargo build` hijau; langkah 1 menampilkan logo Groq, Gemini,
  Cerebras, DeepSeek, OpenRouter, Mistral, dst.; langkah 2 menampilkan logo
  provider yang dipilih; tema terang & gelap.

### 2026-11-24 15:00 · repo · aksi provider benar-benar menulis
- Kerja: layar Providers sekarang mengubah config lewat `api::apply_edit`
  (backup otomatis), bukan state lokal. Yang aktif: edit provider (form
  terisi, key kosong mempertahankan key lama, model terpasang terpilih),
  kelola model, jadikan/ ganti model default (picker dengan pencarian),
  toggle aktif/nonaktif, lupakan kredensial, dan hapus provider. Aksi
  destruktif memakai overlay konfirmasi; form Tambah/Edit punya tombol
  Terapkan setelah pratinjau. Setelah tulis, config dibaca ulang, versi tool
  yang sudah diprobe dipertahankan, dan hasilnya muncul sebagai toast.
- File: `src/app.rs`, `src/views/providers.rs`, `src/views/add.rs`,
  `FEATURES.md`, `PROGRESS.md`.
- Verifikasi (HOME sandbox berisi config pi): set default → 1 file ditulis,
  kartu default berubah; toggle → toast "Provider dinonaktifkan", config
  dibaca ulang; edit provider → 105 model terpilih, hapus satu model,
  pratinjau "1 file diubah", Terapkan + konfirmasi → 332 model, toast "1 file
  ditulis · 3 peringatan"; menu Hapus menampilkan overlay konfirmasi dan
  Batal tidak menulis.
- Kendala: dialog bawaan gpui-kit (`window.open_dialog`) tidak muncul karena
  aplikasi tidak dibungkus root `Root`. Menu aksi dan konfirmasi dibuat
  sebagai overlay milik `App`/`AddView`. Form edit juga butuh tinggi pasti:
  root view harus rantai `v_flex().flex_1().min_h_0()`, bukan `div().size_full()`,
  kalau tidak nav bar terdorong keluar jendela saat daftar model panjang.
- Catatan: satu percobaan klik tidak sengaja men-toggle provider di HOME asli;
  config dipulihkan dari backup `20261124-150336-252` dan diverifikasi ulang
  (pi: 5 provider, 333 model). Pengujian berikutnya memakai HOME salinan.

### 2026-11-23 23:52 · repo · logo asli harness & provider
- Kerja: monogram dua huruf diganti logo asli dari `web/assets/providers/`
  (folder yang sama dengan GUI web, di-embed lewat `rust-embed`). Sidebar,
  modal picker, header harness, dan kartu provider semuanya memakai
  `logos::logo`. Id tanpa file memakai `custom.svg` (mark OpenAI-compatible).
  Varian `-dark` (pi, hermes, ollama) dipilih otomatis di tema gelap; daftar
  id/ekstensi/varian dihitung dari isi folder, bukan tabel manual.
- File: `src/logos.rs` (baru), `src/main.rs`, `src/app.rs`,
  `src/views/providers.rs`, `src/data.rs`, `Cargo.toml`.
- Verifikasi: `cargo build` hijau; tema terang & gelap: Pi (hitam/putih), OMP
  bergradien penuh, OpenCode, Hermes, Groq, DeepSeek, custom tampil di
  sidebar/picker/kartu. Screenshot dokumentasi dibuat ulang.
- Kendala: elemen `svg()` GPUI merender alpha mask lalu mewarnai seluruh glyph
  dengan satu warna, jadi logo bergradien (OMP) jadi kotak putih. Solusi:
  rasterkan SVG lewat `cx.svg_renderer()` ke `RenderImage`, cache per
  (berkas, ukuran), lalu tampilkan dengan `img()`.

### 2026-11-23 23:26 · repo · kotak teks seragam + ikon
- Kerja: semua `Input` (cari provider, cari preset/model, API key, empat field
  provider custom) sekarang lewat `palette::text_input`: tinggi 36 px (dari
  24 px `.small()`), latar putih kartu, garis `p.line`, radius 9, teks 12,5 px,
  dan ikon kiri (Search / Asterisk / SquareTerminal / CircleUser / Globe /
  Network). Token tema `t.input` juga dibetulkan dari `p.surface` (putih, jadi
  garis input tak terlihat) menjadi `p.line`.
- File: `src/palette.rs`, `src/views/add.rs`, `src/views/providers.rs`.
- Verifikasi: `cargo build` hijau; screenshot tema terang & gelap: kotak cari
  provider/preset/model, API key, dan form custom semuanya berlatar putih
  dengan garis dan ikon; screenshot dokumentasi dibuat ulang.
- Kendala: latar input gpui-kit di tema terang memakai `theme.background`
  (kanvas krem), bukan `theme.input`, jadi hanya `t.input` tidak cukup —
  latar harus ditimpa per elemen.

### 2026-11-23 21:58 · repo · instalasi baru kosong + picker harness
- Kerja: sidebar tidak lagi menampilkan keempat adapter tanpa syarat. Yang
  tampil hanya harness yang punya config/binary atau yang pernah dipilih lewat
  tombol **Tambah harness baru** (Pi, OMP, OpenCode, Hermes). Pilihan disimpan
  di `~/.config/hakonfig-spike/harnesses` supaya bertahan setelah restart.
  Layar Providers tanpa harness menampilkan kartu kosong dengan tombol yang
  sama; memilih harness menambahkan ke sidebar lalu membuka Providers-nya.
- File: `src/state.rs` (baru), `src/data.rs`, `src/app.rs`,
  `src/views/providers.rs`, `src/main.rs`, `shot.sh`, `README.md`,
  `FEATURES.md`.
- Verifikasi: `cargo build` hijau. HOME kosong: 0 harness, sidebar kosong +
  tombol; modal 4 pilihan; pilih Pi → sidebar `1 harness`, toast "Pi
  ditambahkan", `~/.config/hakonfig-spike/harnesses` berisi `pi`; restart
  dengan HOME sama → 1 harness. HOME asli → 4 harness terdeteksi + tombol
  tambah tetap ada.
- Kendala: ikon `PackagePlus`/`X` tidak ada di bundel default gpui-kit
  (asetnya ada di katalog penuh, tapi `Assets` hanya memuat 106 ikon default),
  jadi diganti `SquareTerminal`/`Close`. Root shell harus `v_flex`, bukan
  `div`, kalau tidak baris konten tidak mengisi tinggi jendela.

### 2026-11-23 02:40 · repo · halaman Providers bisa digulir
- Laporan: di harness `pi` halaman provider tidak bisa di-scroll. Penyebabnya
  hanya grid provider yang punya `overflow_y_scroll`; header + kartu berkas
  config + kartu notice memakan seluruh tinggi, grid menyusut sampai nol, dan
  sisanya terpotong tanpa jalan untuk menggulir.
- Perbaikan: seluruh halaman (header, config, notice, filter, grid, catatan
  read-only) masuk satu wadah gulir `providers-scroll`.
- Verifikasi roda mouse: 8 klik roda bawah → 10.487 piksel berubah; 25 klik
  lagi → tidak berubah (sudah mentok, jadi tak ada konten yang terpotong); dua
  klik roda atas → 11.275 piksel berubah.

### 2026-11-23 02:10 · repo · navigasi dipisah, panel pratinjau dipin
- Keluhan wajar: menu dan daftar harness sama-sama di kiri. Sekarang **tab layar
  pindah ke bar atas** (Providers · Tambah provider · Diff · Riwayat ·
  Pengaturan, plus petunjuk singkat di kanan); **sidebar khusus harness** dengan
  header "HARNESS · n".
- Ditemukan saat verifikasi: tombol "Pratinjau diff" terasa mati karena panel
  hasilnya ikut ter-render di dalam area scroll dan berada di bawah lipatan.
  Panel sekarang dipin di bawah daftar model (`when_some` + `flex_shrink_0`),
  jadi hasil selalu kelihatan.
- Verifikasi pakai piksel (bukan mata): tab aktif bergeser sesuai klik, isi
  layar berganti 5–11 ribu piksel per klik, panel pratinjau memunculkan blok
  peringatan `#fff1e0`, sidebar tidak lagi punya baris menu (hanya 4 harness +
  footer versi).

### 2026-11-23 01:15 · repo · angka final (CPU idle, release)
- Frame pertama berisi data **236 ms**, baca 4 config **29 ms**, jendela ter-map
  **17–19 ms**, RSS **128 MB**, binary **59 MB** (46 MB strip).
- Perbandingan Tauri di mesin sama: jendela 64–84 ms, RSS 144 MB, binary 6,3 MB
  + WebKitGTK sistem. Probe versi selesai 1,7 s di background.

### 2026-11-23 01:05 · agent/add, agent/diff, agent/settings + repo · tiga layar terakhir
- Kerja: tiga agent paralel (worktree terpisah) mengisi `add.rs` (1.168 baris),
  `diff.rs` (675 baris), `settings.rs` (479 baris). Pemilik repo menggabungkan,
  membetulkan import yang salah (`EditOp`/`KeyMode`/`ProviderDraft` ada di
  `engine::model`, bukan `api`), `px(11)` → `px(11.)`, dan `.disabled(...)` yang
  tidak ada di `Stateful<Div>` → `opacity` + guard di handler.
- Verifikasi manual tiap layar (screenshot di `docs/ui-*.png`): stepper 1-2-3
  dengan 61 preset, mode key inline/env (`GROQ_API_KEY`), picker model dengan
  context window + reasoning, ringkasan pratinjau ("0 file baru, 2 file diubah"
  + warning core), diff nyata `models.json` (+13 −0) dan `settings.json` (+2 −1),
  pengaturan dengan toggle tema yang me-repaint seluruh shell.
- Kendala: build dingin di tiga worktree sekaligus menghabiskan >15 menit/orang;
  agent diff menemukan bug porting nyata (slice JS inklusif vs Rust eksklusif,
  masking yang ikut menelan `max_tokens`).

### 2026-11-23 00:45 · repo · Ctrl+K gagal, dicatat sebagai blocker
- Kerja: coba pintasan keyboard lewat `cx.on_action(TypeId, window, ...)` +
  `cx.bind_keys([KeyBinding::new("ctrl-k", ...)])`.
- Hasil: **gagal**. `Window::on_action` hanya boleh dipanggil saat fase paint;
  memanggilnya di `App::new` maupun di `render` sama-sama panic dengan
  "this method can only be called during paint".
- Keputusan: fitur dicabut (tidak ada kode mati), dicatat sebagai F36 `[!]`.
  Yang perlu dicoba berikutnya: daftarkan action lewat elemen root milik sendiri
  (`div().on_action(...)`) atau lewat `Root` gpui-kit, bukan `Context::on_action`.

### 2026-11-23 00:37 · repo · menu aksi provider + toast
- Kerja: tombol `…` per kartu provider membuka dialog berisi 6 aksi (Edit,
  Kelola model, Jadikan default, (Non)aktifkan, Lupakan kredensial, Hapus),
  masing-masing menyebut `EditOp` yang akan dipakai. Semua sengaja tidak
  mengeksekusi apa pun.
- Verifikasi: build hijau; screenshot interaksi manual (dialog tampil benar).
- Catatan: dialog gpui-kit memanggil closure-nya lebih dari sekali, jadi elemen
  harus dibangun DI DALAM closure (`Div` tidak Clone) — ini penyebab error
  pertama saat menulis menu ini.

### 2026-11-23 00:25 · repo · berkas config + notice di layar Providers
- Kerja: kartu "Berkas config" (role, path mono, badge kredensial, ada/belum,
  klik = buka folder lewat `xdg-open`/`open`/`explorer`), dan kartu temuan
  dari `api::list_notices` (amber, destructive ditandai merah).
- File: `src/views/providers.rs`, `src/data.rs`.
- Verifikasi: build hijau; `docs/ui-light.png`; uji pindah harness ke Hermes
  (v0.20.1, eksperimental, 2 berkas, auth ditandai kredensial).
- Catatan: `list_notices` membaca ulang berkas yang sama (±5 ms/harness), jadi
  digabung ke `HarnessEntry::load` alih-alih panggilan terpisah.

### 2026-11-23 00:10 · repo · startup dipangkas 3x + layar Riwayat
- Kerja: (1) `harness_version()` dipindah ke background, config dibaca sinkron
  (40–52 ms). (2) View `Riwayat` baru: daftar backup nyata dari
  `api::list_backups`, dialog konfirmasi restore (eksekusi nonaktif).
  (3) Seam view jadi `new(window, cx)` supaya view bisa membuat `InputState`.
- File: `src/app.rs`, `src/data.rs`, `src/views/history.rs`, `src/views/mod.rs`,
  `src/views/{add,diff,settings}.rs` (signature saja), `src/net.rs`.
- Verifikasi: build hijau tanpa warning; screenshot `docs/ui-history.png`,
  `docs/ui-dark.png`.
- Angka: frame pertama **307–387 ms** dengan data sudah tampil (sebelumnya
  1.178 ms dengan layar kosong "Memuat…"), probe versi selesai ±1,9 s di
  background. Catatan: run pertama setelah build bisa 1,2 s karena cache disk.
- Kendala: `Theme::update` butuh `&mut App`, jadi view tidak bisa memakainya
  lewat `cx.listener` (yang memberi `&mut Context<Self>`); handler tombol
  gpui-kit menerima `&mut App` sehingga tombol tema di view harus pakai
  closure mentah, bukan `cx.listener`.

### 2026-11-22 23:20 · repo · UI dipoles ke bahasa visual Hakonfig
- Kerja: font bundel (Plus Jakarta Sans + JetBrains Mono, `add_fonts`), palet
  hangat dari `web/styles.src.css`, kartu provider bergaya GUI web, switch
  aktif/nonaktif, dark mode, brand button.
- File: `src/main.rs`, `src/palette.rs`, `assets/fonts/*`
- Verifikasi: build hijau; `docs/ui-light.png`, `docs/ui-dark.png`.
- Temuan: `Button::primary()` mengambil token `button_primary` yang dibangun dari
  tema bawaan, bukan `ThemeColor` yang ditimpa — hasilnya hitam, bukan maroon.
  Solusi sementara: `palette::brand_button()`.

### 2026-11-24 08:25 · repo · title window tanpa "spike"
- Masukan: title window masih "Hakonfig — spike gpui-kit".
- Kerja: `WindowOptions.title` jadi `"Hakonfig"`. Log `[spike] ...` di stderr
  sengaja dibiarkan: itu output developer (metrik startup), bukan UI.
- Verifikasi: `xdotool getwindowname` → `Hakonfig`.

### 2026-11-24 08:10 · repo · halaman depan repo disegarkan
- Permintaan: cek halaman landing (README repo) dan perbarui dari perubahan ini,
  termasuk screenshot.
- Kerja: `docs/screenshots/` diganti total dengan UI native — `home` (onboarding),
  `add`, `providers`, `history`, `settings`, `dark`. README: tabel langkah jadi
  enam gambar, langkah "tambah provider" disamakan dengan UI nyata (kartu AKSI,
  gear untuk Pengaturan), Stack menyebut dua front end (GPUI Kit + Tauri),
  seksi baru "What 1.0.0 adds", pohon repo menyebut `spike/gpui-kit/`, dan
  Development menjelaskan cara menjalankan UI native.
- `shot.sh` sekarang ikut menyalin hasil ke `docs/screenshots/` dengan nama
  stabil, jadi README bisa diperbarui tanpa langkah manual. Blok salin itu
  ditempatkan sebagai fungsi `publish` karena dua jalur sebelumnya `exit 0`
  lebih dulu (sempat tidak menyalin apa pun untuk mode gelap & fresh).
- Verifikasi: `bash -n shot.sh`, enam berkas ada di `docs/screenshots/`.

### 2026-11-24 07:30 · repo · i18n penuh ID/EN + versi 1.0.0
- Permintaan: lanjutkan terjemahan semua teks hardcoded, lalu buka PR ke master
  karena rilis ini naik dari 0.7.5 ke 1.0.0.
- i18n: modul baru `src/i18n.rs` — bahasa disimpan sebagai global GPUI
  (`UiLang`), `init(cx)` wajib dipanggil di `main` sebelum render (kalau tidak,
  `read_global` panik: "no state of type UiLang exists" — sempat terjadi).
  Terjemahan memakai teks Indonesia sebagai kunci (`tr(cx, "Tambah provider")`),
  jadi label baru yang belum diterjemahkan tetap tampil wajar, bukan key mentah.
- Cakupan: ±100 label di shell (`app.rs`), Providers, Tambah/Edit provider,
  Riwayat, dan Pengaturan. Label internal (id elemen, `Nav::label`) tetap
  Indonesia; tampilan memakai `label_in(cx)`/`tr`.
- Versi: `node scripts/version.mjs bump 1.0.0` (package.json, src-tauri
  Cargo.toml + core + cli, tauri.conf.json, web/version.js, Cargo.lock),
  `VERSION` di spike = 1.0.0, dan entri `[1.0.0]` di CHANGELOG.md.
- Verifikasi: build hijau, nol warning. Ganti bahasa ke English mengubah pita
  teks di sidebar (662 px), kartu AKSI (585 px), dan chip filter (223 px);
  halaman Pengaturan berubah 1697 px.

### 2026-11-24 06:00 · repo · kartu Tentang: jarak & teks
- Masukan: isi kartu Tentang mepet, dan baris "spike GPUI Kit · read-only"
  harus dihapus.
- Kerja: teks itu diganti tagline "Penyiapan provider AI untuk harness lokal".
  Isi kartu dibungkus satu kolom `gap(14)` (sebelumnya menumpuk dengan gap
  kartu 10 dan tanpa jarak antar blok), deskripsi 13 px / line-height 1.6,
  kotak privasi padding 14 + gap 10 dengan teks 12.5 / 1.6, pemisah garis
  sebelum baris Kode sumber, dan link repo jadi tombol setinggi 30 px dengan
  panah ↗.
- Verifikasi: build hijau, nol warning; jarak antar blok terukur 11–36 px
  (sebelumnya berhimpitan), `grep "spike GPUI Kit"` = 0.

### 2026-11-24 05:35 · repo · logo asli, tombol refresh ikon, sync = ganti
- Masukan: (a) huruf "H" di badge adalah buatan sendiri — pakai logo asli;
  (b) tombol "Refresh" ganti ikon; (c) saat sync model, daftar model lokal
  harus **dihapus dulu** lalu diisi hasil baru, bukan di-append.
- Logo: `logos::mark()` merasterkan `web/assets/brand/mark.svg` (H dua balok +
  palang, kenop maroon kanan-bawah). SVG aslinya memakai `currentColor` dan
  CSS var yang tidak dikenal renderer GPUI, jadi warna ditulis eksplisit per
  tema (ink `#26211b` / `#f6f1eb`, kenop `#9b3a4d` / `#dca3ac`) lalu
  dirasterkan — kenop tetap maroon, bukan ikut satu warna. Badge di topbar dan
  kartu Tentang jadi tile netral + mark (aturan brand: mark tidak diwarnai ulang).
- Refresh: `Button::new("refresh").label("Refresh")` → tombol ikon 32 px
  `IconName::RotateCw`.
- Sync model: sebelum request, `synced`/`edit_models`/`selected_models`
  dikosongkan; setelah sukses diisi hasil sync saja (pilihan = semua model
  baru). Sebelumnya daftar lokal (model config lama + katalog preset) bisa
  menempel di belakang hasil sync. Kalau sync gagal, daftar lama dipulihkan
  supaya pengguna tidak kehilangan konteks.
- File: `src/logos.rs`, `src/app.rs`, `src/views/settings.rs`,
  `src/views/providers.rs`, `src/views/add.rs`.
- Verifikasi: build hijau, nol warning. Tangkapan layar topbar: tile `#f3eee7`,
  ink 117 px, kenop maroon 18 px (mark asli, bukan huruf). Ikon refresh
  terdeteksi di header harness (x 1145–1160). Mark di kartu Tentang: ink 157 px,
  kenop 28 px.

### 2026-11-24 05:00 · repo · identitas aplikasi: topbar, Tentang, versi, slogan
- Masukan: hapus "spike · gpui-kit" di topbar; kartu Tentang harus menjelaskan
  aplikasi ini apa + link repo + pernyataan bahwa API key tidak dibaca/dikirim
  ke mana pun (semua lokal); versi di kiri bawah disamakan dengan versi rilis;
  slogan "config manager · backup otomatis" diganti slogan Hakonfig.
- Kerja: topbar kini hanya logo + "Hakonfig". `main.rs` dapat `VERSION = "0.7.5"`
  (sama dengan `package.json`, `src-tauri/Cargo.toml`, dan `CHANGELOG.md`) dan
  `REPO`, dipakai bersama topbar/kartu Tentang supaya tidak ada nomor versi
  yang berbeda-beda. Kartu Tentang: paragraf "apa ini", kotak **PRIVASI**
  (key tidak dibaca & tidak dikirim; semua data lokal, tanpa server/telemetri),
  dan baris Kode sumber yang bisa diklik (membuka browser via `xdg-open`).
  Kaki sidebar: "Hakonfig" + `v0.7.5` + slogan
  "Set up the AI Provider your harness doesn't ship with".
- File: `src/main.rs`, `src/app.rs`, `src/views/settings.rs`, `src/views/providers.rs`.
- Verifikasi: build hijau, nol warning. Topbar hanya 2 potongan teks (logo 23-56,
  "Hakonfig" 72-147). Kotak privasi terdeteksi di tema terang (0xe7f6ee,
  y 520-698). Footer sidebar 4 pita: nama, versi, slogan 2 baris.
- Catatan: `CARGO_PKG_VERSION` spike (0.1.0) sengaja tidak dipakai lagi di UI —
  itu versi crate spike, bukan versi produk, dan bikin bingung.

### 2026-11-24 04:35 · fix · kartu BERKAS CONFIG kosong di OMP
- Laporan: di OMP tidak ada berkas config sama sekali setelah penyaringan
  baris `models` (commit sebelumnya).
- Sebab: role berbeda tiap adapter. OMP hanya punya `models` + `settings`
  (provider-nya di `settings.json`), jadi menyaring `models` **dan** `settings`
  menghabiskan isi kartu. Pi: models/auth/settings, OpenCode: config/auth,
  Hermes: config/env.
- Perbaikan: saring **hanya** `models`. Komentar di kode menjelaskan alasannya
  supaya jebakan ini tidak terulang.
- Verifikasi (klik tiap harness di sidebar, ukur pita teks): pi 2 baris,
  omp 1, opencode 2, hermes 2 — tidak ada yang kosong. Build hijau, nol warning.

### 2026-11-24 04:10 · repo · rapikan teks yang dianggap sampah
- Masukan pengguna: (a) teks "buka folder" di tiap baris berkas config —
  toh barisnya bisa diklik; (b) hint "preset → key → model → diff" di bawah
  "Tambah provider" terasa aneh; (c) "3 ms baca config · versi 244 ms" tidak
  penting; (d) baris `models` di kartu BERKAS CONFIG mubazir karena model sudah
  tampil di kartu provider.
- Kerja: teks "buka folder" dan hint header kartu dihapus (diganti chevron `›`
  sebagai petunjuk halus), timing dihapus dari header harness, dan kartu berkas
  config menyaring role `models` + `settings` — yang tampil hanya `config`,
  `auth`, dan `env`, yaitu berkas tempat provider dan kredensial benar-benar
  berada. Hint aksi jadi "provider baru untuk harness ini" dan "kembalikan
  config ke versi sebelumnya".
- File: `src/views/providers.rs`, `docs/*.png`, `docs/fresh-install/*.png`.
- Verifikasi: build hijau, nol warning; pita teks kartu berkas config tinggal
  dua baris (sebelumnya empat) dan baris timing hilang dari header.

### 2026-11-24 03:00 · repo · revamp tampilan (branch spike/revamp-ui)
- Permintaan: (1) easy to use, (2) pemilihan font tidak kaku, (3) isi ruang
  sesuai konsep desain, jangan banyak ruang kosong. Semua di branch baru.
- Branch: `spike/revamp-ui` (dari `spike/gpui-kit`), sudah di-push.
- Tipografi: sebelum revamp hampir semua teks menumpuk di 9.5–13.5 px
  (hasil hitung: 14 ukuran berbeda di 5 file), sehingga layar terbaca datar.
  Sekarang ada `palette::type_scale` dengan lima tingkat — TITLE 22, HEADING 15,
  BODY 13.5, SUB 11.5, CAP 10.5 — dan `line_height(relative(1.2..1.5))` supaya
  baris tidak rapat. Semua ukuran lama dipetakan ke tingkat yang benar.
- Palet: kanvas krem lebih pekat (0xf3eee7) supaya kartu putih jelas-bedanya,
  brand maroon sedikit lebih hidup (0x9b3a4d). Kartu统一的: padding 16,
  radius 14, `shadow_sm` (sebelumnya 10–14 / 12 / shadow_2xs).
- Ruang kosong: area konten dibatasi 1180 px + `mx_auto`, padding 24/20.
  Sidebar yang tadinya **87% kosong** kini punya panel RINGKASAN (provider,
  key, model, nama file config) → kosong turun ke 56%. Area konten 23%.
- Tombol: tinggi 34 px (dari ±26), radius 9, teks 13.5 SEMIBOLD. Input 38 px.
  Stepper form dapat nomor langkah berbentuk lingkaran.
- Kartu provider: model yang tampil 2 → 3 baris penuh + "+N model lain", dan
  kartu jadi 300 px (dari 276) supaya isinya tidak terpotong.
- Overlay (picker, model picker, aksi, konfirmasi) ikut diseragamkan: radius 16,
  padding 18, baris lebih tinggi.
- Verifikasi: build hijau, **nol warning**. Tiap layar diuji lewat delta piksel
  (bukan tebakan): Tambah 8622 px, Riwayat 8720, Pengaturan 6070, dan
  add-1 vs add-2 = 11.849 (berbeda nyata, bukan layar yang sama).
- Temuan penting (waktu debugging): `xdotool search --name` mengembalikan
  banyak window sia-sia sehingga screenshot sering diambil dari jendela yang
  salah (1920×1012 vs 1200×820) dan klik mendarat di tempat kosong. Fix:
  `shot.sh` sekarang memakai `xdotool search --pid $(pgrep -x hakonfig-spike)`
  dan **mencari posisi tombol dari tangkapan layar** (warna brand_soft untuk
  ikon AKSI), bukan koordinat mati — tahan perubahan tata letak.
- `shot.sh` ditulis ulang: `--fresh`, `--dark`, dan finding koordinat dinamis.
- Sidebar、语言: panel RINGKASAN ditambah daftar "Perlu key" (provider tanpa
  key) — ruang kosong sidebar turun **87% → 49%**. Sisa ruang kosong di konten
  (23%) murni jarak antar kartu (gap 14), bukan area tak terpakai: kartu
  provider memakai lebar penuh sampai x=1171 dari 1200.
- Bug `shot.sh` yang ditemukan: mode gelap menimpa `ui-light.png` (nama file
  ditulis mati) dan `xdotool search --name` mengambil jendela yang salah.
  Sekarang: `--pid` + nama file per mode.

### 2026-11-24 01:20 · repo · pil skala 115/130/150 tidak bisa diklik (selesai)
- Laporan (dari pengguna): setelah catatan skala dihapus, pil 115/130/150 tidak
  bisa diklik.
- Diagnosis (bukan tebakan; tiap langkah diukur): handler `on_click` **dipanggil**
  untuk semua pil kalau halaman baru dibuka (`eprintln` sementara membuktikan
  `0.9 / 1.0 / 1.15 / 1.3 / 1.5` semuanya masuk). Yang salah adalah **posisi**:
  seluruh baris pil ikut membesar bersama skala, jadi setelah skala berubah
  tombolnya bergeser (baris pil y=279 @100% → 293 @115% → 305 @130% → 323 @150%)
  dan klik berikutnya mendarat di ruang kosong. Uji klik berantai tanpa mengukur
  ulang posisi: hanya klik pertama yang kena.
- Perbaikan: halaman **Pengaturan memakai ukuran mentah** (`fn px` lokal =
  `gpui_kit::px`, tanpa pengali skala). Panel kontrol skala tidak boleh ikut
  membesar — kalau ikut, tombolnya berpindah tangan di tengah interaksi.
  Halaman lain tetap memakai `palette::px`. Pil skala juga diberi lebar tetap.
- Verifikasi: click berantai ala manusia (deteksi posisi dari tangkapan layar
  tiap langkah) `115 → 130 → 150 → 130 → 115 → 100`, keenamnya masuk. Build
  hijau, nol warning. Tidak ada `eprintln` yang tertinggal.
- Pelajaran: kalau sebuah kontrol mengubah skala, kontrol itu sendiri harus
  dikecualikan dari skala. Ini akan muncul lagi kalau nanti ada pemilih bahasa
  yang mengubah ukuran font.

### 2026-11-24 00:40 · repo · kartu Tampilan tanpa catatan skala
- Masalah (dari pengguna): tulisan "115% · berlaku untuk teks, jarak, dan ikon"
  dan garis pemisah di atasnya dianggap sampah visual.
- Kerja: baris catatan skala dan `div().h(px(1.)).w_full().bg(p.line)` di kartu
  Tampilan dihapus; label "Skala tampilan" tetap, langsung diikuti pil
  90/100/115/130/150%. Field `scale_note` ikut dibuang dari `L`.
- File: `src/views/settings.rs`, `docs/ui-settings*.png`.
- Verifikasi: build hijau, nol warning; pita teks kartu Tampilan tinggal
  judul (229–236), pil tema (257–269), label skala (287–296), pil skala
  (322–331) — baris catatan dan garis pemisah hilang dari tangkapan layar.

### 2026-11-23 23:55 · repo · skala tampilan (teks terasa kecil)
- Masalah (dari pengguna): teks kecil, apalagi kalau dipasang di layar besar.
  UI native tidak punya zoom CSS, dan 571 ukuran di spike ditulis `px(...)`.
- Kerja: `palette::px` jadi pembungkus `gpui_kit::px` yang mengalikan skala
  global (`AtomicU32`, bawaan **1.15**, batas 0.8–2.0). Modul lain cukup
  menambah `use crate::palette::px;` — import eksplisit menimpa `px` dari
  prelude, jadi 571 titik ukuran ikut membesar tanpa disentuh satu per satu.
  Pengaturan dapat pilihan 90/100/115/130/150% (pakai `cx.refresh_windows()`),
  dan `SPIKE_SCALE` untuk uji tanpa klik.
- File: `src/palette.rs`, `src/views/settings.rs`, `src/main.rs`, 5 modul lain
  (satu baris import), `shot.sh`, `README.md`, `FEATURES.md`, `docs/*.png`,
  `docs/fresh-install/*.png`.
- Verifikasi: build hijau tanpa warning. Baris sidebar 20 px → 24 px → 32 px
  pada skala 0.90 → 1.15 (ukur piksel); klik pil 90% langsung mengubah ukuran.
  Catatan: pil hanya bisa diklik sekali per posisi karena barisnya ikut mengecil
  — itu perilaku benar, bukan bug.
- Rebase: remote `spike/gpui-kit` ternyata sudah maju 17 commit (layar Diff
  dilebur ke form Tambah, top bar tanpa statistik, Pengaturan diringkas).
  Commit skala di-rebase ke atasnya; konflik hanya di `settings.rs` (baris
  skala disisipkan ke kartu Tampilan versi baru) dan `views/diff.rs` (dihapus).
  Koordinat `shot.sh` diukur ulang untuk tata letak baru: gear 1160 28,
  AKSI Tambah 400 403, AKSI Riwayat 800 403, kembali 346 90.
- Temuan: dengan HOME kosong `list_harnesses` mengembalikan 0 entri, jadi
  instalasi baru menampilkan kartu "Belum ada harness" + tombol
  "Tambah harness baru" → picker 4 tool → layar harness. Screenshot fresh
  karena itu: providers, picker, harness, settings (+ `-dark`).

### 2026-11-23 09:10 · repo · navigasi pindah ke kotak provider + ikon cog
- Masalah (dari pengguna): dua daftar navigasi di kiri (layar + harness) membingungkan,
  dan tombol "+ Tambah provider" / "Tema gelap" memakan ruang top bar.
- Kerja: tab layar dihapus dari top bar. Top bar kini hanya brand, statistik, dan ikon
  gear (`IconName::Settings`) yang membuka Pengaturan. Sidebar tinggal daftar harness.
  Layar Tambah/Diff/Riwayat dibuka dari kotak **AKSI** di layar Providers; setiap
  layar lain punya tombol `‹ Providers` di kiri atas (`App::back_bar`).
- Seam baru: `SPIKE_DARK=1` memulai aplikasi dalam tema gelap (dipakai skrip
  screenshot, bukan perilaku normal).
- File: `src/app.rs`, `src/views/providers.rs`, `src/main.rs`, `src/palette.rs`,
  `shot.sh`, `README.md`, `FEATURES.md`, `docs/*.png`, `docs/fresh-install/*.png`.
- Verifikasi: `cargo build -j 6` hijau tanpa warning aplikasi. Klik terverifikasi
  lewat delta piksel (bukan tebakan): cog → Pengaturan 4475 px, AKSI baris 1/2/3 →
  4451/4394/4798 px, `‹ Providers` mengembalikan layar ke delta **0**.
  Instalasi baru: `HOME=$(mktemp -d)` → 4 harness "belum terpasang", 0 provider,
  0 model, config siap 188 ms, frame pertama 188 ms.
- Temuan ikon: `gpui_kit::assets::Assets` hanya memuat ikon di
  `default-icons.txt`, bukan 1.830 berkas di paketnya. `cog`, `file-diff`, dan
  `clock` **tidak** ada di daftar itu sehingga svg-nya kosong tanpa error. Ikon
  yang dipakai harus dari daftar tersebut: `settings` (gear), `file-text`,
  `undo`, `plus`, `arrow-left`.
- Catatan: langkah ke-4 form Tambah tidak lagi diambil sebagai screenshot terpisah
  (delta hanya 634 px — tombol sama, layar tidak berpindah); dokumentasi memakai 3
  langkah sampai pratinjau.

### 2026-11-22 23:55 · repo · spike dipecah jadi modul
- Kerja: `src/{app,data,palette}.rs` + `src/views/{providers,add,diff,settings}.rs`.
  Placeholder untuk tiga layar disiapkan supaya bisa dikerjakan paralel.
- File: lihat `src/`.
- Verifikasi: build hijau; screenshot ulang `docs/ui-light.png`.

### 2026-11-22 22:30 · repo · spike pertama (layar Providers)
- Kerja: 596 baris Rust, data langsung dari `hakonfig_core::api`, load di
  `cx.background_spawn`, metrik startup dicetak ke stderr.
- Verifikasi: jendela 110 ms, frame pertama 167 ms, RSS 119 MB, binary 54 MB.
- Temuan: `h_flex()` = row + `items_center`; butuh `items_stretch()` untuk layout
  penuh. gpui-kit menuntut Rust ≥ 1.95 (`std::hint::cold_path`). Linux butuh
  `libxkbcommon-x11` (dev) untuk link; `build.rs` menyediakan taut lokal.
