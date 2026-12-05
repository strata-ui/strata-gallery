//! Inputs: text fields with labels, placeholders, help and errors, a text area, a search field
//! and number fields.

use strata_ui::Element;
use strata_ui::ids::input_kind;
use strata_ui::widgets::{number_field, search_field, text_area, text_field};

use crate::ui::{body, caption, labeled, line, section, stack};

/// What the search field searches.
const WIDGETS: [&str; 16] = [
    "Badge",
    "Button",
    "Card",
    "Checkbox",
    "Collapsible",
    "Dialog",
    "Link",
    "NumberField",
    "Popover",
    "ProgressBar",
    "RadioGroup",
    "SearchField",
    "Slider",
    "Switch",
    "TextField",
    "Tooltip",
];

#[derive(Clone, Debug)]
pub(crate) enum Msg {
    Name(String),
    Email(String),
    Password(String),
    Notes(String),
    Search(String),
    Quantity(f32),
    Price(f32),
}

#[derive(Debug)]
pub(crate) struct State {
    name: String,
    email: String,
    password: String,
    notes: String,
    search: String,
    quantity: f32,
    price: f32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            name: String::new(),
            email: String::new(),
            password: String::new(),
            notes: String::new(),
            search: String::new(),
            quantity: 1.0,
            price: 9.5,
        }
    }
}

impl State {
    pub(crate) fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Name(v) => self.name = v,
            Msg::Email(v) => self.email = v,
            Msg::Password(v) => self.password = v,
            Msg::Notes(v) => self.notes = v,
            Msg::Search(v) => self.search = v,
            Msg::Quantity(v) => self.quantity = v,
            Msg::Price(v) => self.price = v,
        }
    }

    pub(crate) fn view(&self) -> Element<Msg> {
        let email_error = if self.email.is_empty() || self.email.contains('@') {
            ""
        } else {
            "An email address contains an @."
        };
        let password_help = match self.password.chars().count() {
            0 => "At least 8 characters.".to_owned(),
            n if n < 8 => format!("{} more characters.", 8 - n),
            _ => "Strong enough.".to_owned(),
        };
        let greeting = if self.name.trim().is_empty() {
            "Type a name to see it here.".to_owned()
        } else {
            format!("Hello, {}!", self.name.trim())
        };
        let form = stack()
            .child(
                text_field("Name", &self.name)
                    .param("placeholder", "Ada Lovelace")
                    .on_value(Msg::Name),
            )
            .child(
                text_field("Email", &self.email)
                    .param("placeholder", "ada@example.org")
                    .param("kind", input_kind::EMAIL)
                    .param("help", "Used only to sign in.")
                    .param("error", email_error)
                    .on_value(Msg::Email),
            )
            .child(
                text_field("Password", &self.password)
                    .param("kind", input_kind::PASSWORD)
                    .param("help", password_help.as_str())
                    .on_value(Msg::Password),
            )
            .child(text_field("Disabled", "Read only").param("disabled", true))
            .child(body(&greeting));
        let notes = stack()
            .child(
                text_area("Notes", &self.notes)
                    .param("placeholder", "Write a few lines...")
                    .param("rows", 4u32)
                    .on_value(Msg::Notes),
            )
            .child(caption(&format!(
                "{} characters, {} lines",
                self.notes.chars().count(),
                self.notes.lines().count()
            )));
        let needle = self.search.trim().to_lowercase();
        let found: Vec<&str> = WIDGETS
            .into_iter()
            .filter(|w| w.to_lowercase().contains(&needle))
            .collect();
        let results = if found.is_empty() {
            "No widget matches.".to_owned()
        } else {
            found.join(", ")
        };
        let search = stack()
            .child(
                search_field(&self.search)
                    .param("placeholder", "Search widgets")
                    .on_value(Msg::Search),
            )
            .child(body(&results));
        let total = self.quantity * self.price;
        let numbers = stack()
            .child(
                line()
                    .child(labeled(
                        "Quantity",
                        number_field(self.quantity)
                            .param("min", 0.0)
                            .param("max", 99.0)
                            .on_value(Msg::Quantity),
                    ))
                    .child(labeled(
                        "Price",
                        number_field(self.price)
                            .param("min", 0.0)
                            .param("step", 0.5)
                            .param("decimals", 2u32)
                            .on_value(Msg::Price),
                    )),
            )
            .child(body(&format!(
                "{} x {:.2} = {total:.2}",
                self.quantity, self.price
            )));
        stack()
            .child(section(
                "Text fields",
                "Labels, placeholders, help text and validation errors.",
                form,
            ))
            .child(section(
                "Text area",
                "Several lines of text; Enter starts a new line.",
                notes,
            ))
            .child(section(
                "Search field",
                "Filters the widget names as you type.",
                search,
            ))
            .child(section(
                "Number fields",
                "Quantity and price: arrow keys and the buttons step the value.",
                numbers,
            ))
    }
}
