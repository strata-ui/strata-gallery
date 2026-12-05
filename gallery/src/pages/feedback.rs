//! Feedback: a settable progress bar, an indeterminate one, spinners, badges, removable tags,
//! avatars and toasts.

use strata_ui::Element;
use strata_ui::ids::prop;
use strata_ui::widgets::{avatar, badge, button, progress_bar, slider, spinner, tag, toast};

use crate::ui::{body, caption, line, section, stack};

/// The tones of badges and tags.
const TONES: [&str; 5] = ["neutral", "accent", "success", "warning", "danger"];

/// The tags shown at the start and after "Restore".
const TAGS: [&str; 5] = ["rust", "gpu", "layout", "accessibility", "text"];

/// What a toast reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToastKind {
    Saved,
    Failed,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Msg {
    /// Sets the upload progress (0 to 1).
    Progress(f32),
    /// Moves the progress by a step, clamped to 0..1.
    Step(f32),
    RemoveTag(&'static str),
    RestoreTags,
    ShowToast(ToastKind),
    /// The toast's action button.
    Undo,
    /// The toast closed: timed out, dismissed or after its action.
    ToastClosed,
}

#[derive(Debug)]
pub(crate) struct State {
    progress: f32,
    tags: Vec<&'static str>,
    toast: Option<ToastKind>,
    /// What the last toast action did.
    status: &'static str,
}

impl Default for State {
    fn default() -> Self {
        Self {
            progress: 0.35,
            tags: TAGS.to_vec(),
            toast: None,
            status: "",
        }
    }
}

impl State {
    pub(crate) fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Progress(v) => self.progress = v.clamp(0.0, 1.0),
            Msg::Step(d) => self.progress = (self.progress + d).clamp(0.0, 1.0),
            Msg::RemoveTag(name) => self.tags.retain(|t| *t != name),
            Msg::RestoreTags => self.tags = TAGS.to_vec(),
            Msg::ShowToast(kind) => {
                self.toast = Some(kind);
                self.status = "";
            }
            Msg::Undo => {
                self.toast = None;
                self.status = "The change was undone.";
            }
            Msg::ToastClosed => self.toast = None,
        }
    }

    pub(crate) fn view(&self) -> Element<Msg> {
        let done = self.progress >= 1.0;
        let progress = stack()
            .child(
                progress_bar(self.progress)
                    .param("label", if done { "Upload complete" } else { "Uploading" })
                    .param("show_value", true),
            )
            .child(
                line()
                    .child(button("-10 %", Msg::Step(-0.1)).param("disabled", self.progress <= 0.0))
                    .child(button("+10 %", Msg::Step(0.1)).param("disabled", done))
                    .child(
                        slider(self.progress, 0.0, 1.0)
                            .px(prop::WIDTH, 240.0)
                            .on_value(Msg::Progress),
                    )
                    .child(button("Reset", Msg::Progress(0.0)).param("variant", "ghost")),
            );
        let busy = stack()
            .child(progress_bar(f32::NAN).param("label", "Connecting"))
            .child(
                line()
                    .child(spinner().param("size", "sm"))
                    .child(spinner().param("size", "md"))
                    .child(spinner().param("size", "lg"))
                    .child(caption("Small, medium and large spinners")),
            );
        let badges = TONES.iter().fold(line(), |row, tone| {
            row.child(badge(&capitalized(tone)).param("tone", *tone))
        });
        let tags = if self.tags.is_empty() {
            line().child(caption("Every tag was removed."))
        } else {
            self.tags
                .iter()
                .zip(TONES.iter().cycle())
                .fold(line(), |row, (name, tone)| {
                    row.child(
                        tag(name)
                            .key(*name)
                            .param("tone", *tone)
                            .param("removable", true)
                            .on_activate(Msg::RemoveTag(name)),
                    )
                })
        };
        let tags = stack().child(tags).child(
            line().child(
                button("Restore tags", Msg::RestoreTags)
                    .param("variant", "ghost")
                    .param("disabled", self.tags.len() == TAGS.len()),
            ),
        );
        let avatars = line()
            .child(avatar("AL"))
            .child(avatar("GH"))
            .child(avatar("KJ"))
            .child(body("Initials stand in until an image is set."));
        let (message, tone, action) = match self.toast {
            Some(ToastKind::Failed) => ("Could not reach the server.", "danger", ""),
            _ => ("Changes saved.", "success", "Undo"),
        };
        let toasts = stack()
            .child(
                line()
                    .child(
                        button("Save changes", Msg::ShowToast(ToastKind::Saved))
                            .param("variant", "primary"),
                    )
                    .child(button(
                        "Simulate an error",
                        Msg::ShowToast(ToastKind::Failed),
                    )),
            )
            .child(body(self.status))
            .child(
                toast(message, self.toast.is_some())
                    .param("tone", tone)
                    .param("action_label", action)
                    .param("duration_ms", 4000u32)
                    .on_activate(Msg::Undo)
                    .on_dismiss(Msg::ToastClosed),
            );
        stack()
            .child(section(
                "Progress",
                "A determinate progress bar; the buttons and the slider set it.",
                progress,
            ))
            .child(section(
                "Busy",
                "When the duration is unknown: an indeterminate bar and spinners.",
                busy,
            ))
            .child(section(
                "Badges",
                "Short status labels in five tones.",
                badges,
            ))
            .child(section(
                "Tags",
                "Removable tags; the x button removes one.",
                tags,
            ))
            .child(section("Avatars", "A person, by initials.", avatars))
            .child(section(
                "Toasts",
                "Short notices at the edge of the window; they close by themselves.",
                toasts,
            ))
    }
}

/// `tone` with a capital first letter, as a badge label.
fn capitalized(tone: &str) -> String {
    let mut chars = tone.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::{Msg, State, TAGS, ToastKind, capitalized};

    #[test]
    fn progress_stays_between_zero_and_one() {
        let mut state = State::default();
        state.update(Msg::Progress(1.5));
        assert!((state.progress - 1.0).abs() < f32::EPSILON);
        state.update(Msg::Step(-3.0));
        assert!(state.progress.abs() < f32::EPSILON);
    }

    #[test]
    fn tags_come_back_and_undo_closes_the_toast() {
        let mut state = State::default();
        state.update(Msg::RemoveTag("gpu"));
        assert!(!state.tags.contains(&"gpu"));
        state.update(Msg::RestoreTags);
        assert_eq!(state.tags, TAGS);
        state.update(Msg::ShowToast(ToastKind::Saved));
        state.update(Msg::Undo);
        assert_eq!(state.toast, None);
        assert_eq!(capitalized("warning"), "Warning");
    }
}
