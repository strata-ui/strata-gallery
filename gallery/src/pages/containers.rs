//! Containers: a card with actions, collapsibles, tabs, dividers and a splitter.

use strata_ui::Element;
use strata_ui::ids::prop;
use strata_ui::widgets::{button, card, collapsible, divider, splitter, tab, tabs};

use crate::ui::{GAP, body, caption, line, section, stack, subheading};

/// The questions of the collapsible demo: title, answer.
const FAQ: [(&str, &str); 3] = [
    (
        "What is Strata?",
        "One UI core for every programming language: apps describe the interface, the core \
         lays it out and renders it on the GPU.",
    ),
    (
        "Which styles are official?",
        "Strata Standard, Fluent 2, Material 3 and Fusion; the header of the gallery switches \
         between them.",
    ),
    (
        "Are widgets built into the core?",
        "No. Widgets are templates of the style; only a few smart primitives live in the core.",
    ),
];

/// The tabs of the tab demo: value, label, panel text.
const TABS: [(&str, &str, &str); 3] = [
    (
        "overview",
        "Overview",
        "A tab list selects one panel; the arrow keys move between tabs.",
    ),
    (
        "details",
        "Details",
        "Each tab is a Tab widget with a label and a value.",
    ),
    (
        "history",
        "History",
        "The app keeps the selected value in its model.",
    ),
];

#[derive(Clone, Debug)]
pub(crate) enum Msg {
    Archive,
    Share,
    Expanded(usize, bool),
    Tab(String),
    Ratio(f32),
}

#[derive(Debug)]
pub(crate) struct State {
    archived: bool,
    shared: u32,
    expanded: [bool; 3],
    tab: String,
    ratio: f32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            archived: false,
            shared: 0,
            expanded: [true, false, false],
            tab: "overview".to_owned(),
            ratio: 0.35,
        }
    }
}

impl State {
    pub(crate) fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Archive => self.archived = !self.archived,
            Msg::Share => self.shared += 1,
            Msg::Expanded(i, open) => {
                if let Some(e) = self.expanded.get_mut(i) {
                    *e = open;
                }
            }
            Msg::Tab(value) => self.tab = value,
            Msg::Ratio(r) => self.ratio = r,
        }
    }

    pub(crate) fn view(&self) -> Element<Msg> {
        let status = match (self.archived, self.shared) {
            (true, _) => "Archived.".to_owned(),
            (false, 0) => "Active, not shared yet.".to_owned(),
            (false, 1) => "Active, shared once.".to_owned(),
            (false, n) => format!("Active, shared {n} times."),
        };
        let project = card("Project Aurora")
            .child(
                stack()
                    .child(body(
                        "A card groups the content of one object; its actions sit at the bottom.",
                    ))
                    .child(caption(&status)),
            )
            .slot(
                "actions",
                button("Share", Msg::Share).param("variant", "primary"),
            )
            .slot(
                "actions",
                button(
                    if self.archived { "Restore" } else { "Archive" },
                    Msg::Archive,
                ),
            );
        let faq = FAQ
            .iter()
            .enumerate()
            .fold(stack(), |column, (i, (question, answer))| {
                let open = self.expanded.get(i).copied().unwrap_or(false);
                column.child(
                    collapsible(question, open)
                        .on_param("expanded", move |open: bool| Msg::Expanded(i, open))
                        .child(body(answer)),
                )
            });
        let panel = TABS
            .iter()
            .find(|(value, _, _)| *value == self.tab)
            .map_or("", |(_, _, text)| text);
        let tab_demo = TABS
            .iter()
            .fold(tabs(&self.tab).on_value(Msg::Tab), |t, (value, name, _)| {
                t.child(tab(name, value))
            })
            .slot(
                "panel",
                stack().px(prop::PADDING_TOP, GAP).child(body(panel)),
            );
        let dividers = stack()
            .child(body("Above the divider"))
            .child(divider())
            .child(body("Below the divider"))
            .child(
                line()
                    .px(prop::HEIGHT, 24.0)
                    .child(body("Left"))
                    .child(divider().param("orientation", "vertical"))
                    .child(body("Middle"))
                    .child(divider().param("orientation", "vertical"))
                    .child(body("Right")),
            );
        let pane = |name: &str, text: &str| {
            stack()
                .px(prop::PADDING_LEFT, GAP)
                .px(prop::PADDING_RIGHT, GAP)
                .px(prop::PADDING_TOP, GAP)
                .child(subheading(name))
                .child(caption(text))
        };
        let split = stack()
            .child(
                splitter(
                    self.ratio,
                    pane("Files", "Drag the handle between the panes."),
                    pane("Preview", "Both panes keep a minimum width."),
                )
                .px(prop::HEIGHT, 160.0)
                .on_param("ratio", Msg::Ratio),
            )
            .child(caption(&format!(
                "Split at {:.0} % / {:.0} %",
                self.ratio * 100.0,
                (1.0 - self.ratio) * 100.0
            )));
        stack()
            .child(project)
            .child(section(
                "Collapsibles",
                "Each section opens and closes on its own.",
                faq,
            ))
            .child(section("Tabs", "One panel at a time.", tab_demo))
            .child(section(
                "Dividers",
                "Horizontal and vertical separators.",
                dividers,
            ))
            .child(section(
                "Splitter",
                "Two panes sharing their space at a ratio.",
                split,
            ))
    }
}
