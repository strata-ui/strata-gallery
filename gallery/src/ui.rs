//! Layout and text helpers the pages share: one set of text sizes and one spacing for the whole
//! app.
//!
//! Text is plain `text` nodes (`strata_ui::label`). `strata-ui` has no themed text widget yet, so
//! text does not take the type scale or the text colors of the active style (README, "Needs in
//! strata-ui"); the sizes below are fixed.

use strata_ui::ids::{align_items, flex_wrap, prop, role, unit};
use strata_ui::widgets::card;
use strata_ui::{Element, PropValue, column, label, row};

/// Space between the blocks of a page and between the widgets of a row, in px.
pub(crate) const GAP: f32 = 12.0;

/// Font weight of headings.
const HEADING_WEIGHT: f32 = 600.0;

/// A heading of `level` (1 to 6) at `size` px.
pub(crate) fn heading<M: 'static>(s: &str, level: u32, size: f32) -> Element<M> {
    label(s)
        .f32(prop::FONT_SIZE, size)
        .f32(prop::FONT_WEIGHT, HEADING_WEIGHT)
        .u32(prop::ROLE, role::HEADING)
        .u32(prop::HEADING_LEVEL, level)
}

/// The title of a page.
pub(crate) fn title<M: 'static>(s: &str) -> Element<M> {
    heading(s, 1, 24.0)
}

/// A heading inside a page.
pub(crate) fn subheading<M: 'static>(s: &str) -> Element<M> {
    heading(s, 2, 18.0)
}

/// Body text that wraps.
pub(crate) fn body<M: 'static>(s: &str) -> Element<M> {
    label(s)
}

/// Secondary text: smaller than body text.
pub(crate) fn caption<M: 'static>(s: &str) -> Element<M> {
    label(s).f32(prop::FONT_SIZE, 12.0)
}

/// Widgets side by side, centered on one line, wrapping when the page is narrow.
pub(crate) fn line<M: 'static>() -> Element<M> {
    row()
        .u32(prop::ALIGN_ITEMS, align_items::CENTER)
        .u32(prop::FLEX_WRAP, flex_wrap::WRAP)
        .px(prop::GAP_COLUMN, GAP)
        .px(prop::GAP_ROW, GAP)
}

/// Widgets stacked top to bottom.
pub(crate) fn stack<M: 'static>() -> Element<M> {
    column().px(prop::GAP_ROW, GAP)
}

/// A widget with a visible label above it.
pub(crate) fn labeled<M: 'static>(name: &str, widget: Element<M>) -> Element<M> {
    column()
        .px(prop::GAP_ROW, 4.0)
        .child(caption(name))
        .child(widget)
}

/// A demo block of a page: a card with a title, a sentence on what it shows, and the widgets.
pub(crate) fn section<M: 'static>(name: &str, about: &str, content: Element<M>) -> Element<M> {
    card(name).child(stack().child(caption(about)).child(content))
}

/// A length in percent.
pub(crate) fn percent(value: f32) -> PropValue {
    PropValue::Length(value, unit::PERCENT)
}
