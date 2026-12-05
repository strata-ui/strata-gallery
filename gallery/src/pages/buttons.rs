//! Buttons: variants, sizes, states, toggle buttons, links and a toolbar.

use strata_ui::Element;
use strata_ui::widgets::{button, link, toggle_button, toolbar};

use crate::ui::{body, line, section, stack};

#[derive(Clone, Copy, Debug)]
pub(crate) enum Msg {
    /// A button or link was activated; the text names it.
    Pressed(&'static str),
    Bold(bool),
    Italic(bool),
    Underline(bool),
}

#[derive(Debug, Default)]
pub(crate) struct State {
    /// The last action and how often it ran in a row.
    last: Option<(&'static str, u32)>,
    bold: bool,
    italic: bool,
    underline: bool,
}

impl State {
    pub(crate) fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Pressed(name) => {
                self.last = match self.last {
                    Some((last, n)) if last == name => Some((name, n + 1)),
                    _ => Some((name, 1)),
                };
            }
            Msg::Bold(on) => self.bold = on,
            Msg::Italic(on) => self.italic = on,
            Msg::Underline(on) => self.underline = on,
        }
    }

    pub(crate) fn view(&self) -> Element<Msg> {
        let status = match self.last {
            None => "Nothing pressed yet.".to_owned(),
            Some((name, 1)) => format!("Pressed: {name}"),
            Some((name, n)) => format!("Pressed: {name} ({n} times)"),
        };
        let variants = line()
            .child(button("Primary", Msg::Pressed("Primary")).param("variant", "primary"))
            .child(button("Secondary", Msg::Pressed("Secondary")))
            .child(button("Ghost", Msg::Pressed("Ghost")).param("variant", "ghost"))
            .child(button("Delete", Msg::Pressed("Delete")).param("variant", "danger"));
        let sizes = line()
            .child(button("Small", Msg::Pressed("Small")).param("size", "sm"))
            .child(button("Medium", Msg::Pressed("Medium")).param("size", "md"))
            .child(
                button("Large", Msg::Pressed("Large"))
                    .param("size", "lg")
                    .param("variant", "primary"),
            )
            .child(
                button("Disabled", Msg::Pressed("Disabled"))
                    .param("disabled", true)
                    .param("variant", "primary"),
            )
            .child(button("Disabled", Msg::Pressed("Disabled")).param("disabled", true));
        let format: Vec<&str> = [
            (self.bold, "bold"),
            (self.italic, "italic"),
            (self.underline, "underlined"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect();
        let format = if format.is_empty() {
            "Plain text.".to_owned()
        } else {
            format!("Text is {}.", format.join(", "))
        };
        let toggles = stack()
            .child(
                line()
                    .child(toggle_button("Bold", self.bold).on_toggle(Msg::Bold))
                    .child(toggle_button("Italic", self.italic).on_toggle(Msg::Italic))
                    .child(toggle_button("Underline", self.underline).on_toggle(Msg::Underline)),
            )
            .child(body(&format));
        let links = line()
            .child(link(
                "Strata on GitLab",
                "https://code.moddingforge.com/strata/strata",
                Msg::Pressed("Strata on GitLab"),
            ))
            .child(link(
                "Organisation rules",
                "https://code.moddingforge.com/strata/strata/-/blob/master/docs/rules/README.md",
                Msg::Pressed("Organisation rules"),
            ));
        let tools = toolbar()
            .child(button("Cut", Msg::Pressed("Cut")).param("variant", "ghost"))
            .child(button("Copy", Msg::Pressed("Copy")).param("variant", "ghost"))
            .child(button("Paste", Msg::Pressed("Paste")).param("variant", "ghost"));
        stack()
            .child(body(&status))
            .child(section(
                "Variants",
                "Primary for the main action of a view, danger for destructive ones.",
                variants,
            ))
            .child(section(
                "Sizes and states",
                "Three sizes; a disabled button ignores pointer and keyboard.",
                sizes,
            ))
            .child(section(
                "Toggle buttons",
                "A toggle button keeps its state until it is pressed again.",
                toggles,
            ))
            .child(section(
                "Links",
                "Links report activation; the app decides what to open.",
                links,
            ))
            .child(section(
                "Toolbar",
                "A toolbar is one tab stop; the arrow keys move between its buttons.",
                tools,
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Msg, State};

    #[test]
    fn pressing_the_same_button_again_counts() {
        let mut state = State::default();
        state.update(Msg::Pressed("Primary"));
        state.update(Msg::Pressed("Primary"));
        assert_eq!(state.last, Some(("Primary", 2)));
        state.update(Msg::Pressed("Ghost"));
        assert_eq!(state.last, Some(("Ghost", 1)));
    }
}
