//! `--headless-check`: opens every page once in a headless context, in every style and mode the
//! command line did not narrow down, with the overlays of the pages open, and fails on the first
//! command the core rejected or warned about, or resource it could not load.

use strata_ui::ids::{event_type, severity};
use strata_ui::{App, Application, Key, Style};

use crate::gallery::{Gallery, Msg};
use crate::options::{Options, STYLES};
use crate::pages::{self, Page};
use crate::{APP_ID, APP_NAME, GalleryError, system_dark};

/// Frames per page: enough for templates, layout and the visible range of the virtual list.
const FRAMES: u32 = 4;

/// The style, the mode (`true` for dark) and the page of one view the check opens.
type Combination = (Style, bool, Page);

/// Every combination the command line did not narrow down, style by style.
fn combinations(options: &Options) -> Vec<Combination> {
    let styles: Vec<Style> = match options.style {
        Some(style) => vec![style],
        None => STYLES.iter().map(|(s, _)| *s).collect(),
    };
    let modes = match options.dark {
        Some(dark) => vec![dark],
        None => vec![false, true],
    };
    let pages = match options.page {
        Some(page) => vec![page],
        None => Page::ALL.to_vec(),
    };
    let mut all = Vec::with_capacity(styles.len() * modes.len() * pages.len());
    for style in &styles {
        for dark in &modes {
            for page in &pages {
                all.push((*style, *dark, *page));
            }
        }
    }
    all
}

/// Runs the check.
///
/// # Errors
///
/// [`GalleryError::Ui`] when a render fails, [`GalleryError::Check`] for a warning or error
/// diagnostic.
pub(crate) fn run(options: &Options) -> Result<(), GalleryError> {
    let first = Gallery::new(Page::default(), Style::default(), None);
    let mut app = App::new(APP_ID, APP_NAME, true, first)?;
    let dark = system_dark(&mut app)?;
    app.model_mut().system_dark = dark;
    for msg in pages::Msg::open_overlays() {
        app.send(Msg::Page(msg));
    }
    for (style, dark, page) in combinations(options) {
        let model = app.model_mut();
        model.style = style;
        model.dark = Some(dark);
        model.page = page;
        show(&mut app).map_err(|e| match e {
            GalleryError::Check(text) => GalleryError::Check(format!(
                "{} in {}, {}: {text}",
                page.name(),
                style.name(),
                if dark { "dark" } else { "light" }
            )),
            other => other,
        })?;
    }
    Ok(())
}

/// Renders the model and runs a few frames.
fn show<A: Application>(app: &mut App<A>) -> Result<(), GalleryError> {
    app.render()?;
    for _ in 0..FRAMES {
        app.step(0)?;
    }
    if app.find(&Key::from("gallery")).is_none() {
        return Err(GalleryError::Check("the window is not shown".to_owned()));
    }
    // warnings too: `UNKNOWN_PROPERTY` and `PROPERTY_NOT_APPLICABLE` catch a property set on
    // the wrong node
    let problems: Vec<String> = app
        .take_diagnostics()
        .into_iter()
        .filter(|e| e.ty == event_type::RESOURCE_FAILED || u32::from(e.sub) >= severity::WARNING)
        .map(|e| String::from_utf8_lossy(e.data.as_deref().unwrap_or_default()).into_owned())
        .collect();
    if problems.is_empty() {
        Ok(())
    } else {
        Err(GalleryError::Check(problems.join("; ")))
    }
}

#[cfg(test)]
mod tests {
    use super::combinations;
    use crate::options::{Options, STYLES};
    use crate::pages::Page;
    use strata_ui::Style;

    #[test]
    fn the_command_line_narrows_the_combinations() {
        let all = combinations(&Options::default());
        assert_eq!(all.len(), STYLES.len() * 2 * Page::ALL.len());
        let narrowed = combinations(&Options {
            page: Some(Page::Lists),
            dark: Some(true),
            ..Options::default()
        });
        assert_eq!(narrowed.len(), STYLES.len());
        assert!(
            narrowed
                .iter()
                .all(|(_, dark, page)| *dark && *page == Page::Lists)
        );
        let one = combinations(&Options {
            page: Some(Page::Inputs),
            style: Some(Style::Fusion),
            dark: Some(false),
            headless_check: true,
        });
        assert_eq!(one, vec![(Style::Fusion, false, Page::Inputs)]);
    }
}
