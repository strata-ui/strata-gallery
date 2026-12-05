//! Overlays: tooltips in four placements, a popover with filters and a confirmation dialog.

use strata_ui::Element;
use strata_ui::ids::placement;
use strata_ui::widgets::{button, checkbox, dialog, popover, tooltip};

use crate::ui::{body, caption, line, section, stack};

/// The tooltip placements: value, button label.
const PLACEMENTS: [(u32, &str); 4] = [
    (placement::TOP, "Top"),
    (placement::BOTTOM, "Bottom"),
    (placement::LEFT, "Left"),
    (placement::RIGHT, "Right"),
];

/// The filters of the popover.
const FILTERS: [&str; 3] = ["Images", "Documents", "Archives"];

#[derive(Clone, Copy, Debug)]
pub(crate) enum Msg {
    /// A button under a tooltip was pressed; it only demonstrates the tooltip.
    TipTarget,
    TogglePopover,
    /// Opens the popover whatever its state (the headless check).
    OpenPopover,
    PopoverClosed,
    Filter(usize, bool),
    OpenDialog,
    /// Cancel or Escape.
    CloseDialog,
    Delete,
    Restore,
}

#[derive(Debug)]
pub(crate) struct State {
    popover: bool,
    filters: [bool; 3],
    dialog: bool,
    deleted: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            popover: false,
            filters: [true, true, false],
            dialog: false,
            deleted: false,
        }
    }
}

impl State {
    pub(crate) fn update(&mut self, msg: Msg) {
        match msg {
            Msg::TipTarget => {}
            Msg::TogglePopover => self.popover = !self.popover,
            Msg::OpenPopover => self.popover = true,
            Msg::PopoverClosed => self.popover = false,
            Msg::Filter(i, on) => {
                if let Some(f) = self.filters.get_mut(i) {
                    *f = on;
                }
            }
            Msg::OpenDialog => self.dialog = true,
            Msg::CloseDialog => self.dialog = false,
            Msg::Delete => {
                self.dialog = false;
                self.deleted = true;
            }
            Msg::Restore => self.deleted = false,
        }
    }

    pub(crate) fn view(&self) -> Element<Msg> {
        let tooltips = PLACEMENTS.iter().fold(line(), |row, (place, name)| {
            row.child(
                tooltip(
                    &format!("A tooltip {}", name.to_lowercase()),
                    button(name, Msg::TipTarget),
                )
                .param("placement", *place),
            )
        });
        let shown: Vec<&str> = FILTERS
            .iter()
            .zip(self.filters)
            .filter_map(|(name, on)| on.then_some(*name))
            .collect();
        let shown = if shown.is_empty() {
            "Showing nothing.".to_owned()
        } else {
            format!("Showing {}.", shown.join(", "))
        };
        let filters = FILTERS
            .iter()
            .enumerate()
            .fold(stack(), |column, (i, name)| {
                let on = self.filters.get(i).copied().unwrap_or(false);
                column.child(checkbox(name, on).on_toggle(move |on| Msg::Filter(i, on)))
            });
        // the popover opens at its own place: right after the button
        let pop = line()
            .child(button("Filters", Msg::TogglePopover))
            .child(
                popover(self.popover)
                    .on_dismiss(Msg::PopoverClosed)
                    .child(stack().child(caption("Show file types")).child(filters)),
            )
            .child(body(&shown));
        let modal = if self.deleted {
            line()
                .child(body("Project Aurora was deleted."))
                .child(button("Restore", Msg::Restore).param("variant", "ghost"))
        } else {
            line().child(button("Delete project...", Msg::OpenDialog).param("variant", "danger"))
        };
        let modal = stack().child(modal).child(
            dialog("Delete Project Aurora?", self.dialog)
                .on_dismiss(Msg::CloseDialog)
                .child(body(
                    "The project and its 12 files are removed. This cannot be undone.",
                ))
                .slot("actions", button("Cancel", Msg::CloseDialog))
                .slot(
                    "actions",
                    button("Delete", Msg::Delete).param("variant", "danger"),
                ),
        );
        stack()
            .child(section(
                "Tooltips",
                "Hover or focus a button; the tooltip opens after a short delay.",
                tooltips,
            ))
            .child(section(
                "Popover",
                "Floats next to its anchor; Escape or a click outside closes it.",
                pop,
            ))
            .child(section(
                "Dialog",
                "A modal dialog asks before a destructive action.",
                modal,
            ))
    }
}
