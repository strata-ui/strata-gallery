//! Typography: the type scale of the active style and wrapping body text.

use strata_ui::ids::{align_items, prop};
use strata_ui::{Element, row};

use super::Msg;
use crate::theme::{Text, text};
use crate::ui::{GAP, body, caption, section, stack};

/// A paragraph long enough to wrap.
const PARAGRAPH: &str = "Strata is one UI core for every programming language. Apps write \
binary commands into a buffer; a Rust core computes the layout, shapes the text, renders on \
the GPU and reports events back the same way. Widgets are templates of the active style, so \
the same app looks at home with Strata Standard, Fluent 2, Material 3 or Fusion.";

/// A sample sentence for a text style.
fn sample(kind: Text) -> &'static str {
    match kind {
        Text::Display => "Interfaces in every language",
        Text::Title => "One core, many bindings",
        Text::Heading => "Layout, text and rendering",
        Text::BodyStrong => "The core never calls into app code.",
        Text::Body => "Everything flows back as events.",
        Text::Label => "Field label",
        Text::Caption => "Last saved two minutes ago",
    }
}

pub(crate) fn view() -> Element<Msg> {
    let scale = Text::ALL.into_iter().fold(stack(), |column, kind| {
        column.child(
            row()
                .u32(prop::ALIGN_ITEMS, align_items::CENTER)
                .px(prop::GAP_COLUMN, GAP * 2.0)
                .child(
                    caption(kind.token())
                        .px(prop::WIDTH, 140.0)
                        .f32(prop::FLEX_SHRINK, 0.0),
                )
                .child(text(kind, sample(kind))),
        )
    });
    let paragraph = stack()
        .child(body(PARAGRAPH).px(prop::MAX_WIDTH, 640.0))
        .child(caption(
            "Body text wraps at word boundaries; the column is at most 640 px wide.",
        ));
    stack()
        .child(section(
            "Type scale",
            "The text styles of the active style: switch the style to compare them.",
            scale,
        ))
        .child(section("Paragraph", "Running text.", paragraph))
}
