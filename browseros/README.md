# WordCraft on BrowserOS

This branch builds WordCraft for [BrowserOS](https://github.com/Progate/packages/tree/main/packages/browser-os)
(`wasm32-wasip1-threads`). The window, input and CPU painting live in `@progate/browser-word`; this fork only
holds what the WordCraft crates need to build and run there.

## Changes

- **`cfg(target_arch = "wasm32")` means the web build.** Every such `cfg` in `crates/` and `apps/` became
  `cfg(all(target_arch = "wasm32", target_os = "unknown"))`. The web build (wasm-bindgen, `js-sys`, the browser's
  storage and clock) stays as it was; on WASI the crates take the native path (`std::fs`, `std::time`, threads),
  as they do on Linux.
- **`sys-locale`'s `js` feature is for the web build only** (`crates/ui-egui/Cargo.toml`). On WASI it calls
  wasm-bindgen imports that don't exist. The interface language comes from `WORDCRAFT_LANGUAGE` there.
- **`parking_lot_core` waits with std's park / unpark on WASI** (`browseros/crates/parking_lot_core`, patched in
  through `[patch.crates-io]`). Upstream's wasm thread parker panics as soon as a lock is contended unless the
  nightly feature is on; the std of `wasm32-wasip1-threads` implements park / unpark with
  `memory.atomic.wait32` / `notify`, so `thread_parker/wasi.rs` waits on that. The rest is crates.io's 0.9.12.
- **The built-in file browser can be the file dialog** (`Services::builtin_file_dialog`). BrowserOS has no system
  dialog; Open, Save As and Insert › Pictures show the built-in browser without the "system dialog isn't
  available" note, and it lists BrowserOS's own file system.
- **The community links can be turned off** (`WordApp::community_links`): the Discord button in the title bar,
  the File sidebar entry, Help › Community Discord, the About dialog's link and the Options checkbox.
- **Noto Sans JP (as Google Fonts ships it) is a Japanese interface font candidate**
  (`opentype/noto/NotoSansJP-Regular.otf`), which `@progate/browser-word` installs under `/usr/share/fonts`.
- **Temporary names don't use the process id on WASI** (`engine/src/io/safe_save.rs`, `proof/src/lib.rs`).
  `std::process::id` panics there; the safe save stays collision-free through `create_new` and its retry.
- **Saving over an existing document doesn't copy its mode on WASI** (`engine/src/io/safe_save.rs`). WASI preview 1
  has no file modes, so `File::set_permissions` (`fchmod`) always fails with ENOSYS and every Ctrl+S on an opened
  file failed with "Function not implemented (os error 52)". New documents never took that path.

- **Pages render on the calling thread on any wasm** (`crates/render/src/lib.rs`, `default_threads`): the render
  thread count is 0 for `target_arch = "wasm32"`, not only for the web. On BrowserOS (`wasm32-browseros-linux-musl`)
  `available_parallelism` reports the host's cores, and every render would start a new `vello_cpu` pool of that many
  threads, each a Web Worker that takes tens of milliseconds to start.
- **`RenderSettings` without `Default`** (`render_settings`): vello_cpu's `RenderSettings::default()` asks
  `available_parallelism` for a thread count on every call, which on Linux reads cgroup files. The renderer builds its
  settings itself, so a frame no longer pays for that only to override it.
- **AutoSave works like Microsoft 365 with a OneDrive document** (`crates/ui-egui/src/lib.rs`). The host calls
  `WordApp::set_autosave_default(true)`: AutoSave is then on by default, and the document the host opened before
  the first frame (and whatever it is saved as) is written a couple of seconds after editing stops, without a first
  Save. Files opened later from File › Open, untitled documents (until Save As) and formats that can't keep everything
  are not written. The learner's choice on the title-bar switch is kept in `ui.json` (`autosave`) and wins over the
  default. Save As first writes pending changes to the old file, then only to the new one. `WordApp::flush_autosave`
  writes what is pending right away for the exercise page's judge, and refuses with a Japanese reason while a dialog
  that holds saving (passwords, mail merge, rename, Save Changes), a file dialog or an IME composition is open.
  Documents Word opens read-only (`_MarkAsFinal`, a password to modify or read-only recommended in
  `w:writeProtection`, read by `wordcraft_docx::read_only_marks`) are not autosaved; Ctrl+S still saves them and
  keeps the marks. Consecutive autosaves are spaced at least 5 s apart, or ten times as long as the last save took.
  A failed autosave stops AutoSave for the document (not the switch): `flush_autosave` tries again and resumes it, or
  returns why it couldn't write. Before each autosave the file's size and modification time are compared with what
  WordCraft last read or wrote; when another process (the same file open in another window) changed it, AutoSave
  stops instead of writing the older contents over it, and says so. Ctrl+S still overwrites it and resumes AutoSave.
  The stamp lives in the engine (`Session::disk_stamp`): opening takes it from the opened file before reading it,
  `file.save` with `ifUnchanged` builds and writes the new file first and compares right before replacing (the gap
  can't be closed on WASI, which has no file locks), the stamp of a save comes from the written file itself, and a
  rename moves the stamp's path without re-reading the file.
- **The app's display name can be set by the host** (`wordcraft_doc::set_app_name`, re-exported as
  `wordcraft_engine::set_app_name`; default `WordCraft`). BrowserOS sets it at start-up so learners never see the
  upstream name: the window title, dialogs, status bar, Options, tooltips and error messages take it from
  `app_name()`, and the catalogs carry it as `{app}` (filled after translation, `tla!`). Saved files name it as the
  creating application (docx `Application`, ODT/HTML/RTF generator, PDF creator and producer, LaTeX header), and the
  default author is "{app} User". When the name isn't the upstream one, About shows only the name and version (no
  team, site, source, licence line or contributor tabs). Tests scan every catalog and the interface code for upstream
  names written out.

## License

As the rest of WordCraft (MIT OR Apache-2.0). `browseros/crates/parking_lot_core` keeps its own license
(MIT OR Apache-2.0, see its `LICENSE-*`).
