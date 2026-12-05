//! Typography: the type scale of the active style, headings and wrapping body text.

use strata_ui::Element;
use strata_ui::ids::prop;

use super::Msg;
use crate::ui::{body, caption, heading, section, stack};

/// A paragraph long enough to wrap.
const PARAGRAPH: &str = "Strata is one UI core for every programming language. Apps write \
binary commands into a buffer; a Rust core computes the layout, shapes the text, renders on \
the GPU and reports events back the same way. Widgets are templates of the active style, so \
the same app looks at home with Strata Standard, Fluent 2, Material 3 or Fusion.";

/// The headings shown: level, sample text. Level 1 is in `type/display`, 2 in `type/title`,
/// 3 in `type/heading`.
const HEADINGS: [(u8, &str); 3] = [
    (1, "One core, many bindings"),
    (2, "Layout, text and rendering"),
    (3, "Events instead of callbacks"),
];

pub(crate) fn view() -> Element<Msg> {
    let headings = HEADINGS
        .into_iter()
        .fold(stack(), |column, (level, text)| {
            column.child(heading(text, level))
        })
        .child(body("Body text: everything flows back as events."))
        .child(caption("Caption: last saved two minutes ago."));
    let paragraph = stack()
        .child(body(PARAGRAPH).px(prop::MAX_WIDTH, 640.0))
        .child(caption(
            "Body text wraps at word boundaries; the column is at most 640 px wide.",
        ));
    stack()
        .child(section(
            "Headings",
            "Heading levels 1 to 3 in the type scale of the style, body text and a caption.",
            headings,
        ))
        .child(section("Paragraph", "Running text.", paragraph))
}
