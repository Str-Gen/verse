# Continue the Verse migration on the Omarchy desktop

Work on `rune-ui` in `~/speedreading/verse`. Start in the logged-in Hyprland session. The last session ran on the same machine without access to the live desktop. **Launch the app, inspect it at actual reading size and use it before changing the design.** Fix the problems you find, test them, and keep working on this branch.

The goal is a single native [Rune](https://github.com/anomalyco/rune) UI on every platform. Preserve the familiar Verse reading and playback experience first. Then give it a more refined minimalist design. Keep the page quiet, make controls easy to discover and keep the text steady through navigation, reflow and playback. Retain live Omarchy themes and the EPUB association. Keep dependencies small and measure performance before optimizing. The user authorized promotion to `main` when the work is finished. This is an intermediate checkpoint.

## First run on the desktop

Check `git status -sb` and confirm `rune-ui`. If needed, use `git fetch origin` and `git switch rune-ui` with a clean tree. Use the actual session's Wayland socket and portal. Keep test state separate from personal reading progress and disable remote vocabulary ranking in the test shell.

```bash
cd ~/speedreading/verse
git status -sb
printf 'Wayland %s, desktop %s\n' "$WAYLAND_DISPLAY" "$XDG_CURRENT_DESKTOP"
export PATH="$HOME/.cargo/bin:$PATH"
scratch=$(mktemp -d)
export READER_STATE_DIR="$scratch/state" READER_IMPORT_DIR="$scratch/imports"
export XDG_CACHE_HOME="$scratch/cache" TYPESAFE_API_KEY='' VERSE_KEY_FILE=/nonexistent/verse-test-key
unset READER_THEME_FILE
cargo run --locked --release -p verse -- "$PWD/assets/welcome.epub"
```

With the sidebar open, press Space once to hide it. Click a word, press Space to play, pause and press Esc to return. Try M for controls, ? for shortcuts, Ctrl+O for the portal picker, arrows for pages and words, +/- for type size, brackets for speed, C for capture and V for review.

After closing the window, try these in the same shell.

```bash
target/release/verse --demo
target/release/verse --book-json apps/verse/fixtures/demo.json
xdg-mime query default application/epub+zip
gio mime application/epub+zip
cp assets/welcome.epub "$scratch/Café over water.epub"
gio open "$scratch/Café over water.epub"
```

The demo EPUB exercises images, notes and links. The JSON fixture gives multiple pages of text. The final command opens the **installed** build. Both MIME queries should identify `io.github.StrGen.Verse.desktop`. Verse is already installed as the current user's EPUB default. The prior handler was Zathura and a backup exists under `~/.config/mimeapps.list.bak.verse.*`. The command in `~/.local/bin` points to a copy in `~/.local/share/verse`. Run `./build.sh --install` after validating changes to refresh that copy. Plain `cargo build` only updates the checkout.

## What to check and improve

1. **Real Wayland and rendering.** Check the renderer logs for CPU fallback. Inspect text sharpness, fractional scaling, tiled and narrow windows, pointer hit targets, keyboard focus, touchpad input and switching workspaces. Exercise the file picker, cancellation, Unicode paths, bad files and opening from the file manager. Use window-specific captures and synthetic books to protect privacy.
2. **Reading and recovery.** Verify that the selected source word survives font, width and height changes, page turns, chapter transitions, playback and restart. Try a long chapter, pictures, notes, a missing last book, duplicate opens and interrupted playback. Check feedback, history, offline vocabulary and practice. Rebuild any needed process-level regression tests around Rune. The previous toolkit-specific harnesses were removed.
3. **Theme and polish.** Compare against the live Omarchy palette in `~/.local/state/omarchy/current/theme/colors.toml`. Preview both palettes in `apps/verse/fixtures` by pointing `READER_THEME_FILE` at a temporary copy and atomically replacing it while Verse runs. Leave the user's desktop theme alone. Check selection contrast, focus, reading rhythm, long lists, reduced motion and keyboard and screen-reader access. Keep additional navigation such as search and bookmarks optional and unobtrusive.
4. **Responsiveness.** Measure cold open, large chapter reflow, resize, word timing, idle wakeups and peak memory on release builds. Look at `State::poll`, text measurement and image loading first. The core already uses runtime SIMD dispatch for byte processing. Add SIMD only where measurements justify it and keep portable fallbacks.
5. **Other platforms.** Finish platform packaging and test actual launches, native file handling, lifecycle and resource discovery. Desktop vocabulary uses a Python worker. Mobile needs a supported implementation or clear handling when it is unavailable. Native AVIF decoding currently builds only on Linux.

## Where the work stands

- `e7ec987` is the pre-migration reference. `978722c` introduced the Rune port alongside the old apps. `1f23426` made Rune the only UI, removed Qt and Tauri dependencies and added installation, sample content and mobile entry points. Use history to check behavior gaps. Do not maintain parallel frontends or a permanent parity suite.
- `apps/verse/src/lib.rs` owns the window, events, panels and timing. `ui.rs` and `ui/` draw the interface. `layout.rs` measures styled text and packs pages. `model.rs` maps source positions to UTF-8 byte offsets and owns playback and resume. `loading.rs`, `theme.rs` and `vocab.rs` handle imports, palette changes and worker requests. The shared core lives in `crates/reader-core`. Rune is pinned at `6e57ad7`.
- Preserve existing `overnight-qt-reader` state, any old local app data and `scripts/.local/identities`. Migration reuses book identities so old positions can be found. Never commit personal books, state, keys or captures. An unfinished optional search/bookmark sketch may exist locally in ignored `docs/private/rune/navigation-draft.patch`. It is unwired and untested. The branch does not depend on it.
- Linux passed formatting, strict workspace Clippy, 101 Rust tests, 12 Python tests, the Rune tooling suite and the CLI recovery fixtures. An isolated headless Sway session exercised a real Wayland window, theme reload, playback and a Unicode EPUB opened through GIO. Rune used CPU fallback there. Live Hyprland, GPU rendering, portal interaction and visual acceptance are still open.
- Rust 1.99 `cargo check` passed for `verse` on `x86_64-pc-windows-msvc`, `aarch64-apple-darwin`, `aarch64-apple-ios` and `aarch64-linux-android`, plus `verse-android` on Android. Linking, installation and runtime behavior remain unverified on those systems. The Android package helper stopped because the SDK environment was missing. The iOS helper needs macOS and Xcode.

Run the [development checks](scripts/README.md) after changes. Report the desktop findings, fixes, measured results and remaining platform gaps. Keep `main` unchanged until the replacement is ready.
