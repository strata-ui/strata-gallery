//! The gallery window: a sidebar with the pages, a header with the style and mode pickers, the
//! page itself and a status bar.

use strata_ui::ids::{align_items, justify_content, node_type, prop, role};
use strata_ui::widgets::{divider, navigation_list, radio, radio_group, status_bar, switch, tab};
use strata_ui::{Application, Element, PropValue, Style, ThemeMode, column, row, window};

use crate::APP_NAME;
use crate::options::STYLES;
use crate::pages::{self, Page, Pages};
use crate::theme::{self, Text};
use crate::ui::{GAP, body, caption, percent, title};

/// The size the window opens with, in logical px.
const WINDOW_SIZE: [f32; 2] = [1100.0, 720.0];
/// The smallest size the window can take.
const WINDOW_MIN_SIZE: [f32; 2] = [820.0, 520.0];
/// The width of the sidebar, in px.
const SIDEBAR_WIDTH: f32 = 220.0;
/// The padding around the page and the header, in px.
const PAGE_PADDING: f32 = 24.0;

#[derive(Clone, Debug)]
pub(crate) enum Msg {
    /// The navigation picked a page (its slug).
    Navigate(String),
    /// The style picker (the style's name).
    Style(String),
    Dark(bool),
    Page(pages::Msg),
}

/// The model of the gallery.
#[derive(Debug)]
pub(crate) struct Gallery {
    pub(crate) page: Page,
    pub(crate) style: Style,
    pub(crate) dark: bool,
    /// The gallery's templates are registered ([`theme::install`]); until then the view is
    /// empty.
    pub(crate) ready: bool,
    pages: Pages,
}

impl Gallery {
    pub(crate) fn new(page: Page, style: Style, dark: bool) -> Self {
        Self {
            page,
            style,
            dark,
            ready: false,
            pages: Pages::default(),
        }
    }

    fn sidebar(&self) -> Element<Msg> {
        let navigation = Page::ALL.iter().fold(
            navigation_list(self.page.slug()).on_value(Msg::Navigate),
            |nav, page| nav.child(tab(page.name(), page.slug())),
        );
        column()
            .px(prop::WIDTH, SIDEBAR_WIDTH)
            .f32(prop::FLEX_SHRINK, 0.0)
            .px(prop::PADDING_TOP, PAGE_PADDING)
            .px(prop::PADDING_LEFT, GAP)
            .px(prop::PADDING_RIGHT, GAP)
            .px(prop::GAP_ROW, GAP)
            .u32(prop::ROLE, role::NAVIGATION)
            .child(
                column()
                    .px(prop::PADDING_LEFT, GAP)
                    .px(prop::GAP_ROW, 2.0)
                    .child(theme::text(Text::Heading, APP_NAME))
                    .child(caption("Standard widgets of Strata")),
            )
            .child(navigation)
    }

    fn header(&self) -> Element<Msg> {
        let styles = STYLES.iter().fold(
            radio_group(self.style.name())
                .param("orientation", "horizontal")
                .on_value(Msg::Style),
            |group, (style, _)| group.child(radio(style.name(), style.name())),
        );
        row()
            .px(prop::PADDING_LEFT, PAGE_PADDING)
            .px(prop::PADDING_RIGHT, PAGE_PADDING)
            .px(prop::PADDING_TOP, GAP + 4.0)
            .px(prop::PADDING_BOTTOM, GAP + 4.0)
            .px(prop::GAP_COLUMN, GAP * 2.0)
            .u32(prop::ALIGN_ITEMS, align_items::CENTER)
            .u32(prop::JUSTIFY_CONTENT, justify_content::SPACE_BETWEEN)
            .child(
                column()
                    .px(prop::GAP_ROW, 4.0)
                    .f32(prop::FLEX_SHRINK, 1.0)
                    .child(title(self.page.name()))
                    .child(caption(self.page.about())),
            )
            .child(
                row()
                    .px(prop::GAP_COLUMN, GAP * 2.0)
                    .u32(prop::ALIGN_ITEMS, align_items::CENTER)
                    .f32(prop::FLEX_SHRINK, 0.0)
                    .child(styles)
                    .child(switch("Dark", self.dark).on_toggle(Msg::Dark)),
            )
    }

    fn content(&self) -> Element<Msg> {
        let page = self
            .pages
            .view(self.page)
            .map(Msg::Page)
            .px(prop::PADDING_LEFT, PAGE_PADDING)
            .px(prop::PADDING_RIGHT, PAGE_PADDING)
            .px(prop::PADDING_TOP, PAGE_PADDING)
            .px(prop::PADDING_BOTTOM, PAGE_PADDING)
            .set(prop::WIDTH, percent(100.0))
            .px(prop::MAX_WIDTH, 880.0);
        // one scroll area per page, so each page starts at the top
        Element::new(node_type::SCROLL)
            .key(self.page.slug())
            .f32(prop::FLEX_GROW, 1.0)
            .f32(prop::FLEX_SHRINK, 1.0)
            .px(prop::MIN_HEIGHT, 0.0)
            .u32(prop::ROLE, role::MAIN)
            .child(page)
    }

    fn status(&self) -> Element<Msg> {
        let mode = if self.dark { "dark" } else { "light" };
        status_bar()
            .child(body(&format!("{}, {mode}", self.style.name())))
            .slot(
                "trailing",
                body(&format!(
                    "Page {} of {}",
                    Page::ALL
                        .iter()
                        .position(|p| *p == self.page)
                        .map_or(0, |i| i + 1),
                    Page::ALL.len()
                )),
            )
    }
}

impl Application for Gallery {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Navigate(slug) => {
                if let Some(page) = Page::ALL.into_iter().find(|p| p.slug() == slug) {
                    self.page = page;
                }
            }
            Msg::Style(name) => {
                if let Some((style, _)) = STYLES.iter().find(|(s, _)| s.name() == name) {
                    self.style = *style;
                }
            }
            Msg::Dark(on) => self.dark = on,
            Msg::Page(msg) => self.pages.update(msg),
        }
    }

    fn view(&self) -> Vec<Element<Msg>> {
        if !self.ready {
            return Vec::new();
        }
        let main = column()
            .f32(prop::FLEX_GROW, 1.0)
            .f32(prop::FLEX_SHRINK, 1.0)
            .px(prop::MIN_WIDTH, 0.0)
            .child(self.header())
            .child(divider())
            .child(self.content())
            .child(self.status());
        let canvas = Element::widget(theme::CANVAS)
            .child(self.sidebar())
            .child(divider().param("orientation", "vertical"))
            .child(main);
        vec![
            window(APP_NAME)
                .key("gallery")
                .set(prop::WINDOW_SIZE, PropValue::F32x2(WINDOW_SIZE))
                .set(prop::WINDOW_MIN_SIZE, PropValue::F32x2(WINDOW_MIN_SIZE))
                .child(canvas),
        ]
    }

    fn style(&self) -> Option<Style> {
        Some(self.style)
    }

    fn theme_mode(&self) -> Option<ThemeMode> {
        Some(if self.dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Gallery, Msg};
    use crate::pages::Page;
    use strata_ui::{Application, Style};

    #[test]
    fn navigation_and_pickers_change_the_model() {
        let mut gallery = Gallery::new(Page::Buttons, Style::StrataStandard, false);
        gallery.update(Msg::Navigate("lists".into()));
        gallery.update(Msg::Style("Fusion".into()));
        gallery.update(Msg::Dark(true));
        assert_eq!(gallery.page, Page::Lists);
        assert_eq!(gallery.style, Style::Fusion);
        assert!(gallery.dark);
        // unknown values change nothing
        gallery.update(Msg::Navigate("nope".into()));
        gallery.update(Msg::Style("System".into()));
        assert_eq!(gallery.page, Page::Lists);
        assert_eq!(gallery.style, Style::Fusion);
        assert!(gallery.view().is_empty());
        gallery.ready = true;
        assert_eq!(gallery.view().len(), 1);
    }
}
