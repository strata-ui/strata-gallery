//! `--headless-check`: opens every page once in a headless context, in every style and mode the
//! command line did not narrow down, with the overlays of the pages open, and fails on the first
//! command the core rejected or resource it could not load.

use strata_ui::ids::{event_type, severity};
use strata_ui::{App, Application, Key, Style};

use crate::gallery::{Gallery, Msg};
use crate::options::{Options, STYLES};
use crate::pages::{self, Page};
use crate::theme;
use crate::{APP_ID, APP_NAME, GalleryError};

/// Frames per page: enough for templates, layout and the visible range of the virtual list.
const FRAMES: u32 = 4;

/// Runs the check.
///
/// # Errors
///
/// [`GalleryError::Ui`] when a render fails, [`GalleryError::Check`] for an error diagnostic.
pub(crate) fn run(options: &Options) -> Result<(), GalleryError> {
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
    let first = Gallery::new(Page::default(), Style::default(), false);
    let mut app = App::new(APP_ID, APP_NAME, true, first)?;
    theme::install(&mut app);
    app.model_mut().ready = true;
    for msg in pages::Msg::open_overlays() {
        app.send(Msg::Page(msg));
    }
    for style in &styles {
        for dark in &modes {
            for page in &pages {
                let model = app.model_mut();
                model.style = *style;
                model.dark = *dark;
                model.page = *page;
                show(&mut app).map_err(|e| match e {
                    GalleryError::Check(text) => GalleryError::Check(format!(
                        "{} in {}, {}: {text}",
                        page.name(),
                        style.name(),
                        if *dark { "dark" } else { "light" }
                    )),
                    other => other,
                })?;
            }
        }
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
    let errors: Vec<String> = app
        .take_diagnostics()
        .into_iter()
        .filter(|e| e.ty == event_type::RESOURCE_FAILED || u32::from(e.sub) == severity::ERROR)
        .map(|e| String::from_utf8_lossy(e.data.as_deref().unwrap_or_default()).into_owned())
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(GalleryError::Check(errors.join("; ")))
    }
}
