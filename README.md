# Strata Gallery

A showcase app of [Strata](https://code.moddingforge.com/strata/strata): every standard widget of the Strata Standard style on its own page, switchable between the official styles (Strata Standard, Fluent 2, Material 3, Fusion) and between light and dark.

```sh
cargo run --release -p strata-gallery
```

The gallery is built with the Rust binding (`strata-ui`). It is also a test of that binding: whatever a page needs and the binding lacks is added to `strata/strata` first.

## Contributing

This repository follows the rules of the Strata organisation: https://code.moddingforge.com/strata/strata/-/blob/master/docs/rules/README.md.
Rules specific to this repository, and the commands CI runs, are in [AGENTS.md](AGENTS.md).
Merge request titles use Conventional Commits, and every commit carries a DCO sign-off (`git commit -s`).
