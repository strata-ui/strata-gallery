//! The gallery's own templates (spec 21.1): text in the type scale and colors of the active style,
//! and the window's canvas. Plain `text` nodes and windows do not follow the style's tokens, so
//! without these the gallery would stay black on white in dark mode.

use strata_ui::{App, Application, Element};

/// The widget that fills the window with the style's canvas color; its children go into slot
/// `content`, side by side.
pub(crate) const CANVAS: &str = "GalleryCanvas";

const CANVAS_SOURCE: &str = r#"strata-template version=1

template "GalleryCanvas" {
    role "application"
    slot "content"

    root {
        set flex_direction="row" width="100%" height="100%" background_color="token(bg/canvas)"
        node "slot" name="content" {
            set flex_direction="row" flex_grow=1 flex_shrink=1 min_width="0px" min_height="0px"
        }
    }
}
"#;

/// A text style of the type scale (spec 22: the `type/*` tokens every official style defines).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Text {
    Display,
    Title,
    Heading,
    BodyStrong,
    Body,
    Label,
    Caption,
}

impl Text {
    /// Every text style, largest first.
    pub(crate) const ALL: [Self; 7] = [
        Self::Display,
        Self::Title,
        Self::Heading,
        Self::BodyStrong,
        Self::Body,
        Self::Label,
        Self::Caption,
    ];

    /// The name of the template.
    fn widget(self) -> &'static str {
        match self {
            Self::Display => "GalleryDisplay",
            Self::Title => "GalleryTitle",
            Self::Heading => "GalleryHeading",
            Self::BodyStrong => "GalleryBodyStrong",
            Self::Body => "GalleryBody",
            Self::Label => "GalleryLabel",
            Self::Caption => "GalleryCaption",
        }
    }

    /// The typography token.
    pub(crate) fn token(self) -> &'static str {
        match self {
            Self::Display => "type/display",
            Self::Title => "type/title",
            Self::Heading => "type/heading",
            Self::BodyStrong => "type/body-strong",
            Self::Body => "type/body",
            Self::Label => "type/label",
            Self::Caption => "type/caption",
        }
    }

    /// The heading level for assistive technology; 0 for running text.
    fn level(self) -> u32 {
        match self {
            Self::Display | Self::Title => 1,
            Self::Heading => 2,
            _ => 0,
        }
    }

    fn source(self) -> String {
        let (role, level) = match self.level() {
            0 => ("paragraph", String::new()),
            n => ("heading", format!(" heading_level={n}")),
        };
        let color = if self == Self::Caption {
            "text/secondary"
        } else {
            "text/primary"
        };
        format!(
            r#"strata-template version=1

template "{name}" {{
    role "{role}"
    param "text" type="string" default=""

    root {{
        set flex_direction="column"{level}
        bind label="text"
        node "text" part="text" {{
            set style="token({token})" color="token({color})"
            bind text="text"
        }}
    }}
}}
"#,
            name = self.widget(),
            token = self.token(),
        )
    }
}

/// `text` in style `kind`.
pub(crate) fn text<M: 'static>(kind: Text, text: &str) -> Element<M> {
    Element::widget(kind.widget()).param("text", text)
}

/// Adds the gallery's templates; views may use them afterwards.
pub(crate) fn install<A: Application>(app: &mut App<A>) {
    app.add_template(CANVAS, CANVAS_SOURCE);
    for kind in Text::ALL {
        app.add_template(kind.widget(), kind.source());
    }
}

#[cfg(test)]
mod tests {
    use super::Text;

    #[test]
    fn every_text_style_has_its_own_template() {
        let mut names: Vec<&str> = Text::ALL.iter().map(|t| t.widget()).collect();
        names.dedup();
        assert_eq!(names.len(), Text::ALL.len());
        let title = Text::Title.source();
        assert!(title.contains("template \"GalleryTitle\""), "{title}");
        assert!(title.contains("heading_level=1"), "{title}");
        assert!(Text::Caption.source().contains("token(text/secondary)"));
    }
}
