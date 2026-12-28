# Changelog

All notable changes to **FileConverter-rs** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

## [0.13.2] - 2026-12-28

### Fixed
- **PowerPoint (`.pptx`) to `.pdf` conversion failure ([#3](https://github.com/SV-stark/FileConverter-rs/issues/3)).** Switched PowerPoint COM automation from `$doc.ExportAsFixedFormat(..., 2)` (which failed in PowerShell with a type conversion error on the format enum argument) to `$doc.SaveAs(..., 32)` (`ppSaveAsPDF`) in both single and batch conversion paths.

### Changed
- Updated `Cargo.lock` dependencies to the latest compatible versions.

## [0.13.1] - 2026-12-17

### Changed
- Upgraded `ebook-rs` from `0.21.2` to `0.22.0`.

## [0.13.0] - 2026-12-17

### Added
- **New conversion formats & default presets** (`file_converter_core`, `Settings.default.xml`):
  - Added **Audio** outputs `M4a` (AAC in MP4 container), `Opus` (`libopus`), and `Aiff` (`pcm_s16be`).
  - Added **Video** output `Mov` (H.264/AAC) and **Video → Animated WebP** (`libwebp`).
  - Added **Image** outputs `Bmp`, `Tiff`, and `Tga` using native `image` crate encoders.
  - Added default presets for `Compress Pdf`, `To Mov`, `To Webp (from Video)`, `To M4a`, `To Opus`, `To Aiff`, `To Bmp`, `To Tiff`, `To Tga`, `To Jxl`, and `To Epub`.
- **Expanded CLI conversion & discovery options** (`file_converter_bin`):
  - Added `-o, --output-dir <DIR>`, `-j, --jobs <N>`, `--hw-accel <auto|off|cuda|amf|qsv>`,
    `--dry-run`, `--no-clipboard`, `--json`, `-q, --quiet`, and `-v, --verbose`
    to both `convert` and top-level `--preset` invocations.
  - Added `--headless` to top-level `--preset` and `--input-files` to `convert`
    for full flag parity.
  - Added `list-presets --for <EXT_OR_FILE>` to filter applicable presets and
    `list-presets --json` for machine-readable output.
  - Added Windows wildcard expansion (`*` / `?`) for CLI input paths and
    additional Windows slash/single-dash argument normalizations.
  - Added unit tests covering CLI argument parsing, normalization, wildcard
    expansion, `--output-dir` template rewriting, and `--for` filtering.

### Changed
- **Slint GUI redesign** (`file_converter_bin/ui`):
  - Replaced the floating card-in-card layout with an edge-to-edge split-pane workbench, flush header bar with segmented tab strip, neutral zinc/slate surface hierarchy, category-soft format badges, flat section headers in the preset editor, and custom animated `UiProgressBar` controls.

### Fixed
- **CLI exit codes & logging hygiene:** Invalid arguments and missing inputs now
  exit with code `2`, and failed `list-presets`, `register`/`unregister`, or
  headless conversion runs exit with code `1` instead of `0`. Logs are routed
  to `stderr` at `WARN` level by default so `--json` and headless `stdout`
  remain clean.

## [0.12.0] - 2026-12-09

### Added
- **Expanded `ebook-rs` format support.** Wired `pdb`, `pmlz`, `rb`, `tcr`,
  `opf`, `adoc`, `asciidoc`, `org`, `rst`, `tex`, and `latex` into
  `types::EBOOK_DOCUMENT_EXTENSIONS` and `get_file_category`, and added all
  20 eBook/markup extensions (`epub`, `mobi`, `azw`, `azw3`, `kfx`, `fb2`,
  `cbz`, `kepub`, `lit`, `pdb`, `pmlz`, `rb`, `tcr`, `opf`, `adoc`,
  `asciidoc`, `org`, `rst`, `tex`, `latex`) to the eBook presets in
  `Settings.default.xml`.
- **Total GitHub downloads badge** added to `README.md`.
- **Unit tests** for FFmpeg progress parsing (`size=N/A`, 2+ hour durations)
  and Office `PROGRESS:` stage parsing.

### Changed
- **Cleaner error API.** Marked `FileConverterError` as `#[non_exhaustive]` and
  unified `quick_xml::DeError` / `quick_xml::SeError` under
  `FileConverterError::Xml(String)`.
- **MSVC C11 build config.** Added `.cargo/config.toml` with `/std:c11` for
  Windows MSVC targets so `libdeflate-sys` 1.27.0 compiles out of the box with
  MSVC `v145` (`14.52+`), and updated `libdeflater` / `libdeflate-sys` to
  `1.27.0`.
- Deduplicated `usvg` SVG parsing into `image::parse_svg_data`.

## [0.11.2] - 2026-12-09

### Fixed
- **Hidden console window for child processes.** Added `CREATE_NO_WINDOW`
  (`0x0800_0000`) via `path_helpers::hide_console_window` when spawning console
  child executables (`ffmpeg.exe`, `powershell.exe`, `typst.exe`) from the GUI
  process, preventing a black `cmd` window from flashing or staying open during
  context-menu conversions.
- **Live conversion progress updates.**
  - Fixed `ffmpeg::PROGRESS_RE` requiring numeric `size=` before `time=...`,
    which caused FFmpeg outputs with `size=N/A` to stay at `0%` until
    completion. Added an initial `2%` update once `Duration:` is parsed.
  - Added stage progress reporting (`15%` starting app, `40%` opening
    document, `75%` exporting PDF, `95%` closing app) for PowerShell/Office
    COM conversions (`Word`, `Excel`, `PowerPoint`), scaled to `0%–50%` when
    followed by image rasterization.

### Dependencies
- Updated workspace dependencies to latest compatible and semver-major
  versions (`compact_str` 0.10, `ebook-rs` 0.21, `hayro` / `hayro-interpret`
  0.10, `jiff` 1.1, `lopdf` 0.48, `oxipng` 10.2, `parking_lot` 0.13,
  `pulldown-cmark` 0.13, `quick-xml` 0.42, `resvg` / `usvg` 0.51, `sha2` 0.11,
  `slint` 1.19.1, `strum` 0.28, `windows` / `windows-core` 0.101.0, `winreg`
  0.56, `zip` 9.9.0, `ureq` 3.6.0, `wgpu` 30.0.2).

## [0.11.1] - 2026-11-08

### Explorer right-click menu (quick conversion without opening the app)
- **Leftover entries removed.** Older versions registered a flat
  "File Converter" verb (`*\shell\FileConverter`, also under
  `AllFilesystemObjects`, `Directory`, `Drive` and `Folder`) whose command was
  `file_converter_bin.exe -settings`. It sat above the real preset menu, so
  right-clicking a PDF and choosing "File Converter" opened the full settings
  window instead of offering "To Png (paged)". Registering now deletes every
  File Converter menu key under both `HKLM\Software\Classes` and
  `HKCU\Software\Classes` before writing the single
  `*\shellex\ContextMenuHandlers` handler (C# parity: all files). The unused
  property-sheet handler, which loaded the DLL into every Properties dialog, is
  no longer registered.
- **Same menu as the C# original.** Presets that fit only part of a mixed
  selection are now listed greyed out instead of hidden; the menu appears when
  any selected file type has a preset. Each file type is checked once, so
  selecting thousands of files costs the same as selecting one.
- **Preset folders fixed.** Slashes inside brackets no longer split a name, so
  "To Pdf (from Markdown/Typst/EPUB)" is one item, not the folders
  "To Pdf (from Markdown" > "Typst" > "EPUB)" (menu and settings list).
- **GDI handle leak fixed.** `MIIM_BITMAP` does not hand the bitmap to the
  menu, so the per-item bitmaps created on every right-click leaked inside
  explorer.exe. Icons are now created once per process (and freed when the DLL
  unloads): the app icon on "File Converter", folder icons on sub-menus,
  rounded category badges on presets and a gear on "Configure presets...".
  200 simulated right-clicks: 0 GDI objects leaked, ~2 ms each.
- The converter next to the DLL is preferred over a stale `AppPath` value, so
  an old install can no longer be launched by a newer menu.
- `GetCommandString` returns `E_NOTIMPL` instead of `S_OK` with an unfilled
  buffer.

### Settings window
- Preferences → "Explorer right-click menu" now shows whether the menu works
  (ready / not added / broken / old leftover entry / using another copy) with
  a matching button ("Add to the menu", "Repair the menu", "Add again"). It
  waits for Windows' permission prompt and regsvr32 to finish and reports the
  real outcome (declined prompt, load failure, success) instead of
  "accept the prompt to finish". A broken menu is announced when the window
  opens.

### Security
- **`zip` 4.6.1 → 9.4.2** and **`ebook-rs` 0.16.6 → 0.18.0**, closing 1 critical,
  3 high and 1 moderate advisory: a ZIP64 size overflow that allowed a denial
  of service (now fixed in 9.0.5), an arbitrary-file-write outside the
  extraction directory caused by lexical symlink validation, unbounded
  symlink-target handling that could abort or exhaust memory, and an AES entry
  HMAC authentication bypass on premature EOF.
- Dependabot could not raise these on its own: `ebook-rs` 0.16.x requires
  `zip ^7`, which caps the graph at 7.4.0 — below the 9.0.5 fix — so every
  "cargo in /. for zip - Update" run ended with `security_update_not_possible`.
  `ebook-rs` 0.18 requires `zip ^9.1`, so both were bumped together.
- `ZipFile::name()` is fallible in `zip` 9 (it rejects entries whose local and
  central headers disagree). FFmpeg extraction now skips such an entry instead
  of failing the whole download.
- EPUB conversion re-verified end to end against the new `ebook-rs`/`zip`
  stack on a real 137 KB EPUB (14 sections, ~169 KB of extracted text).

### CI
- `actions/checkout` 4 → 7 and `actions/cache` 4 → 6, clearing the
  "Node.js 20 is deprecated" runner annotations.
- `dtolnay/rust-toolchain` stays pinned at 1.99.0 on purpose: with
  `-D warnings`, a new stable release can fail an unchanged tree through newly
  added lints.

---

## [0.11.0] - 2026-11-08

### Settings window redesign (UI and ease of use)
- Kept Slint (no framework switch needed); the window was reorganised into
  **Presets**, **History**, **Preferences** and a new **About** page, and its
  minimum width dropped to fit 1366x768 laptops.
- Fixed text boxes, drop-downs and switches drawing white-on-white when the
  app theme differed from the Windows theme (the Fluent palette now follows
  the app theme), and icons that sat too high in tabs and buttons.
- **Unsaved changes** badge with **Discard**; Save is only active when there
  is something to save, **Ctrl+S** saves, and closing with unsaved changes asks
  first. Converting from the window saves pending edits first (the converter
  reads the settings file).
- Presets that would break the right-click menu (empty or duplicate name,
  double quotes, empty output name) are flagged in the editor and block Save.
- Preset editor in sections: name + **folder** field (folders = menu
  sub-menus), output **format drop-down** of every format, file-name shortcuts
  with a live example per format and a tag reference, input-type shortcuts
  (**+ Audio / + Video / + Images / + Documents**) that only add compatible
  types, and a warning for listed types the format can't be made from.
- Option lists longer than four (e.g. video encoder speed) are drop-downs with
  a "Default" entry; clicking a selected chip resets it to the default.
- Preset list: colour-coded by kind, folder shown, **move up/down** buttons
  (menu order), duplicates land next to the original, delete asks first,
  "Restore built-in presets" adds back missing defaults.
- History: search, All/Converted/Failed filter, open the file or show it in
  Explorer, **Clear history**.
- Preferences grouped Windows-11 style with switches; new **Theme** choice
  (Follow Windows / Light / Dark), Explorer menu add/remove (both elevated now;
  removing used to run without admin rights and silently fail), **Check now**
  for updates, open the settings folder.
- Messages appear as a toast that fades after five seconds instead of a
  permanent status bar.
- Dropping files selects a preset that can convert them when the current one
  can't; "Convert files..." converts straight away.
- Native dialogs are owned by the settings window (modal, centred), and the
  drag-and-drop hook finds the window by process and title (the old fallback
  could attach to a hidden helper window).
- Toggling the theme writes only the theme, never unsaved preset edits.

### Progress window
- **Show** button on each converted file; **Retry failed** re-runs failed and
  canceled files with the same preset.
- The "some files were not converted" line is set once instead of every
  100 ms (it used to overwrite messages such as "Copied 3 files"), and the
  update timer goes idle once the batch is over.

### Parity with the C# original
- Explorer menu: always a single **File Converter** entry; preset folders
  (`Scale 75%/To Mp4`) are nested sub-menus and **Configure presets...** is
  always present (it used to appear only with more than five presets).
- Inputs archived by `MoveInArchiveFolder` go to **Conversion Archives**.
- Output files copy the input's **creation** time as well as access/modified.
- When the output would overwrite the input and the preset archives/deletes it,
  the input is moved aside first so the output keeps the original name (and is
  restored if the conversion fails or is canceled).
- `(d:format)` supports the full .NET date format syntax (`dddd`, `MMM`, `tt`,
  quoted text, `\` escapes, standard formats like `d`/`s`).
- `(n:i)`/`(n:c)` number the pages of a multi-page output 1..N; single outputs
  keep batch numbering (page 1 of the 2nd file used to be "2 of N").
- Settings load leniently: missing values get the original's defaults (auto
  thread count, update check on, 3 s exit delay clamped to 0-10), legacy
  `Bitrate`/`Encoding` keys are renamed, input types are lower-cased.
- The progress window only auto-closes when **every** file succeeded.
- Presets import/export through file pickers in the C# `<Presets>` format
  (full settings files can be imported too).
- Preferences now expose simultaneous conversions, hardware acceleration,
  update check and the auto-close delay.

### Faster
- Progress rows are updated in place (no model rebuild every 100 ms) and both
  the job list and history list are virtualised.
- History is written once per batch instead of once per file.
- Jobs run in list order on a fixed worker set; no per-batch thread pool.
- The engine choice (file sniffing) is computed once per job.
- The shell extension parses the built-in presets once per Explorer process and
  caches the merged settings until the user file changes.

### Easier / more robust
- Progress window: per-file destination, elapsed and remaining time, full error
  text, batch ETA, percentage in the title bar, **Cancel all**, auto-close
  countdown with **Keep open**, and the title-bar X no longer kills running
  conversions.
- A crash inside one engine fails that file only instead of the whole batch.
- Unknown preset / unreadable settings show an error dialog instead of nothing.
- CLI output (`list-presets`, `convert --headless`) appears in the terminal.
- Settings are saved atomically; large drag-and-drop batches use a list file.

## [0.10.1] - 2026-10-04

### Added - per-preset conversion settings editor (Preset Studio)

The conversion engines have always read their tuning from free-form keys in
`ConversionPreset::settings` (bitrate, quality, scale, rotation, frame rate,
encoder speed, JPEG/OxiPNG level, PDF DPI, loudness normalisation, custom FFmpeg
arguments), but **nothing in the UI could write them**. Every preset shipped with
fixed, untunable values.

The Preset Studio now has a **Conversion Settings** card that renders exactly the
settings that are meaningful for the selected preset's output format, grouped
(Audio / Video / Image / PDF / Advanced), each with a label and a hint:

- Free-form values get a text field; clearing it removes the key so the engine
  default applies again (rather than persisting an empty value).
- Enumerated values (booleans, rotation, MP3 VBR/CBR, WAV sample depth) get
  clickable chips.
- A **custom key** escape hatch accepts any other key, validated to identifier
  characters, so nothing is unreachable.
- Keys already stored on a preset that have no descriptor are shown as removable
  "custom" rows, so a preset can never silently lose a setting on the next save.
- The card follows the target format: switching format rebuilds the row list, and
  format-specific keys (`JpegQuality`, `AudioEncodingMode`) never appear on
  formats that ignore them.

Descriptor data lives in `file_converter_core::types::preset_setting_keys` so it is
unit-tested rather than being duplicated in the `.slint` file.

### Fixed - UI

- **The "Move to Recycle Bin" button did nothing.** It sent the string
  `Recycle`, which is not an `InputPostConversionAction` variant (`None`,
  `MoveInArchiveFolder`, `Delete`), so `parse` failed and the click was silently
  discarded. The button is now **Move to Archive Folder** - the real variant -
  which also makes `MoveInArchiveFolder` reachable for the first time.
- **"Save" and "Shell Integration" were off-screen.** The header used
  `alignment: space-between`, which pins the action buttons to the far right of a
  container that can be wider than the window, so at the default size both buttons
  were clipped away and unreachable. The header is now start-aligned, which keeps
  them next to the tabs at any window size.
- **The right-hand edge of every field in the Preset Studio was clipped.** A Slint
  `ScrollView` reports its content's minimum width as its own, and several rows
  (8 format chips, 3 template chips, 3 post-action buttons) plus a 130px label
  column added up to more than the pane had, so the pane grew past the window and
  the studio silently truncated its right side with no way to scroll to it. Fixed
  by capping the ScrollViews' minimum width, giving the static chips explicit
  widths, and removing the label-column indent from the chip rows.
- **The preset list subtitle dictated the sidebar width.** `overflow: elide` only
  affects painting - the `Text` still reported the full extension list as its
  minimum width, inflating the declared 320px sidebar to ~400px and stealing space
  from the studio pane. It is now capped with `max-width`.
- **Staging many files could blow up the layout.** The dropzone subtitle embeds a
  comma-joined list of every staged file name with no wrap, so its minimum width
  grew with the selection. It now wraps.
- **The theme choice was discarded on exit.** The toggle worked for the session
  (the `.slint` side flips the property) but `on_toggle_theme` was an empty
  closure, so the preference was re-derived from the Windows registry on every
  launch and a user who preferred the opposite of their system theme could never
  keep it. The choice is now stored in `Settings.dark_mode` (`None` = follow the
  system theme) and written immediately, since the progress window has no Save
  button.
- Default window size raised to 1280x760 (min 1180x620) so the studio fits
  without horizontal clipping.

### Fixed - settings persistence

- **An empty element could make `Settings.user.xml` unloadable.** `dark_mode` is
  an `Option<bool>`; quick-xml writes `None` as an empty `<DarkMode />`, which then
  fails to deserialize with `InvalidBoolean("")`. Caught by the existing
  save/reload round-trip test. `skip_serializing_if` keeps the element out
  entirely, and the round-trip test now covers `None`, `Some(true)` and
  `Some(false)`.

### Fixed - Explorer context menu (shell extension)

Found by a line-by-line audit of `file_converter_shell`. The COM extension is
loaded *inside* `explorer.exe`, which made several bugs far more severe than they
would be in a standalone process.

- **Concurrent right-clicks converted the wrong files (`lib.rs`).**
  The large-selection input list was written to
  `file-converter-input-list-<pid>.txt`. Inside Explorer the PID is always
  `explorer.exe`'s, so every invocation used the *same* path and `File::create`
  truncated the previous list — two right-clicks within seconds of each other
  silently converted the first selection with the second preset. The file is now
  uniquely named and created with `create_new`, so it is never truncated and a
  pre-planted file is never followed.
- **Paths with leading/trailing spaces were corrupted (`main.rs`).** The
  newline-delimited input list was read back with `line.trim()`, which also ate
  spaces that are legal in Windows paths (`C:\My Files\ a.png`) and converted a
  non-existent file. Only the line terminator is stripped now.
- **Out-of-range menu command IDs (`lib.rs`).** The guard
  `if _idcmdlast >= idcmdfirst && (idcmdfirst + needed > _idcmdlast)` short-circuited
  to `false` when the shell had reserved no ID range, so the fall-through path
  emitted IDs belonging to the next handler. The guard now also uses checked
  addition, and the reported item count is the number of items actually inserted.
- **USER menu handle leak (`lib.rs`).** The popup menu handle leaked on the
  failed-insertion path, on every context-menu display inside explorer.exe. It is
  now released by a guard unless ownership transfers to the menu.
- **Registration always reported success (`lib.rs`).** Every
  `create_subkey`/`set_value` result was discarded and `DllRegisterServer`
  returned `S_OK`, so `regsvr32` reported success even when nothing was written.
  Failures are now logged and reported as `E_FAIL`, and a stale `Directory`
  association that offered all 79 presets for a folder selection was dropped.
- **A relative path could be written to the registry (`lib.rs`).** If the module
  path could not be determined, the association loop wrote
  `"file_converter_bin.exe" "%1"`, which Explorer resolves against
  `%WINDIR%`. Registration now aborts instead of writing a relative command.
- **The modern verb silently did nothing (`lib.rs`).** `IExplorerCommand::Invoke`
  discarded the spawn result and returned `S_OK`, and `GetState` reported
  `ECS_ENABLED` without checking that the binary exists. Both now surface the
  real failure and hide the verb when it cannot run.
- **Empty paths made every preset appear compatible (`lib.rs`).** The
  `DragQueryFileW` fill result was unchecked, so a failed query pushed an empty
  path; because extensionless paths are treated as compatible, one such entry
  made all 79 presets show for an unrelated selection. Fill failures are now
  skipped, `size + 1` no longer overflows, and non-file items (folders) are
  filtered out.
- **Allocations inside `DllMain` (`lib.rs`).** `dbg_log!` (which formats) ran under
  the loader lock, where a panic would abort `explorer.exe`. Diagnostics were
  removed from `DllMain` and `DisableThreadLibraryCalls` is now called.
- **Miscellaneous (`lib.rs`):** `LockServer(FALSE)` no longer underflows the lock
  count to `u32::MAX` (which pinned `DllCanUnloadNow` at `S_FALSE` forever);
  `CreateInstance` now nulls its out-parameter on failure as COM requires;
  `GetModuleFileNameW` results are truncated at the first NUL (a truncated path
  previously embedded a U+0000 and failed every `exists()` check).

### Fixed - core

- **The Cancel button did nothing until the job finished (`scheduler.rs`).**
  `cancel` only flipped a status flag; no engine ever polled it, so aborting a
  long video conversion had no effect until FFmpeg exited. Cancellation is now
  cooperative — polled between FFmpeg passes (so multi-pass jobs such as video to
  GIF abort before the second pass) — and a job cancelled mid-run is reported as
  `Canceled` rather than as a failure with a confusing message.
- **A panic in the progress timer (`main.rs`):** `slint::quit_event_loop().unwrap()`
  ran inside a Slint timer callback; it no longer panics.

### Fixed - CI reliability
- **A floating `stable` toolchain broke an unchanged tree** (`.github/workflows/`).
  `dtolnay/rust-toolchain@stable` combined with `RUSTFLAGS: -D warnings` means any
  new release can fail the build purely through newly added lints. Rust 1.99
  renamed `Atomic::fetch_update` to `try_update`, so the previous commit's
  `LockServer` fix became a deprecation warning and therefore a CI failure with no
  source change at all. Both workflows now pin `1.99.0`, and `LockServer` uses
  `compare_exchange` so it depends on neither spelling. Verified by running the
  exact CI sequence (fmt, clippy `-D warnings`, build, tests) on 1.99.0.

### Notes

- `cargo fmt` was not applied before the v0.10.0 tag, so the CI workflow failed on
  `main` (formatting only - clippy, the build and all tests passed). Fixed in the
  commit immediately after the tag.
- Verified for this round: `cargo fmt --check`, `cargo clippy --workspace
  --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` all
  pass (40 tests, 6 new), and the UI was checked by rendering the real window
  before and after. Synthetic mouse input does not reach the app in the build
  environment, so the click-through path (chip click -> callback ->
  `Settings.user.xml`) could not be exercised end-to-end; its validation logic is
  unit-tested instead.
- Slint 1.9 has no `FlowLayout`, and `horizontal-stretch` is not honoured for
  layout children in this version, so chip rows use explicit widths and
  `preset_setting_keys` demotes any choice list longer than four to free text (a
  `debug_assert` guards the invariant).

---

## [0.10.0] - 2026-10-03

### Fixed - conversions other than PDF

A full preset x input-type matrix was used to drive these fixes. Every case now
passes except `To Ogv`, which requires the `libtheora` encoder (absent from
minimal FFmpeg builds; the app now reports that explicitly instead of failing
with `Error selecting an encoder`).

- **Text/markup documents were routed to the image engine** (`scheduler.rs`, `doc_convert.rs`):
  `.txt`, `.html`, `.csv`, `.json`, `.log` and `.rtf` fell through to the raster
  pipeline and failed with `Failed to load image from memory map ... Format(Unknown)`
  for every output type. They now have a dedicated `JobEngine::TextDocument`
  engine that produces PDF, plain text, HTML, or a rasterised A4 document page.
- **Document engines ignored the requested output type** (`doc_convert.rs`):
  eBook / Markdown / Typst conversions always wrote HTML, so `To Png` on a `.md`
  file silently produced an HTML document named `....png`. All text-producing
  engines now share one `write_document_output` writer that honours
  `Pdf` / `Txt` / `Html` / raster outputs (new `Txt` and `Html` output types).
- **GIF conversion from still images** (`scheduler.rs`, `image.rs`, `ffmpeg.rs`):
  `scale` + `fps` + `palettegen` produced an *empty* palette file for single-frame
  sources, so the second pass failed with
  `Error opening input file ... fc_palette_*.png: No such file or directory`.
  Still images (and still WebP) are now encoded natively with `GifEncoder`;
  FFmpeg's palette recipe is reserved for genuinely animated input, and its
  palette pass no longer applies `fps`. The palette file is also cleaned up when
  a pass chain aborts.
- **WebM / OGV / AVI output rejected odd-sized or non-yuv420p sources** (`ffmpeg.rs`):
  `libvpx-vp9` failed with `Error while opening encoder` on GIF input. Video
  outputs now always emit an even-dimension `scale` filter plus `-pix_fmt yuv420p`.
- **ICO conversion** (`image.rs`, `scheduler.rs`): output was forced into a 256x256
  square (destroying the aspect ratio) and depended on FFmpeg's ICO muxer, which
  rejects pages larger than 256 px (`Could not write header`). ICO is now written
  natively as a multi-resolution container (16/24/32/48/64/128/256).
- **PDF input ignored scale / rotation / clamp settings** (`image.rs`):
  rendered pages skipped the transform pipeline, so `To Ico` and `Scale x%` on a
  PDF produced full-page images. PDF pages now run through the same
  `apply_image_transforms` stage as still images.
- **`preset.input_types` was never enforced** (`scheduler.rs`, `types.rs`):
  applying `Compress Png (lossless)` to a JPEG reached OxiPNG and failed with
  `Invalid PNG header detected`. `ConversionJob::validate` now rejects
  unsupported inputs with an actionable message, and the UI filter and the
  scheduler share one `is_preset_applicable_to_file` implementation.
- **Preparation failures were swallowed** (`main.rs`, `scheduler.rs`):
  `create_conversion_jobs` logged and dropped the error, so the job later failed
  with `No output path specified for job`. The reason is now stored on the job and
  reported verbatim.
- **Success was reported for outputs that do not exist** (`scheduler.rs`):
  `Done` is now only reported when every declared output file is present.
- **FFmpeg timeout could never fire** (`ffmpeg.rs`): the 1-hour watchdog was
  checked around a blocking `stderr.read()`. Progress parsing now runs on a reader
  thread with a channel timeout, so a hung FFmpeg is actually killed.
- **GIF palette temp file was deleted before use** (`ffmpeg.rs`):
  `TempPath::into_temp_path().to_path_buf()` dropped the guard immediately,
  deleting the palette path. A collision-free temp path is now generated without
  creating the file.
- **Settings window never persisted anything** (`main.rs`):
  `on_save_settings` only wrote `duration_between_end_of_conversions_and_application_exit`,
  silently discarding every preset edit and preference toggle. All mutable
  preferences are now read back from the UI and saved.
- **Preset selection used filtered row indices** (`main.rs`): selecting,
  duplicating or deleting a preset while a search filter was active operated on
  the wrong preset (and reset the filter). Rows are now mapped back through
  `PresetData.original_index`.
- **Missing Office / FFmpeg encoders produced opaque errors** (`office.rs`, `ffmpeg.rs`):
  both are now probed up-front and reported with actionable guidance.

### Changed
- **The clipboard was never actually written** (`scheduler.rs`):
  `clipboard_win::raw::set_file_list` uses its `NoClear` variant, which does *not*
  open the clipboard, so every "copy results to clipboard" call failed with
  `ERROR_CLIPBOARD_NOT_OPEN (1418)` and was silently swallowed. The clipboard is
  now opened, emptied, populated and closed explicitly.
- **Paged outputs reported the wrong total** (`scheduler.rs`, `office.rs`):
  `(n:c)` was filled with the number of *input files*, so an 8-page PDF produced
  `file 1 of 1.png` … `file 8 of 1.png`. It now reports the number of files
  produced for the current input.
- **Newly shipped presets now reach existing installations** (`main.rs`):
  presets present in the shipped defaults but missing from the user's
  `Settings.user.xml` are merged in on startup (additive only - user edits are
  never overwritten). Note that *corrected* presets that already exist under the
  same name keep the user's stored definition; use "Import Presets" or delete
  `Settings.user.xml` to pick those up.
- **Image to PDF page size** (`image.rs`): pages were one PDF point per pixel
  (a 4000 px photo became a 55 inch page). Bitmaps are now treated as 96 DPI.
- **`ImageClampSizePowerOf2`** (`image.rs`): forced a square; each axis is now
  rounded down to a power of two independently, preserving the aspect ratio.
- **`ImageScale` / `ImageRotation` parsing** (`image.rs`, `ffmpeg.rs`): accepts
  comma decimals, rejects non-finite or non-positive values, and rotation is
  normalised modulo 360 degrees.
- **New default presets** (`Settings.default.xml`): `To Text (from EPUB/Markdown)`
  now has `OutputType="Txt"` (it previously claimed `Pdf`); added
  `To Html (from EPUB/Markdown/Text)`, `To Png (from Text/Markdown/EPUB)` and
  `To Jpg (from Text/Markdown/EPUB)`; `To Pdf` and
  `To Pdf (from Markdown/Typst/EPUB)` now accept text/markup inputs.
- **Raw camera formats report a clear error** (`image.rs`): `arw`, `cr2`, `nef`,
  `psd`, `xcf`, ... return an actionable message instead of
  `Failed to decode image data`.
- **PDF pages are unpremultiplied** (`image.rs`): hayro/vello emits premultiplied
  alpha, which produced fringes on transparent PDF pages.
- **`OutputType::Jxl` keeps using FFmpeg's `libjxl` encoder** (`scheduler.rs`):
  `jxl-oxide` is decode-only, so routing JXL output to the image engine would have
  produced an unsupported-encoder error.
- **Duplicate `Settings.default.xml` files removed** (`file_converter_bin/`,
  `file_converter_shell/`): both crates embedded a stale crate-local copy
  (76 presets) while the packaged file at the repository root had drifted. The
  crates now `include_str!("../../Settings.default.xml")`, so the embedded
  presets always match what the installer and the release archive ship.
- **`--version` and `--help` no longer launch the GUI** (`main.rs`): clap's
  help/version/usage errors were treated as "invalid arguments", so asking for
  the version silently opened the settings window. They now print and exit, and
  genuine usage errors are reported on stderr with a hint.
- **`--version` is derived from the crate version** (`main.rs`): the flag was
  hardcoded to `0.9.4` and had drifted. It now uses `env!("CARGO_PKG_VERSION")`.

### Safety
- **`file_converter_core` is now free of `unsafe`.** All three
  `unsafe { Mmap::map(..) }` blocks in `image.rs` and `pdf_compress.rs` were
  replaced with owned `std::fs::read` buffers, and the `memmap2` dependency was
  dropped. The conversion engines are pure safe Rust.
- **`file_converter_bin`:** the hand-rolled `extern "system"` declarations for
  `ShellExecuteW` and `MessageBeep` were replaced with `windows` crate bindings.
  The remaining `unsafe` is limited to unavoidable Win32/COM interop (file dialog,
  window lookup, `WM_DROPFILES` subclassing, `ShellExecuteW`).

---

## [0.9.7] - 2026-09-12

### ⚡ Performance & Memory Optimization
- **Zero-Copy SIMD Image Resizing (`image.rs`):**
  - Eliminated full-image bitmap cloning (`buf.as_raw().clone()`) by passing borrowed slice references through `fast_image_resize::images::ImageRef`.
  - Used `dst_image.into_vec()` to transfer ownership of output image buffers directly without copying.
- **Header-Only Download Verification (`ffmpeg_download.rs`):**
  - Eliminated reading the entire ~100MB `ffmpeg.exe` binary into memory during integrity validation, replacing it with filesystem metadata size check and a 2-byte stream read of `b"MZ"`.
  - Replaced heap-allocated 64KB vector with a fixed stack buffer for SHA-256 computation.
- **Fast Path Template Formatting (`path_helpers.rs`):**
  - Guarded all token replacements (`(path)`, `(p)`, `(F)`, `(O)`, `(I)`, `(d:)`, `(n:i)`, etc.), eliminating redundant Windows Registry queries and uppercase string allocations unless the respective tokens are present in the template.
- **Rayon Global Thread Pool Reuse (`scheduler.rs`):**
  - Reused Rayon's global thread pool whenever job concurrency matches the system thread pool, avoiding thread pool construction and teardown overhead per conversion batch.
- **Zero-Allocation Version Comparison & Document Streaming (`update_check.rs`, `doc_convert.rs`):**
  - Replaced heap-allocated `Vec<u32>` version vectors with an iterator-based comparison pipeline.
  - Eliminated intermediate vector allocations during plain text wrapping and page chunking.

### 🛡️ Safety & Reliability
- **Rust 2024 Safety Invariants & Annotations:**
  - Added comprehensive `// SAFETY:` rationale above all `Mmap::map` memory-mapped I/O blocks across PDF and image rasterization (`image.rs`, `pdf_compress.rs`).
  - Added safety invariant annotations for Win32 API calls (`ShellExecuteW`, `MessageBeep`, `CreateBitmap`, `DragQueryFileW`).
  - Encapsulated GDI category icon generation within a safe function with internal safety comments.
- **Windows COM RAII Cleanup (`main.rs`):**
  - Wrapped `CoInitializeEx` with `scopeguard::guard` to guarantee `CoUninitialize()` is invoked on all return paths in file dialogs.
  - Converted runtime wide-string allocations to compile-time `windows::core::w!` literals.
- **Standardized Error Casing (`error.rs`):**
  - Updated all `FileConverterError` messages to lowercase without trailing punctuation according to standard Rust conventions.

---

## [0.9.6] - 2026-09-08

### 🎨 GUI & Architecture
- **Slint GUI Overhaul & Theme Support:**
  - Redesigned user interface with Fluent Design styling, dark/light theme switching, and live format studio controls.
  - Embedded local `Settings.default.xml` and refined package metadata for crate distribution.

---

## [0.9.5] - 2026-09-03

### 🛡️ Security, Reliability & Critical Fixes
- **PowerShell Injection & COM Leak Elimination (`office.rs`):**
  - Switched Office conversion execution to UTF-16LE Base64 `-EncodedCommand`, preventing command injection via special characters (`;`, `$`, quotes) in filenames.
  - Wrapped COM script automation in `try/finally` blocks ensuring `$doc.Close(0)` and `$app.Quit()` always execute, eliminating orphaned `WINWORD.EXE`, `EXCEL.EXE`, and `POWERPNT.EXE` background processes.
- **Panic Prevention on Worker Execution (`scheduler.rs` & `path_helpers.rs`):**
  - Replaced direct unchecked `output_file_paths[0]` indexing with safe extraction, returning clear errors instead of worker thread panics.
  - Replaced byte slicing with UTF-8 boundary safe `rfind('.')` in `generate_file_path_from_template`, preventing panics when processing non-ASCII or multi-byte filenames.
  - Updated `RE_VALID_PATH` regex to accept relative paths alongside absolute Windows and UNC paths.
- **Collision & Hijack Hardening (`ffmpeg.rs`, `ffmpeg_download.rs`, `main.rs`):**
  - Replaced predictable filenames (`{stem} - palette.png`, `ffmpeg_temp.zip`) with cryptographically secure temporary files via `tempfile::Builder`.
  - Replaced `cmd /c start <url>` with Win32 `ShellExecuteW`, restricted to `http(s)://` protocols.

### 🎨 GUI & UX Architecture Improvements
- **Preset Customization Persistence (`main.rs`):**
  - Wired `edit_output_type` and `edit_post_action` in `on_preset_field_changed` so user changes to output type and post-conversion action persist reliably.
  - Guarded pending file clearance to prevent silent file drop discards when presets are unselected.
  - Synchronized `exit_delay_seconds` on dashboard initialization and save.
- **Live Preset Search (`appwindow.slint`, `main.rs`):**
  - Connected the preset search bar to a reactive `search_query_changed` callback, enabling live filtering by preset name, category, and file extensions.
- **Event Loop Decoupling (`main.rs`):**
  - Replaced reentrant `window.run()` calls from settings callbacks with detached process spawning (`spawn_conversion_process`), eliminating nested event loop freezes.

### ⚡ Engine & Shell Enhancements
- **PDF Color Space & Transparency Preservation (`pdf_compress.rs`):**
  - Retained Grayscale, CMYK, and transparent `/SMask` image streams without forcing `DeviceRGB` and `DCTDecode`.
  - Added `is_encrypted()` checks and atomic same-file overwrite protection via temporary staging.
  - Corrected US Letter dimensions to use separate width and height DPI scaling factors.
- **Non-ASCII Text Preservation (`doc_convert.rs`):**
  - Replaced ASCII `< 128` filtering with `sanitize_text_for_pdf`, preserving Latin-1 accented characters (é, ü, ñ, à, ç, etc.) and typography.
  - Ensured destination directories are automatically created before writing outputs.
  - Added 60s execution timeout and process reaping to Typst CLI invocation.
- **FFmpeg Hardware Acceleration & Bitrate Support (`ffmpeg.rs`):**
  - Attached `-hwaccel` before input arguments for video conversions.
  - Implemented continuous range-based quality mapping for MP3 and OGG VBR bitrates (supporting standard bitrates like 320, 256, 128 kbps).
  - Added quote-aware command tokenization for custom FFmpeg commands.
- **Explorer Shell Extension Hardening (`lib.rs`):**
  - Disabled blank property sheet tab injection in Explorer Properties dialog.
  - Added boundary checking against `_idcmdlast` in `QueryContextMenu` to prevent menu ID overflow.
  - Hid Windows 11 context menu when no files are selected.
- **Hot-Path Optimization (`image.rs`):**
  - Cached `resvg` system font scanning via `LazyLock<Arc<Database>>`, eliminating seconds of font scanning latency on SVG conversions.
- **Packaging & Uninstaller Cleanup (`installer.nsi`, `.github/workflows/release.yml`):**
  - Added deletion of icons and `/REBOOTOK` handling for locked DLLs in the NSIS uninstaller, with `SHChangeNotify` cache refresh.
  - Bundled default XML and icons into the portable zip package.

---

## [0.9.4] - 2026-09-03

### 🐛 Fixed & Hardened
- **SVG Vector Scaling Accuracy (`image.rs`):**
  - Resolved double-scaling bug where SVG files were rasterized at target scale and then resized again during the general transform pass.
- **Robust Relative Path Handling (`path_helpers.rs`):**
  - Fixed `create_folders` failure on relative paths without directory components (`output.mp3`).
- **HTML Tag Stripper Markup Retention (`doc_convert.rs`):**
  - Fixed issue where unclosed angle brackets (`<`) caused subsequent document text to be truncated during tag stripping.
- **Resource Cleanup for GIF Conversions (`ffmpeg.rs`):**
  - Attached intermediate palette removal to final pass with an RAII cleanup guard to prevent orphaned palette files in `%TEMP%`.
- **HEIF Format Classification (`types.rs`):**
  - Added `.heif` extension to `FileCategory::Image` categorization for full compatibility with native image decoding.
- **Multi-Page Office Export Collision Avoidance (`office.rs`):**
  - Added automatic directory creation and unique collision-free naming across all pages during multi-page Office exports.
- **Reliable FFmpeg Package Fallback Mirror (`ffmpeg_download.rs`):**
  - Updated secondary download mirror to permanent 7.0.2 package URL matching the pinned SHA-256 checksum.
- **Shell Extension Binary Discovery (`file_converter_shell`):**
  - Added `%LOCALAPPDATA%\FileConverter` and `%ProgramFiles%\FileConverter` lookup fallbacks for reliable Explorer context menu launching.

---

## [0.9.3] - 2026-08-21

### 🚀 Enhanced & Refactored
- **Modernized HTTP & Extraction Pipeline (`ureq` 3 & `zip` 4):**
  - Upgraded HTTP engine to `ureq` v3.4.0 with centralized timeout configs and streaming body readers.
  - Upgraded archive decompression engine to `zip` v4.6.1 for robust multi-source FFmpeg bundle downloads.
- **Ultra-Fast Temporal Processing (`jiff`):**
  - Migrated date/time parsing and formatting from `chrono` to `jiff` (v0.2.35) for path template formatting and history logging.
- **Optimized Regex Footprint:**
  - Trimmed `regex` crate features to minimal required set (`["std", "perf", "unicode-case", "unicode-perl"]`), eliminating unneeded Unicode tables and reducing binary footprint.
- **Unified Workspace Dependencies (`[workspace.dependencies]`):**
  - Centralized dependency definitions and versions in root `Cargo.toml`, ensuring unified builds across `file_converter_core`, `file_converter_bin`, and `file_converter_shell`.

---

## [0.9.2] - 2026-08-20

### 🚀 Added & Enhanced
- **Zero-Allocation Inline Strings (`compact_str`):**
  - Replaced heap-allocated `String` with `compact_str::CompactString` across `PresetSetting` key-values and `preset.input_types`.
  - Eliminates over 750 heap allocations on application launch and Explorer shell context menu initialization.
- **Asynchronous GitHub Release Update Checker (`update_check.rs`):**
  - Added non-blocking background update checking on launch when `check_upgrade_at_startup` is enabled.
  - Displays dynamic in-app notification banner with direct download link when a newer version is released.
- **Preset Management Controls (New / Delete / Import / Export):**
  - Added dedicated `➕ New Preset`, `🗑️ Delete Preset`, `📥 Import XML`, and `📤 Export XML` action buttons in Slint Settings UI.

### 🐛 Fixed
- **Multi-Page Office to Image Export (`office.rs`):**
  - Resolved bug where converting multi-page Office documents (`.docx`, `.xlsx`, `.pptx`) to image formats (`.png`, `.jpg`, `.webp`, `.avif`) only rendered the first page.
  - Dynamically queries intermediate PDF page counts via `image::get_pdf_page_count` and generates sequence output paths (`(1)`, `(2)`, etc.) across all pages.

---

## [0.9.1] - 2026-08-20

### 🐛 Fixed & Enhanced
- **Direct Vector PDF Document Generation (`pdf-writer`):**
  - Resolved issue where EPUB, Markdown, and Typst conversions produced HTML files when targeting `.pdf`.
  - Integrated high-performance multi-page vector PDF generation via `pdf-writer` with text wrapping, typography formatting, and pagination.
- **Hardware Acceleration Filter Chain Fix:**
  - Resolved `HardwareAccelerationMode::Auto` to concrete hardware acceleration before building video transform arguments, fixing NVIDIA NVENC filter graph errors where CPU scaling filters collided with CUDA decoded frames.
- **Out-of-the-Box Shell Context Menu:**
  - Embedded `Settings.default.xml` directly into `file_converter_shell.dll` ensuring Explorer right-click context menu presets appear immediately on fresh installations prior to first GUI launch.
- **Work-Stealing Rayon Concurrency & Parallel PDF Optimization:**
  - Replaced custom `mpsc` thread pool in `ConversionScheduler::execute_all` with `rayon::ThreadPool` and `par_iter()` work-stealing execution.
  - Parallelized embedded image downscaling and multi-threaded DCT/Flate recompression across PDF stream objects in `pdf_compress.rs`.
- **Configurable OxiPNG Presets (`oxipng`):**
  - Updated `run_oxipng_compression` to parse and apply preset settings for `OxipngOptimizationLevel` (levels 1–6), `OxipngStrip` (`all`, `safe`, `none`), and `OxipngInterlace` (`Adam7`, `None`).
- **$O(1)$ AHashMap Preset Resolution (`ahash`):**
  - Added `Settings::build_preset_map` returning `AHashMap<&str, &ConversionPreset>` for fast lookups by name.
- **JPEG XL Output Encoding (`OutputType::Jxl`):**
  - Added `OutputType::Jxl` encoding pass in `ffmpeg.rs` using `libjxl` with video transformation parameters.
- **Trimmed `derive_more` Compilation Footprint:**
  - Reduced `derive_more` features to `["is_variant"]` in `file_converter_core/Cargo.toml`, cutting downstream compilation time.
- **Slint UI Interactive Cancel Controls & DND:**
  - Added visible "✕ Cancel" buttons per active conversion row in `ProgressWindow` wired directly to `cancel_job(id)`.
  - Wired dropzone click and file drop triggers in `SettingsWindow`.
  - Dynamically updated `overall_status_text` with real-time conversion progress and failure counts.
- **Unified Command-Line Parser (`clap`):**
  - Eliminated duplicate manual string parser loop in `main.rs`.
  - Added argument normalization for Windows-style slash flags (`/preset`, `/settings`, `/input-files`) into canonical `clap` CLI options.
- **FFmpeg Error Diagnostics & Asynchronous Stderr Draining:**
  - Retained rolling stderr log buffer in `run_ffmpeg_pass` to output actionable FFmpeg error messages upon non-zero exit codes.
  - Added background asynchronous reader threads for PowerShell COM pipes in `office.rs`, preventing process deadlocks on >64KB stderr buffers.
- **Multi-Source FFmpeg Downloader with Executable Verification:**
  - Added multiple mirror download sources with request timeouts.
  - Added validation of extracted binary size and `MZ` PE executable header integrity.
- **Streamlined COM Shell Registration & Registry Footprint Reduction:**
  - Refactored `DllRegisterServer` to target only the canonical `*` (all files) and `Directory` (folders) shell associations instead of redundant multi-root writes across `Drive`, `Background`, and `Folder`.
  - Removed duplicate static `shell\FileConverter\command` verb subkey, letting Windows 11 `ExplorerCommandHandler` and `IContextMenu` handle invocations cleanly via COM.
  - Replaced `KEY_ALL_ACCESS` with least-privilege `KEY_WRITE` flags and prioritized system-wide `HKLM\Software\Classes` when elevated with clean fallback to `HKCU\Software\Classes`.
- **GDI 32bpp BGRA Little-Endian Icon Color Fix:**
  - Introduced explicit `rgb(r, g, b)` bitwise helper for `CreateBitmap` Little-Endian memory layout ensuring correct amber, blue, emerald green, and red hues.
- **Dead Code Pruning & Category Multi-Match Testing:**
  - Removed dead/broken `run_epub_optimization` stub.
  - Implemented `as_str()` on `FileCategory` and verified multi-category compatibility for `OutputType::Gif` across `AnimatedImage`, `Image`, and `Video`.

---

## [0.9.0] - 2026-08-19

### 🚀 Added & Enhanced
- **Native JPEG XL (`.jxl`) Support (`jxl-oxide`):**
  - Integrated `jxl-oxide` for native pure-Rust decoding of JPEG XL images to all supported target formats.
- **Direct Image-to-PDF Bundling (`pdf-writer`):**
  - High-performance, pure-Rust PDF creation directly from images using `pdf-writer` with DCT/Flate streams.
- **EBU R128 Audio Loudness Normalization (`loudnorm`):**
  - Broadcast-standard audio normalization filter integration across all audio and video conversion passes in `ffmpeg.rs`.
- **Dynamic GPU Hardware Acceleration Auto-Detection:**
  - Added `HardwareAccelerationMode::Auto` with cached runtime probing for NVIDIA NVENC (`CUDA`), AMD (`AMF`), and Intel (`QSV`).
- **EPUB 3 Lossless Optimization (`ebook-rs`):**
  - Lossless markup minification, CSS cleanup, and asset optimization for EPUB eBook files.
- **Windows 11 Modern Context Menu (`ExplorerCommandHandler`):**
  - Registered `ExplorerCommandHandler` and application icon keys to show File Converter directly on Windows 11 top-level right-click menus.
- **SIMD & Zero-Allocation Optimizations:**
  - `memchr` SIMD tag and path delimiter parsing.
  - `smallvec` stack-allocated path token collection avoiding heap allocator churn.
  - `bytemuck` zero-copy byte slice casting for rendered page buffers.
- **Comprehensive Unit Testing Suite:**
  - Added 28 descriptive unit and integration tests across `file_converter_core`, `file_converter_bin`, and `file_converter_shell`.

---

## [0.8.1] - 2026-08-12

### ⚡ Performance & Optimization
- **Fat Link-Time Optimization (`lto = "fat"`):**
  - Enabled Fat LTO in release profile for cross-crate binary size minimization and inline optimization.
- **Poison-Free Lock Concurrency (`parking_lot`):**
  - Refactored `ConversionJob` and `ConversionScheduler` Mutex locks to poison-free `parking_lot::Mutex`, eliminating `.unwrap()` locking panics and lowering lock memory footprint to 1 byte.
- **SIMD Stream Search (`memchr`):**
  - Integrated `memchr` byte searching for SIMD-accelerated log parsing.
- **LazyLock Regex Statics:**
  - Converted FFMpeg duration and progress regex patterns into thread-safe `LazyLock<Regex>` statics to eliminate regex recompilation allocations in hot loops.
- **3x Faster Map Lookups (`ahash::AHashMap`):**
  - Replaced standard HashMap in settings preset resolution with `ahash::AHashMap`.
- **Enum Macro Derivations (`strum` & `derive_more`):**
  - Derived `Display`, `EnumString`, `AsRefStr`, and `IsVariant` on all core conversion enums.

---

## [0.8.0] - 2026-08-12

### ⚡ Added (Seamless Fast UX & Minimal Click Workflow)
- **Zero-Click Auto-Start on File Drop (`auto_start_on_file_drop`):**
  - Files dropped into the Settings GUI dropzone automatically initiate conversion without extra prompt clicks.
- **Instant Auto-Close Mode (`0.0s` exit delay):**
  - Option to instantly close the progress window upon batch conversion completion.
- **Clipboard Output Auto-Copy & Quick Copy Button:**
  - One-click `📋 Copy Output Paths` button on completion screens.
  - Option to auto-copy converted output file paths to the clipboard automatically.
- **Fast Action Bar:**
  - Direct `📁 Open Output Folder` and `📋 Copy Output Paths` actions in progress dialogs.

### 🛠️ Maintenance & Refactoring
- Updated all workspace dependencies via `cargo update` to latest compatible crates.
- Verified workspace codebase zero-warning compliance with `cargo clippy -- -D warnings`.
- Updated release installer definition script (`installer.nsi`) to `v0.8.1`.

---

## [0.7.0] - 2026-07-28

### 🚀 Initial Feature Parity Release
- 100% Rust workspace rewrite of FileConverter with pure-Rust image engine, FFMpeg integration, and Windows Shell extension DLL.