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

## Screenshots

Screenshots of every page in every style follow in a later change.

## Building

`strata-ui` comes from the private `strata/strata` repository, pinned by commit in `gallery/Cargo.toml`. `.cargo/config.toml` lets Cargo fetch it with the git command line, so your git credentials for `code.moddingforge.com` apply.

## Contributing

This repository follows the rules of the Strata organisation: https://code.moddingforge.com/strata/strata/-/blob/master/docs/rules/README.md.
Rules specific to this repository, and the commands CI runs, are in [AGENTS.md](AGENTS.md).
Merge request titles use Conventional Commits, and every commit carries a DCO sign-off (`git commit -s`).
