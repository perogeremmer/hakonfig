<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/lockup-dark.png">
    <img src="docs/brand/lockup-light.png" alt="Hakonfig" width="420">
  </picture>
</p>

<p align="center">
  <strong>Your simple way to manage providers</strong><br>
  A free, open-source desktop app that writes the provider config for your AI coding tools.
</p>

<p align="center">
  <a href="https://github.com/perogeremmer/hakonfig/releases/latest">Download</a> ·
  <a href="#get-started">Get started</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#development">Build from source</a> ·
  <a href="LICENSE">MIT license</a>
</p>

---

## Get started

### 1. Install Hakonfig

Grab the latest build from the [releases page](https://github.com/perogeremmer/hakonfig/releases/latest):

| Platform | File | Install |
|---|---|---|
| **Windows 10/11** | `Hakonfig_<version>_x64.zip` | Unzip and run `hakonfig.exe`. SmartScreen may warn because the build is unsigned: choose **More info → Run anyway**. |
| **macOS** (Apple Silicon + Intel) | `Hakonfig_<version>_universal.dmg` | Open the DMG, drag Hakonfig to Applications. First launch: right click the app, then **Open**. |
| **Linux** (Debian/Ubuntu) | `Hakonfig_<version>_amd64.deb` | `sudo apt install ./Hakonfig_<version>_amd64.deb` |

No account, no telemetry, no server. The app works completely offline; it only talks to a
provider endpoint when you press **Test connection** or **Sync models**.

### 2. Let the first-run scan finish

On the first launch Hakonfig walks through your machine and shows which tools are already
installed, together with how many providers and models each one has. Nothing is written
during this scan.

### 3. Add a provider in three steps

1. Pick a tool in the left sidebar (for example **Pi**).
2. In the **Actions** card, choose **Add provider**, then pick a provider preset.
3. Paste your API key, let the app fetch models, choose the ones you want, review the
   diff, then **Apply changes**.

Hakonfig writes the files, keeps a backup of the previous version, and shows the result
in the tool's provider list. To undo, open **History** and restore a backup. The gear in
the top-right corner opens **Settings**: theme, display scale, language, and About.

| Step | What it looks like |
|---|---|
| Choose your tool | ![Choose a harness](docs/screenshots/home.png) |
| Add a provider | ![Add a provider](docs/screenshots/add.png) |
| Manage providers | ![Providers](docs/screenshots/providers.png) |
| Undo from a backup | ![History](docs/screenshots/history.png) |
| Theme, scale, language | ![Settings](docs/screenshots/settings.png) |
| Dark theme | ![Dark theme](docs/screenshots/dark.png) |

## What 1.1.0 changes

- **Native UI.** Hakonfig is a single Rust binary rendered through GPUI Kit: providers,
  add/edit provider, diff preview, history, and settings. There is no webview, no IPC
  layer, no serde DTOs between the engine and the UI, and no GTK3 / WebKitGTK dependency.
  The core crate is used unchanged.
- **Restore backups and fix findings for real** from the UI: restore with confirmation,
  one-click notice fixes, and install/uninstall harnesses with a streamed package log.
- **Display scale built in.** 90/100/115/130/150%, applied to text, spacing and icons at
  once, and remembered between launches together with theme and language in
  `~/.config/hakonfig/prefs`.
- **Bahasa Indonesia and English everywhere**, switchable in Settings.
- **Privacy stated in the app.** The About card explains that Hakonfig never reads the
  contents of your API key and never sends it anywhere: everything stays local.

## What it does

You have a free API key (Groq, Gemini, Cerebras, and so on) and no idea where it goes:
which file, which key, and why the key sometimes lives in a different file than the model
catalog. Hakonfig does it for you: pick your tool, pick a provider, paste the key, review
the diff, write it.

Hakonfig is **not** a proxy or a gateway, and it never stores your keys in its own place.
It only writes to the files your tools already read.

- **Stack:** Rust engine (`crates/core`) with a **native desktop UI** on GPUI Kit
  (`app/`) and a CLI (`crates/cli`). Nothing talks to a server, and the engine has no
  UI dependency.
- **UI:** Plus Jakarta Sans bundled locally, light and dark themes, English + Bahasa Indonesia
  across every screen, display scale 90-150% (115% default) that also survives HiDPI
- **CLI:** `hakonfig-cli`, the same engine without a GUI, for servers and scripts
- **Tests:** 241 offline Rust tests (core 137, CLI 96, desktop 8), no network required
- **License:** [MIT](LICENSE), free to use, modify, and redistribute

### Open source

Hakonfig is open source under the [MIT License](LICENSE). You can use it commercially, fork
it, embed it, change it, and ship it, as long as the copyright notice and permission notice
are kept. There is no paid tier and no telemetry: the app runs entirely on your machine.

Issues and pull requests are welcome. See [Contributing](#contributing).

---

## Contents

- [Get started](#get-started)
- [What it does](#what-it-does)
- [Features](#features)
- [CLI](#cli)
- [Supported tools](#supported-tools)
- [Providers and logos](#providers-and-logos)
- [Requirements](#requirements)
- [Development](#development)
- [Security model](#security-model)
- [Known limitations](#known-limitations)
- [Troubleshooting](#troubleshooting)
- [Contributing](#contributing)
- [License](#license)

---

## Features

- **Three-step provider setup:** pick a provider card with its real logo, paste the API key,
  hit **Test & find models**, tick the models you want. Base URL, API type, and the model
  list are filled in for you; unticked models are never written.
- **61 built-in provider presets**, from Groq and OpenRouter to Anthropic, Cohere, Chutes,
  Venice, SiliconFlow, BytePlus, Tencent Hunyuan, Volcengine Ark and more, plus **Custom**
  for any OpenAI-compatible endpoint. Each preset ships with a local logo, and the search
  box filters by name as well as id.
- **Custom providers get a neutral mark.** Anything not in the catalog uses the
  OpenAI-compatible logo instead of a two-letter monogram.
- **Registered providers only ask for the key.** For providers that come from the catalog,
  the edit form hides Base URL, API type, id, and display name, because the endpoint is
  already known. Custom providers keep the full form.
- **Environment mode names the variable after the provider.** Choosing "use an environment
  variable" shows exactly the name that gets written and read, e.g. `COMMANDCODE_API_KEY`
  for `commandcode`. The UI and the backend share one rule (`<PROVIDER_ID>_API_KEY`).
- **Light and dark theme**, with locally bundled fonts so it looks identical offline.
- **Bilingual UI:** Bahasa Indonesia by default, English in Settings, switching instantly (saved across launches).
- **Tool versions on the tile** (e.g. `v1.5.0`), detected from `<bin> --version`.
- **Install/uninstall tools** with a progress bar and streamed log, after confirming the
  exact command.
- **Tool catalog** for tools that are not installed yet (Claude Code, Codex CLI, Gemini CLI,
  Aider, Crush, Qwen Code, OpenHands, DeepSeek Harness) with an **Install** button that runs the
  official command.
- **Web apps** (tools that only exist in a browser) can be listed with an **Open** button and a
  short install-as-app guide. No entry uses this yet, so the section stays hidden.
- **Detects config paths** and shows them, with a button to open the folder.
- **Reads the current config** as a list: provider, base URL, API type, key status (masked),
  model count.
- **Diff preview before writing.** Nothing is written silently.
- **Disable is not delete.** On Oh My Pi/OpenCode the provider is added to the tool's own
  disable list; on Pi/Hermes the entry is commented out in the file
  (`// hakonfig:disabled groq`). Data disappears only when you press **Delete**.
- **Automatic backup** on every write, kept at 5 per tool, plus a **restore** panel.
- **Connection test** against the provider endpoint (key validity, latency, sample models).
- **Change the default model** per tool with a searchable list that spans all providers.
- **Safe writes:** merge (unknown fields preserved), atomic write (`tmp` + `rename`),
  `0600` permissions for files that hold credentials.
- **Visible after writing, not invisible after a refresh.** A write is not done if the
  harness still refuses to show it, so Hakonfig also fixes the things that hide it: it
  widens a saved pi model scope (`provider/*` → `provider/**`, other patterns untouched,
  never inventing a scope where there was none) and lifts the provider out of the Oh My
  Pi/OpenCode disable list. Those edits show up in the preview as a normal diff and are
  covered by the same backup.
- **Secrets masked** everywhere in the preview (API keys, tokens, passwords).

---

## CLI

The engine ships as a standalone binary, `hakonfig-cli`, for servers, scripts,
and anyone who prefers a terminal. It calls the exact same `hakonfig_core::api`
as the desktop app, so writes, backups, and redaction behave identically.

### Install

macOS and Linux (bash/zsh):

```bash
curl -fsSL https://raw.githubusercontent.com/perogeremmer/hakonfig/master/scripts/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/perogeremmer/hakonfig/master/scripts/install.ps1 | iex
```

Also available as:

| Channel | Command |
|---|---|
| Homebrew (macOS/Linux) | `brew install perogeremmer/tap/hakonfig-cli` |
| npm | `npm i -g hakonfig` (or one-off: `bunx hakonfig-cli list`) |
| crates.io | `cargo install hakonfig-cli` |

The npm package is a single install containing the binaries for all three
platforms plus a shim, so the same command works on macOS, Linux, and Windows.

Installs go to `~/.local/bin` (override with `HAKONFIG_INSTALL_DIR`); binaries
are checksum-verified against the release's `SHA256SUMS` before anything is
written. The script follows the latest **published** release, not drafts.

### Usage

```bash
hakonfig-cli list                           # what is installed, with versions
hakonfig-cli show pi                        # current providers of one tool
hakonfig-cli providers                      # providers installed here, per harness
hakonfig-cli catalog --search groq          # provider presets this build supports
hakonfig-cli default                        # default provider + model of each harness
hakonfig-cli targets                        # other users' homes that have a harness (ADE/VPS)
hakonfig-cli --home /var/lib/openbot providers   # manage an agent's own home
hakonfig-cli --target openbot providers     # same, by username
hakonfig-cli --as-user openbot providers    # same, switching user via sudo so files stay owned by openbot
hakonfig-cli add --harness pi --provider groq --key-stdin
hakonfig-cli add --harness pi --name "My GW" --base-url https://api.example.com/v1 --key-stdin --sync
hakonfig-cli set key --harness pi --provider groq           # rotate the key only
hakonfig-cli set models --harness pi --provider groq --sync  # sync pakai key tersimpan
hakonfig-cli set default --harness pi --provider groq --model llama-3.3-70b
hakonfig-cli remove provider --harness pi --provider groq
hakonfig-cli doctor                         # config the harness will not show
hakonfig-cli doctor --fix                   # repair what can be repaired automatically
hakonfig-cli doctor --online                # also check the remote model catalogs
hakonfig-cli add --harness pi --provider groq --default-model a
```

Rules it holds since day one:

- Default output is English; `--lang id` or `HAKONFIG_LANG=id` for Bahasa Indonesia.
- Any flag or `--json` means fully non-interactive: it never prompts (safe for scripts and servers).
- In a terminal without flags, `add` runs as a wizard, including a
  **Custom endpoint (OpenAI-compatible)** entry.
- A custom endpoint does not need `--provider`: the id is derived from `--name`
  (lowercase, spaces become `-`); if that id is already used, a 5-character
  random lowercase alphanumeric suffix is appended instead of rejecting it.
- An explicit `--test` that fails aborts with a non-zero exit code and writes nothing.
- Read-only commands (`list`, `show`, `providers`, `paths`, `doctor`) never touch files
  unless `doctor --fix` is passed, and `doctor` only uses the network with `--online`.
- Reconciliations happen inside the write, so they appear in the preview and the backup
  instead of being applied behind your back.

Every command accepts `--json` for stable, scriptable output. The command
reference and the JSON schemas live in [docs/CLI.md](docs/CLI.md).

---

## Supported tools

| Tool | Status | Files managed |
|---|---|---|
| **Pi** | stable | `~/.pi/agent/models.json` (JSONC) + `auth.json` + `settings.json`¹ |
| **Oh My Pi** | stable | `~/.omp/agent/models.yml` + `config.yml`¹ |
| **OpenCode** | stable | `~/.config/opencode/opencode.json` (or `.jsonc`) + `~/.local/share/opencode/auth.json` |
| **Hermes** | experimental | `~/.hermes/config.yaml` + `~/.hermes/.env` |

¹ also holds the default provider/model, plus the harness-side switches that can
hide a provider you just wrote (`enabledModels` in pi, `disabledProviders` /
`disabled_providers` in Oh My Pi and OpenCode). Hakonfig reads them and, when it
writes the provider, reconciles them so the new models actually appear.

Adding another tool means one adapter file; the UI renders itself from backend data.
See [Adding a new tool](#adding-a-new-tool).

---

## Providers and logos

`crates/core/presets/providers.json` holds the catalog. Each entry needs an `id`, `name`,
`baseUrl`, `api` type, `envVar` and a `models` list; `models` may be empty, in which case
the user fills it with **Sync models** once a key is set.

- The list is curated, filtered to providers that are usable with a plain API key over an
  OpenAI-compatible (or Anthropic/Google) endpoint. OAuth and cookie-based entries, and
  non-chat services (TTS, search, image generation), are intentionally left out because
  this app cannot manage their credentials.
- Model ids in a preset are a snapshot taken from the provider's own `/models` endpoint;
  providers that need a key to list models start empty.
- Logos live in `app/assets/providers/<id>.<svg|png>` and are embedded into the binary by
  `app/src/logos.rs` (rust-embed); the file list is derived from that folder at compile
  time, so adding a logo only needs a rebuild. Providers without a logo file fall back to
  `custom.svg` (the OpenAI-compatible mark), never to a two-letter monogram.

Every asset (fonts, logos, icons) is bundled locally; nothing is fetched from the network
at runtime.

---

## Requirements

Only needed when building from source or running in dev mode.

| Need | Version | Check |
|---|---|---|
| Rust (rustup) | 1.100.1 (pinned by `rust-toolchain.toml`) | `cargo --version` |
| Node | ≥ 20 (only for `scripts/version.mjs` and release scripts) | `node --version` |

### Linux

```bash
# Debian / Ubuntu
sudo apt update
sudo apt install -y build-essential pkg-config \
  libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev libxcb-xkb-dev \
  libx11-dev libwayland-dev

# Fedora
sudo dnf install -y gcc pkg-config libxkbcommon-devel libxkbcommon-x11-devel \
  libxcb-devel libX11-devel wayland-devel

# Arch
sudo pacman -S --needed base-devel pkg-config libxkbcommon libxkbcommon-x11 \
  libxcb libx11 wayland
```

Runtime libraries on the user's machine: `libxcb1`, `libxkbcommon0`, `libxkbcommon-x11-0`.
The `.deb` declares them as dependencies; there is no GTK3 or WebKitGTK requirement.

### macOS

```bash
xcode-select --install
```

### Windows

1. **Visual Studio Build Tools** with the *Desktop development with C++* workload
   (MSVC + Windows SDK).
2. MSVC Rust toolchain: `rustup default stable-msvc`.
3. No WebView2 runtime is needed: the UI is native.

---

## Development

```bash
cargo run -p hakonfig        # start the native desktop app
cargo test --workspace       # 241 offline tests
cd app && ./shot.sh          # regenerate docs/screenshots from the running app
```

The desktop app lives in `app/` and reuses `crates/core` through
`hakonfig_core::api`; it never reimplements config logic. It uses Rust 1.100.1
(see `rust-toolchain.toml`) and the Linux packages listed above. `app/build.rs`
provides a local link for `libxkbcommon-x11` when the dev package is missing.

There is no hot reload: Rust changes recompile, and the bundled logos/fonts are
embedded at compile time (`rust-embed`). To try things without touching your real
configs, see [Sandboxing with `HAKONFIG_ROOT`](#sandboxing-with-hakonfig_root).

### Building for distribution

```bash
cargo build --release -p hakonfig                 # binary: target/release/hakonfig
bash scripts/package-linux.sh "$(node scripts/version.mjs show)" \
  target/release/hakonfig dist                    # .deb (Debian/Ubuntu, needs dpkg-deb)
bash scripts/package-macos.sh "$(node scripts/version.mjs show)" \
  target/release/hakonfig dist                    # .dmg (macOS, needs lipo'd universal binary)
```

| Build OS | Artifact |
|---|---|
| Linux | `Hakonfig_<version>_amd64.deb` (also plain `target/release/hakonfig`) |
| macOS | `Hakonfig_<version>_universal.dmg` (universal: Apple Silicon + Intel) |
| Windows | `Hakonfig_<version>_x64.zip` containing `hakonfig.exe` |

> **Cross-compilation note:** the three-OS release comes from a GitHub Actions
> matrix: `macos-latest`, `ubuntu-22.04`, and `windows-latest`.

### Automated releases

Four workflows live in `.github/workflows/`:

| Workflow | Trigger | What it does |
|---|---|---|
| `ci.yml` | push to `master`, every PR, manual | version check, `cargo fmt --check`, `cargo test --workspace`, `cargo clippy -D warnings`, and a `.deb` packaging dry-run |
| `release.yml` | tag `v*.*.*`, or manual | builds macOS (universal `.dmg`), Windows (`.zip`), Ubuntu (`.deb`) plus the `hakonfig-cli` binary for each platform, uploads everything to a draft release with `SHA256SUMS`, publishes npm, publishes crates.io, then publishes the release itself |
| `homebrew-tap.yml` | manual, per tag | regenerates `Formula/hakonfig-cli.rb` in `perogeremmer/homebrew-tap` from the release's binaries and their sha256 |
| `publish-crates.yml` | manual, per tag | pushes `hakonfig-core` + `hakonfig-cli` to crates.io without rebuilding the desktop app (idempotent; used when the crates step of `release.yml` was skipped) |

Release flow:

```bash
node scripts/version.mjs bump minor     # 0.2.0 -> 0.3.0, updates every file
git commit -am "chore: release v0.3.0"
git tag -a v0.3.0 -m "v0.3.0"           # annotated: `--follow-tags` skips lightweight tags
git push --follow-tags
# Kalau tag terlanjur dibuat lightweight:
git push origin v0.3.0
gh workflow run homebrew-tap.yml -f tag=v0.3.0   # after the release is up
```

`release.yml` creates a draft, fills it with assets, and publishes it in its
last job (`gh release edit --draft=false --latest`), so the download links are
live as soon as the run is green — you only need to look at the assets
beforehand if you want to. The npm and crates.io steps skip versions that are
already on the registry, so re-running a failed job is safe.

crates.io is best-effort: a rejection caused by the account rather than the
code (e.g. unverified email) shows up as a warning instead of failing the run,
and `publish-crates.yml` can push the crates afterwards.

### npm packaging

`npm i -g hakonfig` installs one package that carries the binary for every
platform (`bin/hakonfig-cli-darwin`, `-linux-x64`, `-win32-x64.exe`, ~5 MB
compressed) and a `bin.js` shim that picks the right one. Platform-specific
packages were tried first and are not used:

- unscoped names like `hakonfig-win32-x64` are rejected by npm's spam detection
  (`403 Package name triggered spam detection`), permanently and regardless of
  delays or retries;
- scoped names under `@perogeremmer/` publish fine but are stored *restricted* —
  the packument returns 404 for anonymous visitors and the release token may
  not change visibility — so `npm i -g hakonfig` found no binary at all.

To change the layout, edit `scripts/publish-npm.mjs` (the `BINARIES` list) and
keep `npm/hakonfig/bin.js` in sync. After publishing, the script re-reads the
packument without credentials and fails if the version is not publicly
reachable, so a silently private publish cannot ship again.

What CI guards against:

- `node scripts/version.mjs check` fails if `package.json`, `app/Cargo.toml`,
  `crates/*/Cargo.toml`, `Cargo.lock`, and `app/src/main.rs` (`VERSION`) drift apart.
- The tag must match the app version (`v1.1.0` vs `1.1.0`); otherwise the job stops before
  building anything.
- `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` must be clean.

CI builds are **unsigned**. macOS first launch needs right click → **Open**; Windows
SmartScreen may warn. Code signing is not wired into the workflows yet.

### Tests

```bash
cargo test --workspace          # 241 Rust tests (core 137, CLI 96, desktop 8)
cargo test -p hakonfig-core     # engine only
cargo test -p hakonfig          # desktop helpers (package runner, prefs)
```

All tests run **offline** and never touch your real configs (Rust uses a `HAKONFIG_ROOT`
sandbox).

| Layer | Count | Coverage |
|---|---|---|
| Unit (`engine/doc.rs`) | 19 | JSONC parsing (comments, trailing commas), YAML (empty/null/broken), comment detection, `mask_key`, `is_slug`, `env_name_from`, secret redaction, `.env` edits, `is_changed` |
| Unit (`engine/backup.rs`) | 6 | empty backup, create/list/restore roundtrip, corrupt manifest, newest-first order, retention cap, orphan cleanup |
| Unit (`engine/write.rs`) | 4 | parent dirs, overwrite, no leftover temp file, `0644` vs `0600` |
| Unit (`engine/paths.rs`) | 2 | `HAKONFIG_ROOT` override, `opencode.jsonc` vs `.json` pick |
| Unit (`engine/version.rs`) | 1 | `<bin> --version` output parsing |
| Unit (`cli/src/draft.rs`) | 17 | preset-to-draft mapping, `--models` parsing, endpoint-to-draft merge for `--sync`, custom provider validation, typo suggestions (Levenshtein) |
| Unit (`engine/glob.rs`) | 6 | `enabledModels` matching: `*` vs `**`, `?`, case folding, coverage checks |
| Unit (`engine/adapters/shared.rs`) | 4 | base-URL host parsing, built-in id collision vs. the genuine provider |
| Unit (`cli/src/output.rs`) | 8 | line diff trimming, removed/added budget split, preview rendering |
| Unit (`cli/src/i18n.rs`) | 5 | language parsing, EN/ID message parity |
| Unit (`app/src/package.rs`) | 4 | streamed install command execution, failure detection |
| Unit (`app/src/picker.rs`) | 2 | disabled providers hidden, query matching for default model picker |
| Unit (`app/src/views/add.rs`) | 2 | auto-sync credential rule, key placeholder shape |
| Integration (`engine/tests.rs`) | 33 | merge of unknown fields, key written to the right file, `$ENV` mode, disable/comment behaviour, remove, backup/restore, preview redaction, validation, per-adapter `stored_key`, notice detection + auto-reconcile (`enabledModels`, disable lists, built-in id) |
| Integration (`cli/tests/cli.rs`) | 64 | the real binary end-to-end: write, env mode, backup, dry-run, `--test` gate, `--sync` against a loopback stub, `doctor` report/fix, language switch, JSON output |

### Repository layout

```
hakonfig/
├── app/                          # native desktop UI (GPUI Kit)
│   ├── src/
│   │   ├── main.rs               # bootstrap: fonts, theme, prefs, window
│   │   ├── app.rs                # state + shell (top bar, sidebar, overlays, toasts)
│   │   ├── data.rs               # harness reading via hakonfig_core::api
│   │   ├── package.rs            # install/uninstall harness (streamed log)
│   │   ├── prefs.rs              # saved theme, language, scale, chosen harnesses
│   │   ├── palette.rs            # colours, theme tokens, display scale
│   │   ├── i18n.rs               # ID/EN strings
│   │   ├── logos.rs              # provider logos + brand mark (rust-embed)
│   │   └── views/                # one file per screen
│   ├── assets/fonts/             # Plus Jakarta Sans + JetBrains Mono (OFL)
│   ├── assets/providers/         # provider logos
│   ├── icons/                    # app icons (.png, .icns, .ico)
│   ├── build.rs                  # local libxkbcommon-x11 link fallback
│   ├── shot.sh                   # regenerate docs screenshots
│   └── bench.sh                  # startup, RSS, binary size
├── crates/
│   ├── core/                     # hakonfig-core: the engine as a plain library
│   │   ├── presets/
│   │   │   ├── providers.json    # provider presets
│   │   │   └── harnesses.json    # tool catalog + install commands
│   │   └── src/
│   │       ├── api.rs            # single entry point shared by UI and CLI
│   │       └── engine/
│   │           ├── model.rs      # shared types, including Notice
│   │           ├── glob.rs       # enabledModels matching (* vs **)
│   │           ├── paths.rs      # per-OS path resolution
│   │           ├── doc.rs        # documents: parse / mutate / render / redact
│   │           ├── backup.rs     # snapshot + restore + manifest + retention
│   │           ├── write.rs      # atomic writes + permissions
│   │           ├── preset.rs     # provider preset loader
│   │           ├── catalog.rs    # tool catalog for install/uninstall
│   │           ├── version.rs    # `<bin> --version` detection
│   │           ├── tests.rs      # integration tests
│   │           ├── testutil.rs   # sandbox + mutex for tests
│   │           └── adapters/     # one file per tool
│   └── cli/                      # hakonfig-cli: the same engine without a GUI
│       ├── src/                  # main.rs, add.rs, draft.rs, output.rs, i18n.rs
│       └── tests/cli.rs          # end-to-end tests of the real binary
├── docs/
│   ├── UI-CONTRACT.md            # API contract between UI and core
│   ├── CLI.md                    # CLI command reference, JSON schemas, doctor
│   ├── brand/                    # mark, lockups, app icon sources
│   ├── screenshots/              # README images
│   └── fresh-install/            # first-run screenshots
├── scripts/
│   ├── package-linux.sh          # .deb packaging
│   ├── package-macos.sh          # .app + .dmg packaging
│   ├── version.mjs               # single source of truth for the version number
│   ├── install.sh                # CLI installer for macOS/Linux (checksum-verified)
│   ├── install.ps1               # CLI installer for Windows
│   ├── publish-npm.mjs           # packs + publishes the npm package
│   ├── gen-homebrew-formula.mjs  # writes the Homebrew formula into the tap
│   └── make-demo-sandbox.sh
├── npm/hakonfig/                 # npm package source: bin.js shim + README
├── .github/workflows/            # ci.yml, release.yml, homebrew-tap.yml, publish-crates.yml
├── Cargo.toml                    # workspace: app, crates/core, crates/cli
├── rust-toolchain.toml           # Rust 1.100.1
├── CHANGELOG.md
├── LICENSE
└── README.md
```

The engine (`crates/core`) **has no UI dependency at all**: it is a plain
library. The desktop app and the CLI sit on the same `api.rs`, so behaviour
cannot drift between them.

### Sandboxing with `HAKONFIG_ROOT`

For development and testing, every tool directory can be redirected to one root:

```bash
./scripts/make-demo-sandbox.sh /tmp/hk-demo
HAKONFIG_ROOT=/tmp/hk-demo cargo run -p hakonfig
```

Mapping: `$HAKONFIG_ROOT/pi`, `/omp`, `/hermes`, `/opencode/config`, `/opencode/data`.

### Adding a new tool

1. Create `crates/core/src/engine/adapters/<name>.rs` implementing the `Adapter` trait:
   `specs()`, `backup_base()`, `snapshot()`, `build()`, plus optional `stored_key()` (used by
   the backend for Test/Sync when the key field is left empty), `experimental()`, and
   `notes()`.
2. Register it in `adapters::all()` (`crates/core/src/engine/adapters/mod.rs`).
3. Add integration tests in `engine/tests.rs`.

The UI **does not need changes**: the tool list, provider list, and forms are rendered from
backend data.

---

## Security model

- Keys stay in the tool's own files (that is how the tools work). Hakonfig never copies them
  into storage of its own.
- Stored keys are read back **only in the backend** (`Adapter::stored_key`) for Test/Sync;
  the value is never sent to the UI.
- Keys are never logged.
- Saving without filling in the key field never touches existing credentials, so renaming a
  provider or editing its models is safe.
- The preview masks secret values, including inside the diff.
- Always **backup first**: `<tool dir>/.hakonfig/backups/<timestamp>/` + `manifest.json`.
  Only the 5 newest backups per tool are kept.
- Atomic writes: a temp file in the same directory, then `rename`.
- Files holding credentials are written with `0600` permissions.
- Nothing is fetched at runtime except provider requests you trigger yourself, and the
  `npm install` command you confirm for a tool.

---

## Known limitations

1. **Comments are lost in JSON/JSONC/YAML files.** Rewriting `models.json`, `models.yml`,
   `opencode.json`, or `config.yaml` drops comments inside them. Hakonfig warns you and always
   makes a backup. `.env` files are unaffected (edited line by line).
2. **Hermes is still experimental.** Only providers and API keys are written; Hermes fetches
   its own model list from the endpoint.
3. **Oh My Pi has no stable separate auth file**, so the key is written as plaintext `apiKey`
   in `models.yml` (`0600` permissions).
4. **OpenCode paths on macOS/Windows** try several candidates (XDG,
   `Library/Application Support`, `%APPDATA%`). Unusual installs may need a tweak in
   `engine/paths.rs`.
5. **Preset model lists are static snapshots.** Providers add and retire models constantly.
   The **Sync models** button pulls the live list from the endpoint.
6. **No hot reload**: Rust changes need a rebuild, and bundled logos/fonts are
   embedded at compile time.
7. Tool config schemas can change between versions. Always review the diff and use the backup
   panel if the result looks off.

---

## Troubleshooting

| Symptom | Cause and fix |
|---|---|
| `libxkbcommon-x11.so not found` / xkbcommon link error (Linux) | Install dev packages, see [Requirements](#requirements). `app/build.rs` falls back to a local link when only the runtime library exists |
| `error: linker cc not found` (Linux) | `sudo apt install build-essential` |
| `link.exe not found` / MSVC errors (Windows) | Install Visual Studio Build Tools, run `rustup default stable-msvc`, open a new shell |
| `std::hint::cold_path` or `map_or_default` compile error | Rust too old: GPUI Kit needs 1.96+ (repo pins 1.100.1 in `rust-toolchain.toml`) |
| `Gtk-Message: Failed to load module "xapp-gtk3-module"` | **Safe to ignore**; Hakonfig no longer uses GTK or WebKitGTK |
| Missing provider logos | Rebuild the app: logos are embedded from `app/assets/providers/` at compile time |
| Provider missing from a tool | Check the path shown in the UI; make sure the tool has been started at least once |
| `config file could not be parsed` | Hakonfig fails loudly rather than overwriting a broken file. Fix the JSON/YAML first (a backup is available) |
| Want to experiment safely | Use `HAKONFIG_ROOT=/tmp/hk-demo` |
| `cannot update the lock file ... --locked` | A version bump skipped `Cargo.lock`, run `node scripts/version.mjs bump <version>` |

---

## Contributing

Pull requests, issues, and new tool adapters are very welcome. To add a tool, see
[Adding a new tool](#adding-a-new-tool): it is a single adapter file, with no UI changes.

Before sending a PR:

```bash
cargo test --workspace         # 241 Rust tests must pass
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
node scripts/version.mjs check # version consistent across files
```

Keep new UI copy in `app/src/i18n.rs` (Indonesian string as the key, English in the `en`
table), keep new logos as local files in `app/assets/providers/`, and avoid em dashes in
user-facing copy.

---

## License

[MIT](LICENSE) © 2026 perogeremmer and contributors.

Anyone is free to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of this software, provided the copyright notice and permission notice are included.
The software is provided **without warranty** of any kind.
