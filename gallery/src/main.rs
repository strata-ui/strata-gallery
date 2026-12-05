//! Strata Gallery: every standard widget of Strata on its own page, switchable between the
//! official styles and between light and dark.
//!
//! `strata-gallery [--page <name>] [--style <style>] [--mode <light|dark>] [--headless-check]`

mod check;
mod gallery;
mod options;
mod pages;
mod ui;

use std::fmt;

use strata_ui::ids::{color_scheme, query_kind};
use strata_ui::{App, Application};

use crate::gallery::Gallery;
use crate::options::Options;

/// The app ID the core registers the gallery under.
const APP_ID: &str = "dev.strata.gallery";
/// The name of the app.
const APP_NAME: &str = "Strata Gallery";

/// Why the gallery stopped.
enum GalleryError {
    /// The command line is wrong; the text says how.
    Usage(String),
    /// `strata-ui` failed.
    Ui(strata_ui::Error),
    /// The headless check found a problem.
    Check(String),
}

impl fmt::Display for GalleryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(text) => write!(f, "{text}\n\n{}", options::USAGE),
            Self::Ui(e) => write!(f, "{e}"),
            Self::Check(text) => write!(f, "headless check failed: {text}"),
        }
    }
}

/// `main` reports its error with `Debug`: show the readable message.
impl fmt::Debug for GalleryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for GalleryError {}

impl From<strata_ui::Error> for GalleryError {
    fn from(e: strata_ui::Error) -> Self {
        Self::Ui(e)
    }
}

fn main() -> Result<(), GalleryError> {
    let options = Options::parse(std::env::args().skip(1))?;
    if options.headless_check {
        return check::run(&options);
    }
    let model = Gallery::new(
        options.page.unwrap_or_default(),
        options.style.unwrap_or_default(),
        options.dark,
    );
    // `App::new` renders the first view, so the window exists before `run` waits for events
    let mut app = App::new(APP_ID, APP_NAME, false, model)?;
    let dark = system_dark(&mut app)?;
    app.model_mut().system_dark = dark;
    // `run` blocks until an event; the switch shows the system's mode before that
    app.render()?;
    app.run()?;
    Ok(())
}

/// The system's color scheme is dark (query `system_settings`; spec 04.4: `SystemSettings`
/// starts with the `ColorScheme`).
///
/// # Errors
///
/// What [`App::query`] and [`App::wait`] report.
fn system_dark<A: Application>(app: &mut App<A>) -> Result<bool, GalleryError> {
    let query = app.query(query_kind::SYSTEM_SETTINGS, 0, [0; 4])?;
    let answer = app.wait(&query)?;
    let scheme = answer
        .data
        .as_deref()
        .and_then(|data| data.get(..4))
        .and_then(|word| <[u8; 4]>::try_from(word).ok())
        .map(u32::from_le_bytes);
    Ok(scheme == Some(color_scheme::DARK))
}
