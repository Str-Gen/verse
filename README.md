# Verse

Verse is a minimalist EPUB reader for reading by page or one word at a time. Click a word to choose where playback starts. Your place is saved against the book's source text, so you can change the font or resize the window without losing your spot.

The native app uses [Rune](https://github.com/anomalyco/rune) and a Rust reading core. Linux development builds and per-user installation work. Windows, macOS, Android and iOS still need native builds and testing. See the [desktop handoff](HANDOFF.md) for the current checkpoint.

## Run

Use the Rust toolchain pinned in `rust-toolchain.toml`. Linux builds also need a linker, pkg-config and the dav1d development library for AVIF. The build helper and the vocabulary worker use Python 3.

```sh
cargo run --locked --release
cargo run --locked --release -- "path/to/book.epub"
```

With no input Verse reopens the last book or offers a short welcome book. Use `--demo` for a synthetic EPUB with notes and images, `--book-json PATH` for a normalized export and `--state-dir PATH` to isolate reading state.

| Key | Action |
| --- | --- |
| Space | Hide the controls, then play or pause |
| Esc | Close a panel or return to the page |
| Left / Right | Turn the page |
| Up / Down | Select the previous or next word while reading |
| M | Toggle the sidebar |
| + / − | Adjust text size |
| [ / ] | Adjust words per minute |
| C / V | Capture during playback / review vocabulary |
| Ctrl+O / ? | Choose a book / show shortcuts |

On Omarchy, Verse follows the active theme's `colors.toml`. Set `READER_THEME_FILE` for a preview with another palette. The app falls back to light or dark colors when no Omarchy palette is available.

## Install on Linux

```sh
./build.sh --no-link        # build a release binary only
./build.sh                  # link ~/.local/bin/verse to this checkout
./build.sh --install        # install a standalone copy and desktop entry
./build.sh --default-epub   # install and make Verse the default EPUB reader
```

Choose one mode. Add `--debug` for a development build or `--bin-dir PATH` to change the command directory. The installed copy lives under `$XDG_DATA_HOME/verse` (normally `~/.local/share/verse`). Run `./build.sh --install` again after changes to refresh that copy.

Verse uses the existing `overnight-qt-reader` state directory on Linux if present, otherwise `verse`, under `$XDG_STATE_HOME` or `~/.local/state`. Keep your old reading data and book identities when upgrading.

## Vocabulary

Capture and review use a local Python worker. Ranking is optional and uses `TYPESAFE_API_KEY` or an explicit `VERSE_KEY_FILE`. Keep credentials outside the repository. On first definition lookup the bundled Wiktionary/Kaikki dictionary expands into the per-user cache. You can point `VERSE_DICTIONARY` at an existing database. See the [attribution](assets/dictionary/DICTIONARY-NOTICE.md) and [dataset metadata](assets/dictionary/manifest.json).

## Development

The default workspace member is `apps/verse`. The Android host in `apps/android` uses that same UI. EPUB import, playback, persistence and recovery live in `crates/reader-core`. The diagnostic importer lives in `crates/reader-cli`. See [development checks](scripts/README.md) and [reliability notes](scripts/RELIABILITY.md).

## Origin and license

Verse began in a local clone of [Omawrite](https://github.com/omacom/omawrite). Its Git history and [MIT license](LICENSE) are retained. The bundled IBM Plex Mono fonts use the [SIL Open Font License](assets/fonts/OFL.txt).
