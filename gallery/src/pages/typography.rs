//! Typography: headings and wrapping body text.
//!
//! The type scale of the active style (the `type/*` tokens) is not reachable from `strata-ui`
//! yet (README, "Needs in strata-ui"), so this page shows fixed sizes.

use strata_ui::Element;
use strata_ui::ids::prop;

use super::Msg;
use crate::ui::{body, caption, heading, section, stack};

/// A paragraph long enough to wrap.
const PARAGRAPH: &str = "Strata is one UI core for every programming language. Apps write \
binary commands into a buffer; a Rust core computes the layout, shapes the text, renders on \
the GPU and reports events back the same way. Widgets are templates of the active style, so \
the same app looks at home with Strata Standard, Fluent 2, Material 3 or Fusion.";

/// The headings shown: level, size in px, sample text.
const HEADINGS: [(u32, f32, &str); 3] = [
    (1, 28.0, "One core, many bindings"),
    (2, 20.0, "Layout, text and rendering"),
    (3, 16.0, "Events instead of callbacks"),
];

pub(crate) fn view() -> Element<Msg> {
    let headings = HEADINGS
        .into_iter()
        .fold(stack(), |column, (level, size, text)| {
            column.child(heading(text, level, size))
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
            "Heading levels 1 to 3 for assistive technology, body text and a caption.",
            headings,
        ))
        .child(section("Paragraph", "Running text.", paragraph))
}
