//! The gallery window: a sidebar with the pages, a header with the style and mode pickers, the
//! page itself and a status bar.

use strata_ui::ids::{align_items, justify_content, node_type, prop, role};
use strata_ui::widgets::{divider, navigation_list, radio, radio_group, status_bar, switch, tab};
use strata_ui::{
    Application, Element, PropValue, Style, SystemSettings, ThemeMode, column, row, window,
};

use crate::APP_NAME;
use crate::options::STYLES;
use crate::pages::{self, Page, Pages};
use crate::ui::{GAP, body, caption, heading, percent, title};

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
    /// The dark switch.
    Dark(bool),
    /// The system's color scheme changed (`SYSTEM_SETTINGS`): dark or not.
    SystemDark(bool),
    Page(pages::Msg),
}

/// The model of the gallery.
#[derive(Debug)]
pub(crate) struct Gallery {
    pub(crate) page: Page,
    pub(crate) style: Style,
    /// `Some(true)` for dark, `Some(false)` for light; `None` follows the system until the
    /// switch or `--mode` picks a mode.
    pub(crate) dark: Option<bool>,
    /// The system's color scheme is dark (`SYSTEM_SETTINGS`, after startup and on every
    /// change); the switch shows it while `dark` is `None`.
    pub(crate) system_dark: bool,
    pages: Pages,
}

impl Gallery {
    pub(crate) fn new(page: Page, style: Style, dark: Option<bool>) -> Self {
        Self {
            page,
            style,
            dark,
            system_dark: false,
            pages: Pages::default(),
        }
    }

    /// The mode shown: the one picked, or the system's.
    fn is_dark(&self) -> bool {
        self.dark.unwrap_or(self.system_dark)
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
                    // level 2: the page title is the window's only level-1 heading
                    .child(heading(APP_NAME, 2))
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
                    .child(switch("Dark", self.is_dark()).on_toggle(Msg::Dark)),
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
            // a scroll node is a flex row whose children stretch to its height; the page keeps
            // its own height, which is what there is to scroll
            .u32(prop::ALIGN_ITEMS, align_items::START)
            .u32(prop::ROLE, role::MAIN)
            .child(page)
    }

    fn status(&self) -> Element<Msg> {
        let mode = match self.dark {
            Some(true) => "dark",
            Some(false) => "light",
            None if self.system_dark => "dark (system)",
            None => "light (system)",
        };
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
            Msg::Dark(on) => self.dark = Some(on),
            Msg::SystemDark(dark) => self.system_dark = dark,
            Msg::Page(msg) => self.pages.update(msg),
        }
    }

    fn view(&self) -> Vec<Element<Msg>> {
        let main = column()
            .f32(prop::FLEX_GROW, 1.0)
            .f32(prop::FLEX_SHRINK, 1.0)
            .px(prop::MIN_WIDTH, 0.0)
            .child(self.header())
            .child(divider())
            .child(self.content())
            .child(self.status());
        let canvas = row()
            .set(prop::WIDTH, percent(100.0))
            .set(prop::HEIGHT, percent(100.0))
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

    /// `Auto` while no mode is picked: the core resolves it with the color scheme
    /// `SYSTEM_SETTINGS` reports. For now the core reports a fixed light scheme (strata
    /// `docs/implementation-status.md`, spec 22.2 step 3), so `Auto` shows light.
    fn theme_mode(&self) -> Option<ThemeMode> {
        Some(match self.dark {
            None => ThemeMode::Auto,
            Some(true) => ThemeMode::Dark,
            Some(false) => ThemeMode::Light,
        })
    }

    fn on_system_settings(&self, settings: &SystemSettings) -> Option<Msg> {
        Some(Msg::SystemDark(settings.dark))
    }
}

#[cfg(test)]
mod tests {
    use super::{Gallery, Msg};
    use crate::pages::Page;
    use strata_ui::ids::{contrast, event_type};
    use strata_ui::{App, Application, Event, Style, SystemSettings, ThemeMode};

    fn settings(dark: bool) -> SystemSettings {
        SystemSettings {
            dark,
            accent: [0.0, 0.47, 0.84, 1.0],
            highlight: [0.0, 0.47, 0.84, 0.35],
            contrast: contrast::NORMAL,
            reduce_motion: false,
            reduce_transparency: false,
            text_scale: 1.0,
            caret_blink_ms: 530,
            double_click_ms: 500,
            double_click_distance: 4.0,
            overlay_scrollbars: false,
            locale: "en-US".to_owned(),
            ui_font_family: "Inter".to_owned(),
            ui_font_size: 14.0,
        }
    }

    /// Feeds `settings` through `on_system_settings` into `update`, as `App` does.
    fn hear(gallery: &mut Gallery, settings: &SystemSettings) {
        let msg = gallery.on_system_settings(settings);
        gallery.update(msg.expect("the gallery listens to SYSTEM_SETTINGS"));
    }

    #[test]
    fn the_switch_shows_the_reported_scheme_until_a_mode_is_picked() {
        let mut gallery = Gallery::new(Page::Buttons, Style::StrataStandard, None);
        hear(&mut gallery, &settings(true));
        assert!(gallery.is_dark(), "a dark scheme is shown");
        assert_eq!(gallery.theme_mode(), Some(ThemeMode::Auto));
        hear(&mut gallery, &settings(false));
        assert!(!gallery.is_dark(), "a light scheme is shown");
        gallery.update(Msg::Dark(true));
        hear(&mut gallery, &settings(false));
        assert!(
            gallery.is_dark(),
            "a picked mode wins over the reported scheme"
        );
    }

    /// A `SYSTEM_SETTINGS` event dispatched to the app reaches the model: the 100-byte
    /// structure of spec 04.4 with color scheme dark (1) in its first word.
    #[test]
    fn a_dispatched_system_settings_event_reaches_the_model() {
        let model = Gallery::new(Page::Buttons, Style::StrataStandard, None);
        let mut app = App::new(crate::APP_ID, crate::APP_NAME, true, model).expect("headless app");
        for _ in 0..4 {
            app.step(0).expect("a frame");
        }
        assert!(!app.model().system_dark, "the core reports light");
        let mut data = vec![0u8; 100];
        data[0..4].copy_from_slice(&1u32.to_le_bytes());
        let event = Event {
            ty: event_type::SYSTEM_SETTINGS,
            sub: 0,
            node: 0xFFFF_FFFF,
            a: 0,
            b: 0,
            v: [0; 4],
            data: Some(data),
        };
        app.dispatch(vec![event]).expect("dispatch");
        assert!(
            app.model().system_dark,
            "the dispatched dark scheme is heard"
        );
        assert!(app.model().is_dark());
    }

    #[test]
    fn navigation_and_pickers_change_the_model() {
        let mut gallery = Gallery::new(Page::Buttons, Style::StrataStandard, None);
        assert_eq!(
            gallery.theme_mode(),
            Some(ThemeMode::Auto),
            "follows the system until a mode is picked"
        );
        gallery.update(Msg::SystemDark(true));
        assert!(gallery.is_dark(), "the switch shows the system's scheme");
        gallery.update(Msg::Navigate("lists".into()));
        gallery.update(Msg::Style("Fusion".into()));
        gallery.update(Msg::Dark(true));
        assert_eq!(gallery.page, Page::Lists);
        assert_eq!(gallery.style, Style::Fusion);
        assert_eq!(gallery.dark, Some(true));
        assert_eq!(gallery.theme_mode(), Some(ThemeMode::Dark));
        gallery.update(Msg::Dark(false));
        gallery.update(Msg::SystemDark(true));
        assert!(!gallery.is_dark(), "a picked mode wins over the system's");
        // unknown values change nothing
        gallery.update(Msg::Navigate("nope".into()));
        gallery.update(Msg::Style("System".into()));
        assert_eq!(gallery.page, Page::Lists);
        assert_eq!(gallery.style, Style::Fusion);
        assert_eq!(gallery.view().len(), 1);
    }
}
