//! The pages of the gallery, one module each. A page is a state with messages: `update` changes
//! it, `view` shows it; the gallery keeps every page's state, so switching pages loses nothing.

mod buttons;
mod containers;
mod feedback;
mod inputs;
mod lists;
mod overlays;
mod selection;
mod typography;

use strata_ui::Element;

/// A page of the gallery.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Page {
    #[default]
    Buttons,
    Inputs,
    Selection,
    Feedback,
    Containers,
    Overlays,
    Lists,
    Typography,
}

impl Page {
    /// Every page, in the order of the navigation.
    pub(crate) const ALL: [Self; 8] = [
        Self::Buttons,
        Self::Inputs,
        Self::Selection,
        Self::Feedback,
        Self::Containers,
        Self::Overlays,
        Self::Lists,
        Self::Typography,
    ];

    /// The name in the navigation and in the header.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Buttons => "Buttons",
            Self::Inputs => "Inputs",
            Self::Selection => "Selection",
            Self::Feedback => "Feedback",
            Self::Containers => "Containers",
            Self::Overlays => "Overlays",
            Self::Lists => "Lists",
            Self::Typography => "Typography",
        }
    }

    /// The name on the command line and the value of the navigation entry.
    pub(crate) fn slug(self) -> &'static str {
        match self {
            Self::Buttons => "buttons",
            Self::Inputs => "inputs",
            Self::Selection => "selection",
            Self::Feedback => "feedback",
            Self::Containers => "containers",
            Self::Overlays => "overlays",
            Self::Lists => "lists",
            Self::Typography => "typography",
        }
    }

    /// One sentence under the page title.
    pub(crate) fn about(self) -> &'static str {
        match self {
            Self::Buttons => "Buttons, toggle buttons, links and toolbars start actions.",
            Self::Inputs => "Text, number and search fields take what the user types.",
            Self::Selection => "Checkboxes, radio buttons, switches and sliders choose values.",
            Self::Feedback => "Progress, badges, tags and toasts tell the user what happens.",
            Self::Containers => "Cards, collapsibles, tabs, dividers and splitters group content.",
            Self::Overlays => "Tooltips, popovers and dialogs float above the window.",
            Self::Lists => "A virtual list shows 10,000 rows; a navigation list picks one entry.",
            Self::Typography => "The type scale of the active style, from display to caption.",
        }
    }
}

/// A message of one page.
#[derive(Clone, Debug)]
pub(crate) enum Msg {
    Buttons(buttons::Msg),
    Inputs(inputs::Msg),
    Selection(selection::Msg),
    Feedback(feedback::Msg),
    Containers(containers::Msg),
    Overlays(overlays::Msg),
    Lists(lists::Msg),
}

impl Msg {
    /// Opens every overlay a page shows on request, for the headless check.
    pub(crate) fn open_overlays() -> [Self; 3] {
        [
            Self::Feedback(feedback::Msg::ShowToast(feedback::ToastKind::Saved)),
            Self::Overlays(overlays::Msg::OpenPopover),
            Self::Overlays(overlays::Msg::OpenDialog),
        ]
    }
}

/// The state of every page.
#[derive(Debug, Default)]
pub(crate) struct Pages {
    buttons: buttons::State,
    inputs: inputs::State,
    selection: selection::State,
    feedback: feedback::State,
    containers: containers::State,
    overlays: overlays::State,
    lists: lists::State,
}

impl Pages {
    pub(crate) fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Buttons(m) => self.buttons.update(m),
            Msg::Inputs(m) => self.inputs.update(m),
            Msg::Selection(m) => self.selection.update(m),
            Msg::Feedback(m) => self.feedback.update(m),
            Msg::Containers(m) => self.containers.update(m),
            Msg::Overlays(m) => self.overlays.update(m),
            Msg::Lists(m) => self.lists.update(m),
        }
    }

    /// The content of `page`.
    pub(crate) fn view(&self, page: Page) -> Element<Msg> {
        match page {
            Page::Buttons => self.buttons.view().map(Msg::Buttons),
            Page::Inputs => self.inputs.view().map(Msg::Inputs),
            Page::Selection => self.selection.view().map(Msg::Selection),
            Page::Feedback => self.feedback.view().map(Msg::Feedback),
            Page::Containers => self.containers.view().map(Msg::Containers),
            Page::Overlays => self.overlays.view().map(Msg::Overlays),
            Page::Lists => self.lists.view().map(Msg::Lists),
            Page::Typography => typography::view(),
        }
    }
}
