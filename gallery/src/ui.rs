//! Layout and text helpers the pages share: one set of text roles and one spacing for the whole
//! app.
//!
//! Text is the themed `Text` of `strata-ui` (`strata_ui::text`): it takes the type scale and the
//! text colors of the active style and mode.

use strata_ui::ids::{align_items, flex_wrap, prop, unit};
use strata_ui::widgets::card;
use strata_ui::{Element, PropValue, column, row};

/// Space between the blocks of a page and between the widgets of a row, in px.
pub(crate) const GAP: f32 = 12.0;

/// A heading of `level` (1 to 6) in the style's scale for that level: display, title, heading.
pub(crate) fn heading<M: 'static>(s: &str, level: u8) -> Element<M> {
    strata_ui::heading(level, s)
}

/// A heading of `level` in `variant` of the type scale (`title`, `heading`).
///
/// `strata-ui` has no typed variant yet, so `variant` and `level` are the `Text` template's
/// string parameters (README, "Needs in strata-ui"). The gallery maps level to variant one step
/// smaller than `strata_ui::heading` (level 1 in `type/title`, 2 in `type/heading`): a page
/// title sits in the header bar next to the style picker, where `type/display` is too large.
fn heading_in<M: 'static>(s: &str, level: u32, variant: &str) -> Element<M> {
    strata_ui::text(s)
        .param("variant", variant)
        .param("level", level)
}

/// The title of a page, the only level-1 heading of the window: level 1 in `type/title`.
pub(crate) fn title<M: 'static>(s: &str) -> Element<M> {
    heading_in(s, 1, "title")
}

/// A heading inside a page: level 2 in `type/heading`.
pub(crate) fn subheading<M: 'static>(s: &str) -> Element<M> {
    heading_in(s, 2, "heading")
}

/// Body text that wraps.
pub(crate) fn body<M: 'static>(s: &str) -> Element<M> {
    strata_ui::text(s)
}

/// Secondary text: the style's caption size and secondary text color.
pub(crate) fn caption<M: 'static>(s: &str) -> Element<M> {
    strata_ui::caption(s)
}

/// The visible label of a field: `type/label`.
fn field_label<M: 'static>(s: &str) -> Element<M> {
    strata_ui::text(s).param("variant", "label")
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
        .child(field_label(name))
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
