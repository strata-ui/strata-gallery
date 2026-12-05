# Strata Gallery

A showcase app of [Strata](https://code.moddingforge.com/strata/strata): every standard widget of the Strata Standard style on its own page, switchable between the official styles (Strata Standard, Fluent 2, Material 3, Fusion) and between light and dark.

```sh
cargo run --release -p strata-gallery
```

The window has a sidebar with eight pages (Buttons, Inputs, Selection, Feedback, Containers, Overlays, Lists, Typography) and a header with the style picker and a dark mode switch. Every page keeps its state while you switch pages and styles.

The gallery is built with the Rust binding (`strata-ui`). It is also a test of that binding: whatever a page needs and the binding lacks is added to `strata/strata` first.

## Command line

| Option                 | Meaning                                                                                                   |
| ---------------------- | --------------------------------------------------------------------------------------------------------- |
| `--page <name>`        | start page: `buttons`, `inputs`, `selection`, `feedback`, `containers`, `overlays`, `lists`, `typography` |
| `--style <style>`      | start style: `strata-standard`, `fluent-2`, `material-3`, `fusion`                                        |
| `--mode <light\|dark>` | start mode                                                                                                |
| `--headless-check`     | open every page once without a window, in every style and mode the other options leave open, then exit    |

```sh
cargo run --release -p strata-gallery -- --page lists --style material-3 --mode dark
```

Without `--mode` the gallery uses the `auto` mode until you flip the dark switch: it shows the color scheme that `SYSTEM_SETTINGS` reports. For now the core reports a fixed light scheme (strata `docs/implementation-status.md`, spec 22.2 step 3), so the gallery starts light even when the system is dark.

On Windows a release build is a GUI program without a console: `cmd` does not wait for it, and its output and errors (also those of `--headless-check` and of a failed startup) are lost unless stdout and stderr are redirected. Run `--headless-check` from a debug build (`cargo run -p strata-gallery -- --headless-check`), or redirect the output and wait for the exit code (`start /wait strata-gallery.exe --headless-check 2> check.txt`).

## Needs in strata-ui

The gallery uses only the public API of `strata-ui`. What it lacks is left out here, not worked around:

- **Icon buttons.** `icon_button` needs an image or svg resource, and `strata-ui` cannot register one.
- **Rich text and font families.** No helper for `rich_text` or `font_family`.
- **Timers.** No timer or animation-frame API, so the progress bar is settable instead of animated.
- **Accessible names for `NumberField` and `SearchField`.** No `label` parameter; the gallery shows a visible label next to the number fields.
- **Typed `Text` variant and tone.** `strata_ui::text` takes `variant`, `tone` and `level` as untyped string parameters; a misspelled value falls back to body text without an error. The gallery sets them on `Text` only in `gallery/src/ui.rs`.
- **Selectable list item.** Virtual list rows are plain boxes made focusable and activatable by the gallery; a `ListItem` widget with roving focus would give arrow-key navigation.

## Screenshots

Screenshots of every page in every style follow in a later change.

## Building

`strata-ui` comes from the private `strata/strata` repository, pinned by commit in `gallery/Cargo.toml`. `.cargo/config.toml` lets Cargo fetch it with the git command line, so your git credentials for `code.moddingforge.com` apply.

## Contributing

This repository follows the rules of the Strata organisation: https://code.moddingforge.com/strata/strata/-/blob/master/docs/rules/README.md.
Rules specific to this repository, and the commands CI runs, are in [AGENTS.md](AGENTS.md).
Merge request titles use Conventional Commits, and every commit carries a DCO sign-off (`git commit -s`).
