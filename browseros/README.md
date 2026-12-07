# WordCraft on BrowserOS

This branch builds WordCraft for [BrowserOS](https://github.com/Progate/packages/tree/main/packages/browser-os)
(`wasm32-wasip1-threads`). The window, input and CPU painting live in `@progate/browser-word`; this fork only
holds what the WordCraft crates need to build and run there.

## Changes

- **`cfg(target_arch = "wasm32")` means the web build.** Every such `cfg` in `crates/` and `apps/` became
  `cfg(all(target_arch = "wasm32", target_os = "unknown"))`. The web build (wasm-bindgen, `js-sys`, the browser's
  storage and clock) stays as it was; on WASI the crates take the native path (`std::fs`, `std::time`, threads),
  as they do on Linux.
  Two kinds of `cfg` keep upstream's `target_arch = "wasm32"`, because what they gate does not build for any wasm,
  BrowserOS included: the native file dialogs and the self-updater (`craft`'s `dialogs` and `update` features in
  `crates/ui-egui/Cargo.toml`, `UPDATE_APP`, `updates_ui.rs`, and the dialog-unavailable message in
  `file_dialogs.rs`). Files are still picked through `host.files()`, which `@progate/browser-word` fills with
  BrowserOS's own file dialog. Upstream's WASI-only `system_offset_secs` (UTC) is removed from
  `crates/engine/src/cmd.rs`, since WASI and BrowserOS take the native one (chrono's local zone).
- **craft-libs and egui come from Progate's forks in `@progate/browser-word`** (Progate/craft-libs and Progate/egui,
  branch `browseros-wordcraft`), which narrow `target_arch = "wasm32"` the same way.
- **`sys-locale`'s `js` feature is for the web build only** (`crates/ui-egui/Cargo.toml`). On WASI it calls
  wasm-bindgen imports that don't exist. The interface language comes from `WORDCRAFT_LANGUAGE` there.
- **`parking_lot_core` waits with std's park / unpark on WASI** (`browseros/crates/parking_lot_core`, patched in
  through `[patch.crates-io]`). Upstream's wasm thread parker panics as soon as a lock is contended unless the
  nightly feature is on; the std of `wasm32-wasip1-threads` implements park / unpark with
  `memory.atomic.wait32` / `notify`, so `thread_parker/wasi.rs` waits on that. The rest is crates.io's 0.9.12.
- **The community links can be turned off** (`wordcraft_ui_egui::set_community_links(false)`): the Discord button
  in the title bar, the File sidebar entry, Help › Community Discord and its keytip, the About dialog's link and
  the Options checkbox; `ui.discord` then fails.
- **The Japanese interface works without a craft-i18n checkout** (`browseros/i18n`, read by `crates/ui-egui/build.rs`).
  Upstream embeds its catalogs from `CRAFT_I18N_DIR` (storytold/craft-i18n) and is English only without it, which a
  build from the git dependency is. `browseros/i18n/locales/ja` is craft-i18n's Japanese at the commit in
  `craft-i18n.rev`, used when `CRAFT_I18N_DIR` is unset; `browseros/i18n/ja.tsv` holds our own rows (Word's Japanese
  wording, strings craft-i18n has no Japanese for) and goes before the locale's `wordcraft.tsv` either way, replacing
  its rows for the same text. When `craft-i18n.rev` moves, copy that commit's `locales/ja/{common,wordcraft}.tsv` here.
- **Text written into documents follows the interface language** (`Session::text_lang`, `Session::localized`): with
  the Japanese interface a table of contents' title is 目次, captions are 図・表・数式, a new chart's title and series
  are グラフ タイトル and 系列 1, and the index, bibliography and table of authorities get Word's Japanese titles. The
  CLI reads `WORDCRAFT_LANGUAGE`, else the locale variables.
- **Different Odd & Even pages draw an even page from the even header and footer alone** (`layout/src/headers.rs`,
  `table_flow.rs`), as Word does; upstream falls back to the default (odd) one.
- **`wordcraft-cli layout <file>`** prints where each body paragraph lands (page and rectangle), for the course checks.
- **Temporary names don't use the process id on WASI** (`engine/src/io/safe_save.rs`). `std::process::id` panics
  there; the safe save stays collision-free through `create_new` and its retry. (Upstream now ignores the unsupported
  `fchmod` on its own, so our WASI guard for that is gone.)

- **Pages render on the calling thread on any wasm** (`crates/render/src/lib.rs`, `default_threads`): the render
  thread count is 0 for `target_arch = "wasm32"`, not only for the web. On BrowserOS (`wasm32-browseros-linux-musl`)
  `available_parallelism` reports the host's cores, and every render would start a new `vello_cpu` pool of that many
  threads, each a Web Worker that takes tens of milliseconds to start.
- **`RenderSettings` without `Default`** (`render_settings`, also in `context_pool.rs`): vello_cpu's `RenderSettings::default()` asks
  `available_parallelism` for a thread count on every call, which on Linux reads cgroup files. The renderer builds its
  settings itself, so a frame no longer pays for that only to override it.

## Keeping up with upstream

Merge upstream `main` into `browseros` (no rebase). The `cfg` change is mechanical: over `crates/` and `apps/`, every
`target_arch = "wasm32"` that isn't already `all(target_arch = "wasm32", target_os = "unknown")` (or upstream's own
`all(target_arch = "wasm32", not(target_os = "unknown"))`) becomes the former, except `render::default_threads`, which
stays on any wasm, and the updater and native dialogs above. An upstream item for `all(target_arch = "wasm32",
not(target_os = "unknown"))` that duplicates a native one is removed, because the narrowed native one already covers
WASI. When upstream moves its craft-libs or storytold/egui pin, move Progate/craft-libs and Progate/egui's
`browseros-wordcraft` to the same commits (→ their `browseros/README.md`). The rest is the list above.

## License

As the rest of WordCraft (MIT OR Apache-2.0). `browseros/crates/parking_lot_core` keeps its own license
(MIT OR Apache-2.0, see its `LICENSE-*`).
