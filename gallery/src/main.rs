//! Strata Gallery: every standard widget of Strata on its own page, switchable between the
//! official styles and between light and dark.
//!
//! `strata-gallery [--page <name>] [--style <style>] [--mode <light|dark>] [--headless-check]`

mod check;
mod gallery;
mod options;
mod pages;
mod theme;
mod ui;

use std::fmt;

use strata_ui::App;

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
        options.dark.unwrap_or(false),
    );
    let mut app = App::new(APP_ID, APP_NAME, false, model)?;
    theme::install(&mut app);
    app.model_mut().ready = true;
    app.run()?;
    Ok(())
}
