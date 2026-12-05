# Graph Report - rekonfig  (2026-12-05)

## Corpus Check
- 236 files · ~131,073 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 18 file(s) not represented in the graph (top: .woff2 8, (none) 3, .ttf 3)

## Summary
- 1840 nodes · 4860 edges · 97 communities (79 shown, 18 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 403 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Web UI asset & flow helpers
- Core write pipeline (api.rs)
- CLI integration tests
- CLI add command
- Model fetch & network
- Provider catalog
- Tauri command layer
- Model glob matching
- CLI stdin & prompts
- GPUI app shell
- GPUI add view
- Draft & provider labels
- GPUI palette & widgets
- Harness adapters
- GPUI imports & events
- GPUI palette primitives
- CI workflow
- Cross-home targets
- Doc parse & redaction
- Node package & deps
- Doc JSON editing helpers
- Backup & restore
- Homebrew tap workflow
- crates.io publish workflow
- Release history & display scale
- Hermes adapter
- Std collections & LazyLock
- CLI i18n state
- CLI entry point
- CLI output & diff tests
- CLI subcommands
- Sync & notice repair surface
- Doctor notices
- Release workflow tokens
- Web form tests
- Oh My Pi adapter
- OpenCode adapter
- Doc load/render tests
- Provider logos (A-C)
- CLI set/apply types
- npm publish script
- GPUI i18n
- GPUI shell helpers
- Changelog & privacy
- Adapter trait contract
- Another-user home handling
- Parked blocks in docs
- Brand mark & tokens
- CLI 0.4.x milestones
- Release workflow concurrency
- Release matrix
- Release inputs
- GPUI history view
- Provider logos (C-M)
- Release & PR process
- Add-provider GPUI widgets
- Spike performance findings
- Atomic write
- CLI read commands
- Homebrew formula script
- Web confirm tests
- Version script
- Logo sync script
- GPUI nav labels
- GPUI provider filters
- Catalog rename & wizard
- Tag trigger
- npm shim binaries
- Model picker tests
- Fonts bundled locally
- Logo rules & trademarks
- Progress logs
- App state store
- Screenshot script
- GPUI asset source
- Release guard
- Publish job
- CLI formatter
- ProviderRef notices
- Provider logos (N-Z)
- zonalogo & vendor logos
- Community 81
- Community 82
- Community 83
- Community 84
- Community 85
- Community 86
- Community 87
- Community 88
- Community 89
- Community 90
- Community 91
- Community 93

## God Nodes (most connected - your core abstractions)
1. `sandbox()` - 81 edges
2. `write()` - 73 edges
3. `Docs` - 65 edges
4. `sandbox()` - 64 edges
5. `stderr()` - 62 edges
6. `apply_edit()` - 57 edges
7. `App` - 55 edges
8. `Palette` - 53 edges
9. `t()` - 48 edges
10. `AddView` - 42 edges

## Surprising Connections (you probably didn't know these)
- `PR evidence section (tests, manual repro, screenshots, platforms)` --conceptually_related_to--> `Three-step provider setup (pick tool, pick preset, paste key, review diff)`  [AMBIGUOUS]
  .github/pull_request_template.md → README.md
- `Two-step save: preview_edit then apply_edit` --semantically_similar_to--> `Safe writes: diff preview, merge unknown fields, atomic rename, 0600`  [INFERRED] [semantically similar]
  docs/UI-CONTRACT.md → README.md
- `Same hakonfig_core::api entry point as the desktop app` --semantically_similar_to--> `hakonfig-core has no Tauri dependency (single api.rs entry point)`  [INFERRED] [semantically similar]
  npm/hakonfig/README.md → README.md
- `Core is genuinely UI-free (zero core lines changed)` --semantically_similar_to--> `hakonfig-core has no Tauri dependency (single api.rs entry point)`  [INFERRED] [semantically similar]
  spike/gpui-kit/VERDICT.md → README.md
- `First-run read-only scan of installed tools` --semantically_similar_to--> `list command (default, HarnessInfo JSON)`  [INFERRED] [semantically similar]
  README.md → docs/CLI.md

## Import Cycles
- 1-file cycle: `spike/gpui-kit/src/views/add.rs -> spike/gpui-kit/src/views/add.rs`
- 1-file cycle: `spike/gpui-kit/src/picker.rs -> spike/gpui-kit/src/picker.rs`
- 1-file cycle: `src-tauri/crates/core/src/engine/version.rs -> src-tauri/crates/core/src/engine/version.rs`
- 1-file cycle: `src-tauri/src/commands.rs -> src-tauri/src/commands.rs`
- 2-file cycle: `spike/gpui-kit/src/app.rs -> spike/gpui-kit/src/views/providers.rs -> spike/gpui-kit/src/app.rs`
- 2-file cycle: `src-tauri/crates/core/src/engine/adapters/mod.rs -> src-tauri/crates/core/src/engine/adapters/shared.rs -> src-tauri/crates/core/src/engine/adapters/mod.rs`

## Hyperedges (group relationships)
- **Safe write pipeline (preview, backup, atomic write, mask, reconcile)** — readme_safe_writes, docs_ui_contract_two_step_save, readme_backup_snapshot, readme_secret_masking, readme_harness_reconciliation [INFERRED 0.85]
- **One hakonfig_core::api shared by Tauri UI, native GPUI UI and CLI** — readme_core_independence, spike_gpui_kit_verdict_core_is_ui_free, docs_cli_hakonfig_cli, npm_hakonfig_readme_shared_core, spike_gpui_kit_features_write_via_core [INFERRED 0.85]
- **Diagnosing and repairing providers a harness refuses to show** — docs_cli_doctor_notices, docs_ui_contract_notice, docs_cli_enabled_models_scope, readme_harness_reconciliation, docs_ui_contract_notice_fix_action [INFERRED 0.85]
- **Per-View Progress Logs Consolidated Into PROGRESS.md** — spike_gpui_kit_progress_diff_diff_view_log, spike_gpui_kit_progress_harness_harness_page_log, spike_gpui_kit_progress_settings_settings_view_log, spike_gpui_kit_progress_diff_progress_md_consolidation [EXTRACTED 1.00]
- **Provider Logo Asset Pipeline (README rules, LICENSES provenance, main.js registries)** — web_assets_providers_readme_provider_logo_set, web_assets_providers_licenses_nominative_use, web_assets_providers_licenses_rekonfig_landing_provenance, web_assets_providers_readme_logo_ext, web_assets_providers_readme_logo_dark_variant [INFERRED 0.85]
- **Hakonfig Offline-First Local Asset Policy (fonts and logos)** — web_assets_providers_readme_local_assets_only, web_fonts_licenses_offline_bundling, web_fonts_licenses_fontsource_woff2, web_fonts_licenses_sil_ofl_11 [INFERRED 0.85]

## Communities (97 total, 18 thin omitted)

### Community 0 - "Web UI asset & flow helpers"
Cohesion: 0.06
Nodes (115): addFlowDrafts(), addFlowEntries(), mergeSyncedModel(), prettyModel(), preset, CLASS_NAME, diffLines(), diffStats() (+107 more)

### Community 1 - "Core write pipeline (api.rs)"
Cohesion: 0.07
Nodes (111): apply_edit(), env_presence(), env_value(), extract_model_ids(), fetch_models(), fix_notice(), harness(), list_backups() (+103 more)

### Community 2 - "CLI integration tests"
Cohesion: 0.10
Nodes (87): a_large_diff_is_truncated_and_reported(), add_creates_a_backup_when_overwriting_an_existing_file(), add_custom_derived_id_gets_random_suffix_when_taken(), add_custom_name_matching_a_preset_gets_a_suffix(), add_custom_provider_uses_its_own_base_url(), add_custom_sentinel_provider_derives_id_from_name(), add_custom_without_base_url_is_rejected(), add_custom_without_provider_derives_id_from_name() (+79 more)

### Community 3 - "CLI add command"
Cohesion: 0.09
Nodes (48): action_name(), AddOptions, AddReport, ask(), ask_custom_text(), ask_key(), ask_models(), block_on() (+40 more)

### Community 4 - "Model fetch & network"
Cohesion: 0.05
Nodes (38): block_on(), fetch_models(), test_connection(), harness_version(), get(), ApplyResult, TestResult, catalog_contains_dsh_and_openhands() (+30 more)

### Community 5 - "Provider catalog"
Cohesion: 0.07
Nodes (41): all(), CATALOG, HarnessCatalogEntry, clamp_zoom(), COMPATIBLE_RATIO, healthy_scaling_needs_no_patch(), manual_choice_always_wins(), manual_choice_is_clamped_and_says_so() (+33 more)

### Community 6 - "Tauri command layer"
Cohesion: 0.08
Nodes (34): ConfirmState, build_draft(), draft_from_preset(), op_provider(), model_to_value(), model_summary(), opencode_model_value(), BUILTIN_PROVIDERS (+26 more)

### Community 7 - "Model glob matching"
Cohesion: 0.09
Nodes (43): reasoning_hints(), covers(), covers_reports_any_matching_pattern(), double_star_matches_zero_segments(), match_from(), matches(), matching_is_case_insensitive(), provider_narrow_pattern() (+35 more)

### Community 8 - "CLI stdin & prompts"
Cohesion: 0.12
Nodes (39): read_stdin_trimmed(), fill(), t(), doctor(), environment_label(), list(), paths(), resolve_harness() (+31 more)

### Community 9 - "GPUI app shell"
Cohesion: 0.13
Nodes (7): App, catalog(), HarnessEntry, load_all(), load_notices(), probe_versions(), px()

### Community 10 - "GPUI add view"
Cohesion: 0.15
Nodes (6): brand_button(), AddView, chip(), env_var_name(), field(), px()

### Community 11 - "Draft & provider labels"
Cohesion: 0.12
Nodes (31): provider_label(), CUSTOM_ID, DEFAULT_API, draft_custom(), draft_custom_rejects_non_http_base_url(), draft_custom_requires_name_and_base_url(), draft_custom_uses_the_default_api(), draft_from_preset_follows_the_preset_endpoint() (+23 more)

### Community 12 - "GPUI palette & widgets"
Cohesion: 0.13
Nodes (18): card(), chip_mono(), ghost_button(), Palette, screen_head(), soft_button(), card(), card_title() (+10 more)

### Community 13 - "Harness adapters"
Cohesion: 0.12
Nodes (7): Ensure, Models, Nothing, Provider, fill_thinking_levels(), PiAdapter, thinking_level_map()

### Community 14 - "GPUI imports & events"
Cohesion: 0.11
Nodes (11): logos, PROCESS_START, provider_actions(), AddEvent, Applied, auto_sync_key_ready(), auto_sync_needs_a_usable_credential_or_keyless_preset(), fmt_window() (+3 more)

### Community 15 - "GPUI palette primitives"
Cohesion: 0.09
Nodes (19): main(), apply_theme(), BODY, CAP, dark(), h(), HEADING, MONO (+11 more)

### Community 16 - "CI workflow"
Cohesion: 0.09
Nodes (29): name, needs, runs-on, steps, concurrency, cancel-in-progress, group, name (+21 more)

### Community 17 - "Cross-home targets"
Cohesion: 0.13
Nodes (28): list_targets(), resolve_target(), agent_like_home_excludes_the_regular_home_pattern(), cross_home_notice_points_at_the_right_home(), cross_home_notices(), current_uid(), file_owner_uid(), harnesses_in() (+20 more)

### Community 18 - "Doc parse & redaction"
Cohesion: 0.11
Nodes (24): detects_json_comments(), detects_yaml_comments(), env_redaction_keeps_comments_and_names(), has_json_comments(), has_yaml_comments(), is_secret_field(), is_slug(), join_lines() (+16 more)

### Community 19 - "Node package & deps"
Cohesion: 0.08
Nodes (27): devDependencies, tailwindcss@^4, @tailwindcss/cli@^4, @tauri-apps/cli@^2, homepage, license, name, private (+19 more)

### Community 20 - "Doc JSON editing helpers"
Cohesion: 0.15
Nodes (5): Doc, NULL_VALUE, Payload, Text, Tree

### Community 21 - "Backup & restore"
Cohesion: 0.21
Nodes (22): commit(), restore_backup(), backup_is_capped_and_oldest_is_removed(), backups_root(), broken_manifest_is_ignored_and_foreign_id_rejected(), create(), create_then_list_then_restore(), directories_without_manifest_are_cleaned_too() (+14 more)

### Community 22 - "Homebrew tap workflow"
Cohesion: 0.09
Nodes (21): GH_TOKEN, HAS_TOKEN, TAP_TOKEN, tag, jobs, update-formula, name, on (+13 more)

### Community 23 - "crates.io publish workflow"
Cohesion: 0.09
Nodes (21): CARGO_REGISTRY_TOKEN, tag, jobs, publish, name, on, workflow_dispatch, permissions (+13 more)

### Community 24 - "Release history & display scale"
Cohesion: 0.14
Nodes (16): Release 1.0.0 (native GPUI UI, full i18n, display scale), 0.6.0 webview zoom scale plus rem typography, Display scale 90-150% (115% default), Native UI on GPUI Kit (1.0.0), Feature ledger F0a-F38 for the GPUI port, F36: global shortcuts blocked (Window::on_action panics outside paint), Parallel agent merge protocol (worktree, merge-agent.sh, two files only), Provider actions now really write via api::apply_edit (+8 more)

### Community 25 - "Hermes adapter"
Cohesion: 0.12
Nodes (5): HermesAdapter, hermes_api_mode(), env_name_from(), env_name_from_id(), get_str()

### Community 26 - "Std collections & LazyLock"
Cohesion: 0.11
Nodes (10): Files, Index, INDEX, mark(), svg_image(), FONT_MONO, FONT_MONO_BOLD, FONT_SANS (+2 more)

### Community 27 - "CLI i18n state"
Cohesion: 0.13
Nodes (14): can_switch_to_indonesian(), current(), CURRENT, default_is_english(), every_message_has_both_languages_and_the_same_placeholders(), fill_replaces_placeholders(), Lang, En (+6 more)

### Community 28 - "CLI entry point"
Cohesion: 0.20
Nodes (11): absolute_home(), Cli, finish(), forwarded_args(), main(), manual_command(), needs_auto_fix(), pick_harness_id() (+3 more)

### Community 29 - "CLI output & diff tests"
Cohesion: 0.18
Nodes (16): changed_lines(), diff_addition_at_the_end(), diff_budget_surplus_goes_to_the_other_side(), diff_empty_file_does_not_panic(), diff_identical_content_yields_nothing(), diff_large_content_is_counted_for_truncation(), diff_new_file_shows_everything(), diff_shows_only_changed_lines() (+8 more)

### Community 30 - "CLI subcommands"
Cohesion: 0.11
Nodes (18): Command, Add, Catalog, Default, Doctor, List, Paths, Providers (+10 more)

### Community 31 - "Sync & notice repair surface"
Cohesion: 0.33
Nodes (5): builtin_id_notices(), ProviderRef, reuses_builtin_id(), Docs, Notice

### Community 32 - "Doctor notices"
Cohesion: 0.13
Nodes (15): 0.4.3 introduces doctor with Notice and fix_notice, 0.4.3-0.6.x reconciliation of enabledModels and disable lists, doctor command (--fix, --online notice repair), doctor notice codes (pi.scope, omp.disabled, catalog.*, harness.builtin-id), pi enabledModels scope widening (provider/* -> provider/**), Exit codes (0 success incl. cancel, 1 error), Tauri invoke bridge (window.__TAURI__.core.invoke, camelCase args), Notice type (why a written provider stays hidden) (+7 more)

### Community 33 - "Release workflow tokens"
Cohesion: 0.20
Nodes (16): steps, CARGO_REGISTRY_TOKEN, GH_TOKEN, GITHUB_TOKEN, NPM_TOKEN, steps, steps, steps (+8 more)

### Community 34 - "Web form tests"
Cohesion: 0.17
Nodes (3): formSave, here, webFiles

### Community 36 - "OpenCode adapter"
Cohesion: 0.17
Nodes (3): OpenCodeAdapter, providers_key(), opencode_npm()

### Community 37 - "Doc load/render tests"
Cohesion: 0.32
Nodes (12): before_is_redacted_safely_for_broken_file(), broken_file_fails_to_load_instead_of_being_overwritten(), env_set_appends_new_key_at_the_end(), env_set_quotes_spaced_values_and_removes_entries(), env_set_update_does_not_duplicate_and_keeps_comments(), FileSpec, json_document_renders_pretty_and_is_changed_is_accurate(), missing_document_is_never_changed_without_mutation() (+4 more)

### Community 38 - "Provider logos (A-C)"
Cohesion: 0.12
Nodes (16): Cerebras logo, Anthropic Claude Code logo, CommandCode logo, DeepInfra logo, Fireworks AI logo, Groq logo, Nebius logo, NVIDIA logo (+8 more)

### Community 39 - "CLI set/apply types"
Cohesion: 0.16
Nodes (14): 0.7.1 bug: every confirmation dialog treated Yes as Cancel, keyMode/keyEnv exposed in summaries instead of guessing from masked text, set key|models|default command, ApplyResult type (filesWritten, backupDir, notices), BackupInfo type, Command table (17 Tauri commands), EditOp discriminated union (upsert, remove, set_enabled, set_default, set_key, set_models), HarnessSnapshot type (+6 more)

### Community 40 - "npm publish script"
Cohesion: 0.19
Nodes (13): argv, binaries, checkPublished(), deprecate(), dir, isPublished(), LEGACY_PACKAGES, npm() (+5 more)

### Community 41 - "GPUI i18n"
Cohesion: 0.22
Nodes (9): en(), init(), Lang, lang(), En, Id, set_lang(), tr() (+1 more)

### Community 42 - "GPUI shell helpers"
Cohesion: 0.31
Nodes (11): logo(), chip(), kicker(), actions_card(), App, config_files_card(), default_model_card(), harness_header() (+3 more)

### Community 43 - "Changelog & privacy"
Cohesion: 0.16
Nodes (13): About page privacy statement (key contents not read, not sent), Changelog (Keep a Changelog, SemVer), Release 1.0.1 (window title fix, front-page docs follow-up), Release 0.1.0 (four adapters, 24 presets, diff preview, backup), Automatic backup snapshot (5 per harness) + restore, Get started (install, first-run scan, add provider), Privacy statement: key contents never read, never sent, Provider preset catalog (61 presets, local logos, Custom fallback) (+5 more)

### Community 45 - "Another-user home handling"
Cohesion: 0.18
Nodes (13): 0.5.1/0.5.2 add --home, --target, targets and --as-user, ownership_mismatch notice with the chown to run, Harnesses that run as another user (ADE / VPS ownership rules), --as-user flag (sudo -n -u re-execution), CLI environment variables (HAKONFIG_ROOT, HAKONFIG_HOME, HAKONFIG_LANG), CLI global flags (--home, --target, --root, --json, --lang), --home flag (real layout of another user's home), --json flag (machine-readable output, forces non-interactive) (+5 more)

### Community 46 - "Parked blocks in docs"
Cohesion: 0.21
Nodes (9): comment_prefix(), Format, DotEnv, Json, Jsonc, Yaml, marker_content(), normalize_trailing() (+1 more)

### Community 47 - "Brand mark & tokens"
Cohesion: 0.21
Nodes (12): App Icon Neutral Canvas Tile, Brand Colour Tokens (--color-ink, --logo-knob), External Brand Guide (~/Documents/Hakonfig), --logo-knob Token, mark.svg Brand Mark (H from two bars + crossbar), bunx tauri icon Regeneration Flow, Hakonfig App Shell, Document Title: Hakonfig (+4 more)

### Community 48 - "CLI 0.4.x milestones"
Cohesion: 0.23
Nodes (10): 0.4.0 introduces the hakonfig-cli crate, 0.4.2 npm ships all platform binaries in one package, pi defaultModel must be a bare model id, not provider/model, hakonfig-cli command reference, bunx hakonfig-cli one-off run, npm hakonfig package README, Same hakonfig_core::api entry point as the desktop app, bin.js shim picking the right platform binary (+2 more)

### Community 49 - "Release workflow concurrency"
Cohesion: 0.17
Nodes (11): concurrency, cancel-in-progress, group, jobs, publish-cli, name, permissions, contents (+3 more)

### Community 50 - "Release matrix"
Cohesion: 0.17
Nodes (12): name, needs, runs-on, strategy, args, name, os, rust-targets (+4 more)

### Community 51 - "Release inputs"
Cohesion: 0.17
Nodes (12): with, args, bun-version, key, prerelease, ref, releaseBody, releaseDraft (+4 more)

### Community 53 - "Provider logos (C-M)"
Cohesion: 0.17
Nodes (12): Cline logo, Alibaba DashScope logo, DeepSeek logo, Hugging Face logo, MiniMax logo, Mistral AI logo, Moonshot AI / Kimi logo, OpenRouter logo (+4 more)

### Community 54 - "Release & PR process"
Cohesion: 0.18
Nodes (9): Release workflow must publish the draft release at the end, scripts/version.mjs spreads the version across every file, PR evidence section (tests, manual repro, screenshots, platforms), Pull request template, PR verification checklist (bun run test, fmt, clippy, version:check), Adding a new tool = one adapter file, Development loop (bun dev, tauri dev, native GPUI crate), Release workflow (ci, release, homebrew-tap, publish-crates) (+1 more)

### Community 55 - "Add-provider GPUI widgets"
Cohesion: 0.22
Nodes (7): Custom Provider Card, Pratinjau diff Preview Panel, Step 1: Pick Provider (search box + preset grid), Step 2: Key Entry and Key Mode Pills, Step 3: Model Selection with ctx and reasoning chips, Test & find models Connection Probe, Three-Step Add-Provider Wizard / Stepper

### Community 56 - "Spike performance findings"
Cohesion: 0.24
Nodes (9): Moving harness_version() to the background cut first frame from 1178 ms to 236-387 ms, Button::primary uses the default theme token, not the overridden ThemeColor, Spike benchmark table (binary 59 MB, window 17-19 ms, RSS 128 MB), Expensive GPUI Kit gotchas (Rust >= 1.95, h_flex items_center, Button::primary token), Can hakonfig_core be used unchanged by a non-Tauri UI?, Core is genuinely UI-free (zero core lines changed), Dropping GTK3/WebKitGTK is the only strong argument to port, Port cost: 6-8k lines of Rust, 1-2 months, 0.x churn (+1 more)

### Community 57 - "Atomic write"
Cohesion: 0.36
Nodes (7): atomic_write(), overwriting_old_file_leaves_no_temp_file(), read_to_string(), reading_missing_file_returns_error(), strict_permissions_for_sensitive_files(), write_context(), write_creates_parent_directories()

### Community 58 - "CLI read commands"
Cohesion: 0.24
Nodes (10): catalog command (aliases presets, provider-list), CLI command set, default command (default provider + model per harness), list command (default, HarnessInfo JSON), paths command, providers command (installed providers + management menu), remove provider command, show command (HarnessSnapshot JSON) (+2 more)

### Community 59 - "Homebrew formula script"
Cohesion: 0.20
Nodes (6): assets, darwinSha, linuxSha, release, version, WANTED

### Community 60 - "Web confirm tests"
Cohesion: 0.22
Nodes (5): here, source, dir, files, here

### Community 61 - "Version script"
Cohesion: 0.27
Nodes (7): cargoVersion(), collect(), [command, argument], FILES, lockVersion(), readPackageVersion(), root

### Community 62 - "Logo sync script"
Cohesion: 0.22
Nodes (7): dir, dual, files, ids, png, root, sorted

### Community 63 - "GPUI nav labels"
Cohesion: 0.25
Nodes (5): Nav, Add, History, Providers, Settings

### Community 64 - "GPUI provider filters"
Cohesion: 0.25
Nodes (5): Filter, All, Disabled, NoKey, WithKey

### Community 65 - "Catalog rename & wizard"
Cohesion: 0.29
Nodes (8): providers renamed to catalog (aliases presets, provider-list), 0.5.0 splits CLI commands by job (breaking for providers), Bulk reasoning detection from catalog, preset, then id pattern, add command (wizard + non-interactive flags), Custom endpoint id derived from name with random suffix on collision, --key-stdin (keys never passed as arguments), Reasoning detection (harness catalog, then preset, then id pattern), --sync (model list from GET {base}/models merged with preset metadata)

### Community 66 - "Tag trigger"
Cohesion: 0.25
Nodes (8): tag, on, push, workflow_dispatch, tags, description, required, inputs

### Community 67 - "npm shim binaries"
Cohesion: 0.25
Nodes (6): bin, BINARIES, { existsSync }, { join }, result, { spawnSync }

### Community 68 - "Model picker tests"
Cohesion: 0.64
Nodes (7): default_model_candidate(), disabled_provider_never_appears_in_default_model_picker(), model(), picker_query_matches_provider_and_model_names(), provider(), ModelSummary, ProviderSummary

### Community 69 - "Fonts bundled locally"
Cohesion: 0.29
Nodes (5): @fontsource Latin-Subset WOFF2 Files, JetBrains Mono, Plus Jakarta Sans, SIL Open Font License 1.1, Plus Jakarta Sans Preload Links

### Community 70 - "Logo rules & trademarks"
Cohesion: 0.29
Nodes (6): LOGO_DARK_VARIANT Registry, LOGO_EXT Registry (web/main.js), Two-Letter Monogram Fallback, Provider & Harness Logo Set, Simple Icons (CC0-1.0) as Logo Source, main.js ES Module Entry

### Community 71 - "Progress logs"
Cohesion: 0.29
Nodes (6): Add Provider Screen (layar Tambah provider), Cold Worktree Build Constraint, Diff View Progress Log (empty stub), Harness Page Progress Log (empty stub), Settings View Progress Log (empty stub), #content Main Region

### Community 72 - "App state store"
Cohesion: 0.60
Nodes (4): add(), added(), config_base(), file()

### Community 73 - "Screenshot script"
Cohesion: 0.60
Nodes (5): click(), find_actions(), grab(), publish(), shot.sh script

### Community 75 - "Release guard"
Cohesion: 0.40
Nodes (5): name, outputs, runs-on, guard, version

### Community 76 - "Publish job"
Cohesion: 0.40
Nodes (5): publish-release, if, name, needs, runs-on

### Community 78 - "ProviderRef notices"
Cohesion: 0.40
Nodes (4): custom_id_without_a_builtin_twin_is_silent(), gateway_that_reuses_a_builtin_id_is_reported(), ProviderRef<'a>, real_provider_is_not_reported()

### Community 79 - "Provider logos (N-Z)"
Cohesion: 0.40
Nodes (5): Aider logo, OpenAI Codex logo, Crush logo, GitHub Organisation Avatars, Qwen Code logo

### Community 80 - "zonalogo & vendor logos"
Cohesion: 0.40
Nodes (5): Zonalogo Checkerboard Alpha Key-Out, Google Gemini / Gemini CLI logo, Hermes Agent logo, Ollama logo, zonalogo.com as Logo Source

### Community 81 - "Community 81"
Cohesion: 0.50
Nodes (4): i18n key parity enforced by web/i18n.test.js, Frontend prefs in localStorage (hakonfig.prefs), Theme tokens as CSS variables with measured contrast, Bilingual English / Bahasa Indonesia UI

### Community 82 - "Community 82"
Cohesion: 0.50
Nodes (4): hakonfig, hakonfig-cli, hakonfig-core, hakonfig-spike

### Community 83 - "Community 83"
Cohesion: 0.50
Nodes (3): LOGO_DARK_VARIANT, LOGO_EXT_PNG, LOGO_IDS

## Ambiguous Edges - Review These
- `Three-step provider setup (pick tool, pick preset, paste key, review diff)` → `PR evidence section (tests, manual repro, screenshots, platforms)`  [AMBIGUOUS]
  .github/pull_request_template.md · relation: conceptually_related_to
- `Verdict: migrate to GPUI Kit?` → `Release 1.0.0 (native GPUI UI, full i18n, display scale)`  [AMBIGUOUS]
  spike/gpui-kit/VERDICT.md · relation: conceptually_related_to

## Knowledge Gaps
- **137 isolated node(s):** `hakonfig-spike`, `Providers`, `Add`, `History`, `Settings` (+132 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 471 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `EditOp` connect `Tauri command layer` to `Core write pipeline (api.rs)`, `CLI add command`, `Oh My Pi adapter`, `OpenCode adapter`, `Model fetch & network`, `CLI stdin & prompts`, `GPUI app shell`, `GPUI add view`, `Harness adapters`, `GPUI imports & events`, `Hermes adapter`, `CLI output & diff tests`?**
  _High betweenness centrality (0.036) - this node is a cross-community bridge._
- **Are the 77 inferred relationships involving `sandbox()` (e.g. with `explicit_home_wins_over_the_test_sandbox_and_uses_real_layout()` and `opencode_picks_the_extension_that_exists()`) actually correct?**
  _`sandbox()` has 77 INFERRED edges - model-reasoned connections that need verification._
- **What connects `hakonfig-spike`, `Providers`, `Add` to the rest of the system?**
  _137 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Web UI asset & flow helpers` be split into smaller, more focused modules?**
  _Cohesion score 0.05856299212598425 - nodes in this community are weakly interconnected._
- **Why does `App` connect `GPUI app shell` to `GPUI provider filters`, `Tauri command layer`, `GPUI i18n`, `GPUI add view`, `GPUI shell helpers`, `GPUI palette & widgets`, `GPUI imports & events`, `GPUI palette primitives`, `GPUI history view`, `Std collections & LazyLock`, `Sync & notice repair surface`, `GPUI nav labels`?**
  _High betweenness centrality (0.032) - this node is a cross-community bridge._

### Low-confidence Hints
_AMBIGUOUS edges — the extractor was unsure. Verify before acting on these._

- **What is the exact relationship between `Three-step provider setup (pick tool, pick preset, paste key, review diff)` and `PR evidence section (tests, manual repro, screenshots, platforms)`?**
  _Edge tagged AMBIGUOUS (relation: conceptually_related_to) - confidence is low._
- **What is the exact relationship between `Verdict: migrate to GPUI Kit?` and `Release 1.0.0 (native GPUI UI, full i18n, display scale)`?**
  _Edge tagged AMBIGUOUS (relation: conceptually_related_to) - confidence is low._