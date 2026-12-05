//! Selection: checkboxes with a mixed parent, a radio group, switches and sliders with live
//! values.

use strata_ui::Element;
use strata_ui::ids::prop;
use strata_ui::widgets::{checkbox, radio, radio_group, slider, switch};

use crate::ui::{body, line, section, stack};

/// The width of the sliders, in px.
const SLIDER_WIDTH: f32 = 280.0;

/// The channels of the checkbox demo.
const CHANNELS: [&str; 3] = ["Email", "SMS", "Push"];

/// The shipping options: value, label, what it means.
const SHIPPING: [(&str, &str, &str); 3] = [
    ("standard", "Standard", "Arrives in 3 to 5 days, free."),
    ("express", "Express", "Arrives in 1 to 2 days for 6.90."),
    (
        "overnight",
        "Overnight",
        "Arrives tomorrow morning for 14.90.",
    ),
];

#[derive(Clone, Debug)]
pub(crate) enum Msg {
    /// The parent checkbox: every channel on or off.
    AllChannels(bool),
    Channel(usize, bool),
    Shipping(String),
    WiFi(bool),
    Bluetooth(bool),
    Airplane(bool),
    Volume(f32),
    Brightness(f32),
}

#[derive(Debug)]
pub(crate) struct State {
    channels: [bool; 3],
    shipping: String,
    wifi: bool,
    bluetooth: bool,
    airplane: bool,
    /// 0 to 100 in steps of 1.
    volume: f32,
    /// 0 to 1, continuous.
    brightness: f32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            channels: [true, false, false],
            shipping: "standard".to_owned(),
            wifi: true,
            bluetooth: false,
            airplane: false,
            volume: 40.0,
            brightness: 0.75,
        }
    }
}

impl State {
    pub(crate) fn update(&mut self, msg: Msg) {
        match msg {
            Msg::AllChannels(on) => self.channels = [on; 3],
            Msg::Channel(i, on) => {
                if let Some(channel) = self.channels.get_mut(i) {
                    *channel = on;
                }
            }
            Msg::Shipping(value) => self.shipping = value,
            Msg::WiFi(on) => self.wifi = on,
            Msg::Bluetooth(on) => self.bluetooth = on,
            Msg::Airplane(on) => self.airplane = on,
            Msg::Volume(v) => self.volume = v,
            Msg::Brightness(v) => self.brightness = v,
        }
    }

    pub(crate) fn view(&self) -> Element<Msg> {
        let on = self.channels.iter().filter(|c| **c).count();
        let parent = checkbox("All notifications", on == CHANNELS.len())
            .param("mixed", on > 0 && on < CHANNELS.len())
            .on_toggle(Msg::AllChannels);
        let children = CHANNELS
            .iter()
            .enumerate()
            .fold(stack(), |column, (i, name)| {
                let checked = self.channels.get(i).copied().unwrap_or(false);
                column.child(checkbox(name, checked).on_toggle(move |on| Msg::Channel(i, on)))
            });
        let checkboxes = stack()
            .child(parent)
            .child(children.px(prop::PADDING_LEFT, 28.0))
            .child(checkbox("Disabled", true).param("disabled", true));
        let delivery = SHIPPING
            .iter()
            .find(|(value, _, _)| *value == self.shipping)
            .map_or("", |(_, _, about)| about);
        let radios = SHIPPING.iter().fold(
            radio_group(&self.shipping).on_value(Msg::Shipping),
            |group, (value, name, _)| group.child(radio(name, value)),
        );
        let shipping = stack().child(radios).child(body(delivery));
        let wireless = if self.airplane {
            "Airplane mode: wireless is off."
        } else {
            match (self.wifi, self.bluetooth) {
                (true, true) => "Wi-Fi and Bluetooth are on.",
                (true, false) => "Wi-Fi is on.",
                (false, true) => "Bluetooth is on.",
                (false, false) => "Wireless is off.",
            }
        };
        let switches = stack()
            .child(switch("Airplane mode", self.airplane).on_toggle(Msg::Airplane))
            .child(
                switch("Wi-Fi", self.wifi)
                    .param("disabled", self.airplane)
                    .on_toggle(Msg::WiFi),
            )
            .child(
                switch("Bluetooth", self.bluetooth)
                    .param("disabled", self.airplane)
                    .on_toggle(Msg::Bluetooth),
            )
            .child(body(wireless));
        let sliders = stack()
            .child(
                line()
                    .child(
                        slider(self.volume, 0.0, 100.0)
                            .param("step", 1.0)
                            .px(prop::WIDTH, SLIDER_WIDTH)
                            .on_value(Msg::Volume),
                    )
                    .child(body(&format!("Volume {:.0}", self.volume))),
            )
            .child(
                line()
                    .child(
                        slider(self.brightness, 0.0, 1.0)
                            .px(prop::WIDTH, SLIDER_WIDTH)
                            .on_value(Msg::Brightness),
                    )
                    .child(body(&format!(
                        "Brightness {:.0} %",
                        self.brightness * 100.0
                    ))),
            )
            .child(
                slider(0.3, 0.0, 1.0)
                    .px(prop::WIDTH, SLIDER_WIDTH)
                    .param("disabled", true),
            );
        stack()
            .child(section(
                "Checkboxes",
                "The parent shows a mixed state while only some channels are on.",
                checkboxes,
            ))
            .child(section(
                "Radio group",
                "Exactly one option; the arrow keys move the selection.",
                shipping,
            ))
            .child(section(
                "Switches",
                "Switches take effect at once; airplane mode disables the others.",
                switches,
            ))
            .child(section(
                "Sliders",
                "A stepped and a continuous slider; the labels follow the values.",
                sliders,
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Msg, State};

    #[test]
    fn the_parent_checkbox_sets_every_channel() {
        let mut state = State::default();
        state.update(Msg::AllChannels(true));
        assert_eq!(state.channels, [true; 3]);
        state.update(Msg::Channel(1, false));
        assert_eq!(state.channels, [true, false, true]);
        // an index outside the channels changes nothing
        state.update(Msg::Channel(7, false));
        assert_eq!(state.channels, [true, false, true]);
    }
}
