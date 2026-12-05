//! The command line: start page, style and mode for screenshots, and the headless check.

use strata_ui::Style;

use crate::GalleryError;
use crate::pages::Page;

/// How to call the gallery; shown with every command line error.
pub(crate) const USAGE: &str = "usage: strata-gallery [--page <name>] [--style <style>] \
[--mode <light|dark>] [--headless-check]

  --page <name>      start page: buttons, inputs, selection, feedback, containers,
                     overlays, lists, typography
  --style <style>    strata-standard, fluent-2, material-3, fusion
  --mode <mode>      light or dark
  --headless-check   open every page headless once (every style and mode unless given)
                     and exit";

/// The styles the gallery offers, with their command line names.
pub(crate) const STYLES: [(Style, &str); 4] = [
    (Style::StrataStandard, "strata-standard"),
    (Style::Fluent2, "fluent-2"),
    (Style::Material3, "material-3"),
    (Style::Fusion, "fusion"),
];

/// What the command line asked for; `None` where it said nothing.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Options {
    pub(crate) page: Option<Page>,
    pub(crate) style: Option<Style>,
    /// `Some(true)` for dark, `Some(false)` for light.
    pub(crate) dark: Option<bool>,
    pub(crate) headless_check: bool,
}

impl Options {
    /// Reads the arguments after the program name.
    ///
    /// # Errors
    ///
    /// [`GalleryError::Usage`] for an unknown option or value, or an option without its value.
    pub(crate) fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, GalleryError> {
        let mut options = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let mut value = |name: &str| {
                args.next()
                    .ok_or_else(|| GalleryError::Usage(format!("{name} needs a value")))
            };
            match arg.as_str() {
                "--page" => {
                    let name = value("--page")?;
                    let page = Page::ALL.into_iter().find(|p| p.slug() == name);
                    options.page = Some(page.ok_or_else(|| unknown("page", &name))?);
                }
                "--style" => {
                    let name = value("--style")?;
                    let style = STYLES.iter().find(|(_, n)| *n == name).map(|(s, _)| *s);
                    options.style = Some(style.ok_or_else(|| unknown("style", &name))?);
                }
                "--mode" => {
                    let name = value("--mode")?;
                    options.dark = Some(match name.as_str() {
                        "light" => false,
                        "dark" => true,
                        _ => return Err(unknown("mode", &name)),
                    });
                }
                "--headless-check" => options.headless_check = true,
                _ => return Err(GalleryError::Usage(format!("unknown option `{arg}`"))),
            }
        }
        Ok(options)
    }
}

fn unknown(what: &str, name: &str) -> GalleryError {
    GalleryError::Usage(format!("unknown {what} `{name}`"))
}

#[cfg(test)]
mod tests {
    use super::{Options, STYLES};
    use crate::pages::Page;
    use strata_ui::Style;

    fn parse(args: &[&str]) -> Result<Options, String> {
        Options::parse(args.iter().map(|a| (*a).to_owned())).map_err(|e| e.to_string())
    }

    #[test]
    fn every_option_reads_its_value() {
        let options = parse(&[
            "--page",
            "lists",
            "--style",
            "material-3",
            "--mode",
            "dark",
            "--headless-check",
        ])
        .unwrap();
        assert_eq!(
            options,
            Options {
                page: Some(Page::Lists),
                style: Some(Style::Material3),
                dark: Some(true),
                headless_check: true,
            }
        );
        assert_eq!(parse(&[]).unwrap(), Options::default());
        assert_eq!(STYLES.len(), 4);
    }

    #[test]
    fn wrong_options_name_the_problem() {
        let e = parse(&["--page", "nope"]).unwrap_err();
        assert!(e.starts_with("unknown page `nope`"), "{e}");
        assert!(
            parse(&["--style"])
                .unwrap_err()
                .starts_with("--style needs a value")
        );
        assert!(
            parse(&["--mode", "dim"])
                .unwrap_err()
                .starts_with("unknown mode `dim`")
        );
        assert!(
            parse(&["-x"])
                .unwrap_err()
                .starts_with("unknown option `-x`")
        );
    }
}
