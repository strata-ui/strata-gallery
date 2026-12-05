//! Layout and text helpers the pages share: one type scale and one spacing for the whole app.

use strata_ui::ids::{align_items, flex_wrap, prop, unit};
use strata_ui::widgets::card;
use strata_ui::{Element, PropValue, column, row};

use crate::theme::{Text, text};

/// Space between the blocks of a page and between the widgets of a row, in px.
pub(crate) const GAP: f32 = 12.0;

/// The title of a page.
pub(crate) fn title<M: 'static>(s: &str) -> Element<M> {
    text(Text::Title, s)
}

/// A heading inside a page.
pub(crate) fn subheading<M: 'static>(s: &str) -> Element<M> {
    text(Text::Heading, s)
}

/// Body text that wraps.
pub(crate) fn body<M: 'static>(s: &str) -> Element<M> {
    text(Text::Body, s)
}

/// Secondary text: smaller, in the style's secondary text color.
pub(crate) fn caption<M: 'static>(s: &str) -> Element<M> {
    text(Text::Caption, s)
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

/// A demo block of a page: a card with a title, a sentence on what it shows, and the widgets.
pub(crate) fn section<M: 'static>(name: &str, about: &str, content: Element<M>) -> Element<M> {
    card(name).child(stack().child(caption(about)).child(content))
}

/// A length in percent.
pub(crate) fn percent(value: f32) -> PropValue {
    PropValue::Length(value, unit::PERCENT)
}
