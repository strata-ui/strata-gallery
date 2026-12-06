//! `--headless-check`: opens every page once in a headless context, in every style and mode the
//! command line did not narrow down, with the overlays of the pages open, and fails on the first
//! command the core rejected or warned about, or resource it could not load, or on a page
//! taller than its scroll area that cannot scroll.

use strata_ui::ids::{event_type, query_kind, severity};
use strata_ui::{App, Application, Key, Style};

use crate::gallery::{Gallery, Msg};
use crate::options::{Options, STYLES};
use crate::pages::{self, Page};
use crate::{APP_ID, APP_NAME, GalleryError};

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
    for msg in pages::Msg::open_overlays() {
        app.send(Msg::Page(msg));
    }
    for (style, dark, page) in combinations(options) {
        let model = app.model_mut();
        model.style = style;
        model.dark = Some(dark);
        model.page = page;
        show(&mut app)
            .and_then(|()| scrolls(&mut app, page))
            .map_err(|e| match e {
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

/// Fails when the scroll area of `page` holds more than it shows but cannot scroll.
fn scrolls<A: Application>(app: &mut App<A>, page: Page) -> Result<(), GalleryError> {
    let [max, content, height] = scroll_numbers(app, page)?;
    if stuck(max, content, height) {
        Err(GalleryError::Check(format!(
            "the page is {content} px tall in a {height} px area but cannot scroll"
        )))
    } else {
        Ok(())
    }
}

/// The vertical maximum (`scroll_state`, spec 9.3), the content height at the area's width
/// (`node_content_size`) and the height of the scroll area of `page`.
fn scroll_numbers<A: Application>(app: &mut App<A>, page: Page) -> Result<[f32; 3], GalleryError> {
    let Some(node) = app.find(&Key::from(page.slug())) else {
        return Err(GalleryError::Check(
            "the page has no scroll area".to_owned(),
        ));
    };
    let rect = app.query(query_kind::NODE_RECT, node, [0; 4])?;
    let rect = app.wait(&rect)?.v;
    let content = app.query(query_kind::NODE_CONTENT_SIZE, node, [rect[2], 0, 0, 0])?;
    let content = f32::from_bits(app.wait(&content)?.v[2]);
    let state = app.query(query_kind::SCROLL_STATE, node, [0; 4])?;
    let max = f32::from_bits(app.wait(&state)?.v[3]);
    Ok([max, content, f32::from_bits(rect[3])])
}

/// A scroll area whose content is taller than its box with a vertical maximum of 0.
fn stuck(max: f32, content: f32, height: f32) -> bool {
    max <= 0.0 && content > height
}

#[cfg(test)]
mod tests {
    use super::{combinations, scroll_numbers, scrolls, show, stuck};
    use crate::gallery::Gallery;
    use crate::options::{Options, STYLES};
    use crate::pages::Page;
    use strata_ui::{App, Style};

    #[test]
    fn a_taller_page_that_cannot_scroll_is_stuck() {
        assert!(stuck(0.0, 900.0, 600.0));
        assert!(!stuck(300.0, 900.0, 600.0), "it scrolls");
        assert!(!stuck(0.0, 400.0, 600.0), "it fits");
        assert!(!stuck(0.0, 600.0, 600.0), "it fits exactly");
    }

    /// The longest page (Containers, found by measuring them all) overflows the default
    /// window, so the check has something to find, and its scroll area reaches its end.
    #[test]
    fn the_longest_page_scrolls_at_the_default_size() {
        let model = Gallery::new(Page::Containers, Style::StrataStandard, None);
        let mut app = App::new(crate::APP_ID, crate::APP_NAME, true, model).expect("headless app");
        show(&mut app).expect("the page shows");
        let [max, content, height] = scroll_numbers(&mut app, Page::Containers).expect("queries");
        assert!(content > height, "{content} px fit in {height} px");
        assert!(
            (max - (content - height)).abs() <= 1.0,
            "a maximum of {max} for {content} px in {height} px"
        );
        scrolls(&mut app, Page::Containers).expect("the check passes");
    }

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
