//! Lists: a virtual list of 10,000 rows and a navigation list of mail folders.

use strata_ui::ids::{align_items, event_type, focusable, justify_content, prop, role};
use strata_ui::widgets::{badge, navigation_list, tab, virtual_list};
use strata_ui::{Element, row};

use crate::ui::{GAP, body, caption, section, stack};

/// The rows of the virtual list.
const ROWS: u32 = 10_000;
/// The rows provided before the core reports the visible range.
const FIRST_RANGE: (u32, u32) = (0, 24);
/// The height of a row, in px.
const ROW_HEIGHT: f32 = 36.0;

/// The folders of the navigation list: value, label, unread messages.
const FOLDERS: [(&str, &str, u32); 4] = [
    ("inbox", "Inbox", 12),
    ("drafts", "Drafts", 2),
    ("sent", "Sent", 0),
    ("archive", "Archive", 0),
];

#[derive(Clone, Debug)]
pub(crate) enum Msg {
    /// The rows the virtual list needs, first and last inclusive (`VISIBLE_RANGE`).
    Range(u32, u32),
    Select(u32),
    Folder(String),
}

#[derive(Debug)]
pub(crate) struct State {
    range: (u32, u32),
    selected: Option<u32>,
    folder: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            range: FIRST_RANGE,
            selected: None,
            folder: "inbox".to_owned(),
        }
    }
}

impl State {
    pub(crate) fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Range(first, last) => self.range = (first.min(last), last.min(ROWS - 1)),
            Msg::Select(i) => self.selected = Some(i),
            Msg::Folder(value) => self.folder = value,
        }
    }

    pub(crate) fn view(&self) -> Element<Msg> {
        let (first, last) = self.range;
        let rows = (first..=last).map(|i| list_row(i, self.selected == Some(i)));
        let list = virtual_list(ROWS)
            .param("estimated_size", ROW_HEIGHT)
            .param("first_index", first)
            .px(prop::HEIGHT, 320.0)
            .on(event_type::VISIBLE_RANGE, |e| Some(Msg::Range(e.a, e.b)))
            .children(rows);
        let selected = self.selected.map_or_else(
            || {
                "Click a row, or reach it with Tab and press Enter or Space, to select it."
                    .to_owned()
            },
            |i| format!("Selected: {}", row_name(i)),
        );
        let list = stack()
            .child(list)
            .child(body(&selected))
            .child(caption(&format!(
                "Rows {} to {} of 10,000 exist as nodes; the others are virtual.",
                first + 1,
                last + 1
            )));
        let folders = FOLDERS.iter().fold(
            navigation_list(&self.folder).on_value(Msg::Folder),
            |nav, (value, name, unread)| {
                let label = if *unread > 0 {
                    format!("{name} ({unread})")
                } else {
                    (*name).to_owned()
                };
                nav.child(tab(&label, value))
            },
        );
        let (name, unread) = FOLDERS
            .iter()
            .find(|(value, _, _)| *value == self.folder)
            .map_or(("", 0), |(_, name, unread)| (*name, *unread));
        let contents = match unread {
            0 => format!("{name}: no unread messages."),
            1 => format!("{name}: 1 unread message."),
            n => format!("{name}: {n} unread messages."),
        };
        let mail = row()
            .px(prop::GAP_COLUMN, GAP * 2.0)
            .child(folders.px(prop::WIDTH, 200.0))
            .child(body(&contents));
        stack()
            .child(section(
                "Virtual list",
                "10,000 rows; only the visible ones are built. Scroll it with the wheel or \
                 the keyboard.",
                list,
            ))
            .child(section(
                "Navigation list",
                "Picks one entry, like the sidebar of this window.",
                mail,
            ))
    }
}

/// The name of row `i`.
fn row_name(i: u32) -> String {
    format!("Item {:05}", i + 1)
}

/// Row `i` of the virtual list, keyed by its index so scrolling moves nodes instead of
/// rebuilding them. A click, and Enter or Space on the focused row, select it (`ACTIVATE`).
fn list_row(i: u32, selected: bool) -> Element<Msg> {
    let size = match i % 3 {
        0 => "12 KB",
        1 => "1.4 MB",
        _ => "380 KB",
    };
    row()
        .key(i)
        .px(prop::HEIGHT, ROW_HEIGHT)
        .px(prop::PADDING_LEFT, GAP)
        .px(prop::PADDING_RIGHT, GAP)
        .u32(prop::ALIGN_ITEMS, align_items::CENTER)
        .u32(prop::JUSTIFY_CONTENT, justify_content::SPACE_BETWEEN)
        .u32(prop::ROLE, role::LIST_ITEM)
        .flag(prop::SELECTED, selected)
        .u32(prop::FOCUSABLE, focusable::TAB)
        .flag(prop::ACTIVATABLE, true)
        .on_activate(Msg::Select(i))
        .child(body(&row_name(i)))
        .child(if selected {
            badge("Selected").param("tone", "accent")
        } else {
            caption(size)
        })
}

#[cfg(test)]
mod tests {
    use super::{Msg, ROWS, State};

    #[test]
    fn the_visible_range_stays_inside_the_list() {
        let mut state = State::default();
        state.update(Msg::Range(9_990, 20_000));
        assert_eq!(state.range, (9_990, ROWS - 1));
        state.update(Msg::Range(30, 10));
        assert_eq!(state.range, (10, 10));
    }
}
