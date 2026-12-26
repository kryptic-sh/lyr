//! The Bluetooth controller as the module's source and the Bluetooth menu
//! (`docs/menus.md#bluetooth`) see it: the adapter,
//! its devices, and what the menu does to them. The platforms' sources fill
//! it in (`lyr_sources::bluetooth`).

use lyr_config::Theme;

use crate::draw::{
    DrawList,
    Size,
    switch,
};
use crate::hit::{
    Rect,
    Regions,
};
use crate::menu::{
    self,
    button_width,
};
pub use crate::menu::{
    GAP,
    PADDING,
};

/// The adapter's properties the module uses (`org.bluez.Adapter1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adapter {
    /// Its object path, which identifies it.
    pub path: String,
    pub powered: bool,
    /// The menu's switches, and whether a scan is running.
    pub discoverable: bool,
    pub pairable: bool,
    pub discovering: bool,
    /// `PowerState`, which BlueZ marks experimental and may not send;
    /// `off-blocked` is an rfkill block.
    pub power_state: Option<String>,
    /// What the platform's Bluetooth stack lets the menu do with it.
    pub abilities: Abilities,
}

/// What a platform's Bluetooth stack lets the menu do: the switches and
/// device buttons it draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Abilities {
    /// The Discoverable and Pairable switches.
    pub visibility: bool,
    /// Connecting and disconnecting a paired device.
    pub connect: bool,
    pub trust: bool,
    pub rename: bool,
    /// Forgetting a device a scan found, before it pairs.
    pub forget_unpaired: bool,
    /// A paired device's Settings button, where the platform connects it.
    pub settings: bool,
}

impl Abilities {
    /// BlueZ does everything the menu asks.
    pub const BLUEZ: Self = Self {
        visibility: true,
        connect: true,
        trust: true,
        rename: true,
        forget_unpaired: true,
        settings: false,
    };

    /// Windows lets a program switch the radio, scan, pair and unpair;
    /// connecting a paired device is Settings' (`docs/menus.md`).
    pub const WINDOWS: Self = Self {
        visibility: false,
        connect: false,
        trust: false,
        rename: false,
        forget_unpaired: false,
        settings: true,
    };
}

/// A device's properties the module uses (`org.bluez.Device1`, and
/// `org.bluez.Battery1` when the device reports its battery).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// Its object path, which identifies it.
    pub path: String,
    pub alias: String,
    pub connected: bool,
    /// Paired with this machine; a device a scan found is not.
    pub paired: bool,
    pub trusted: bool,
    pub battery: Option<u8>,
}

/// One of the adapter's switches in the Bluetooth menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    Powered,
    Discoverable,
    Pairable,
}

/// What the Bluetooth menu does to a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceAction {
    Connect,
    Disconnect,
    Pair,
    Trust,
    Untrust,
}

impl DeviceAction {
    /// The button it is on: an action and its opposite share one.
    const fn button(self) -> Self {
        match self {
            Self::Connect | Self::Disconnect => Self::Connect,
            Self::Trust | Self::Untrust => Self::Trust,
            Self::Pair => Self::Pair,
        }
    }

    /// Its verb as it goes on.
    const fn doing(self) -> &'static str {
        match self {
            Self::Connect => "Connecting",
            Self::Disconnect => "Disconnecting",
            Self::Pair => "Pairing",
            Self::Trust => "Trusting",
            Self::Untrust => "Untrusting",
        }
    }

    /// What the menu says when doing it to the device named `device` failed
    /// because `why`.
    #[must_use]
    pub fn failed(self, device: &str, why: &str) -> String {
        format!("{} {device} failed: {why}", self.doing())
    }
}

/// What the pairing agent asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Question {
    /// Does the device show this passkey?
    Confirm(u32),
    /// May the device pair?
    Authorize,
    /// May the device connect to a service?
    AuthorizeService,
    /// What is the device's PIN? Asked of a device that pairs the legacy way.
    Pin,
}

/// The longest PIN BlueZ takes; it refuses an empty one too
/// (`pincode_reply` in its `src/agent.c`).
pub const PIN_LENGTH: usize = 16;

/// The answer to the pairing agent's question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    Yes,
    No,
    /// The PIN typed in.
    Pin(String),
}

/// A question waiting at the top of the menu, about the device named
/// `device`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ask<'a> {
    pub device: &'a str,
    pub question: Question,
    /// What has been typed for a [`Question::Pin`].
    pub typed: &'a str,
}

impl Ask<'_> {
    /// The question in words.
    #[must_use]
    pub fn text(&self) -> String {
        let device = self.device;
        match self.question {
            Question::Confirm(passkey) => format!("Pair with {device}? Passkey {passkey:06}"),
            Question::Authorize => format!("Let {device} pair?"),
            Question::AuthorizeService => format!("Let {device} connect?"),
            Question::Pin => format!("PIN for {device}"),
        }
    }
}

/// The row at the top of the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Header<'a> {
    /// The pairing agent's question.
    Ask(Ask<'a>),
    /// A new name for the device named `device`, `typed` so far. An empty
    /// one gives the device back the name it reports.
    Rename { device: &'a str, typed: &'a str },
    /// What went wrong doing something to a device, until OK.
    Failed(&'a str),
}

impl<'a> Header<'a> {
    /// What it asks, in words.
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::Ask(ask) => ask.text(),
            Self::Rename { device, .. } => format!("Name for {device}"),
            Self::Failed(message) => (*message).to_owned(),
        }
    }

    /// Its buttons, left to right, with what each answers.
    const fn answers(self) -> &'static [(&'static str, bool)] {
        match self {
            Self::Failed(_) => &[("OK", true)],
            _ if self.typed().is_some() => &[("OK", true), ("Cancel", false)],
            _ => &[("Yes", true), ("No", false)],
        }
    }

    /// What has been typed, when it asks for typing.
    #[must_use]
    pub const fn typed(self) -> Option<&'a str> {
        match self {
            Self::Ask(Ask {
                question: Question::Pin,
                typed,
                ..
            })
            | Self::Rename { typed, .. } => Some(typed),
            Self::Ask(_) | Self::Failed(_) => None,
        }
    }
}

/// What a click in the menu lands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// Yes (or OK) or No (or Cancel) to the header.
    Answer(bool),
    Switch(Switch),
    /// The scan toggle.
    Scan,
    /// A device's button, by the device's index in the order drawn
    /// ([`order`]).
    Device(usize, DeviceAction),
    /// A paired device's Rename button.
    Rename(usize),
    /// A device's Forget button.
    Forget(usize),
    /// A paired device's Settings button, where the platform connects it.
    Settings,
}

impl Target {
    /// The word a device's icon button stands for, shown as its tooltip;
    /// the switches and the header's buttons are labelled already.
    #[must_use]
    pub const fn tooltip(&self) -> Option<&'static str> {
        Some(match self {
            Self::Device(_, DeviceAction::Connect) => "Connect",
            Self::Device(_, DeviceAction::Disconnect) => "Disconnect",
            Self::Device(_, DeviceAction::Pair) => "Pair",
            Self::Device(_, DeviceAction::Trust) => "Trust",
            Self::Device(_, DeviceAction::Untrust) => "Untrust",
            Self::Rename(_) => "Rename",
            Self::Forget(_) => "Forget",
            Self::Settings => "Settings",
            Self::Answer(_) | Self::Switch(_) | Self::Scan => return None,
        })
    }
}

/// The devices in the order the menu lists them: paired first, then those a
/// scan found, each part by name.
#[must_use]
pub fn order(devices: &[Device]) -> Vec<&Device> {
    let mut ordered: Vec<&Device> = devices.iter().collect();
    ordered.sort_by(|a, b| b.paired.cmp(&a.paired).then_with(|| a.alias.cmp(&b.alias)));
    ordered
}

/// One of a device's buttons.
#[derive(Clone, Copy)]
enum Button {
    Action(DeviceAction),
    Rename,
    Forget,
    Settings,
}

impl Button {
    /// What a click on it lands on, for the device at `index`.
    const fn target(self, index: usize) -> Target {
        match self {
            Self::Action(action) => Target::Device(index, action),
            Self::Rename => Target::Rename(index),
            Self::Forget => Target::Forget(index),
            Self::Settings => Target::Settings,
        }
    }
}

// A device's buttons are icons, Nerd Font glyphs in the bar's font (named
// as Nerd Fonts names them), so a busy one changes nothing's width.
const CONNECT: &str = "\u{F0C1}"; // fa-link
const DISCONNECT: &str = "\u{F127}"; // fa-unlink
const PAIR: &str = "\u{F2B5}"; // fa-handshake_o
const TRUST: &str = "\u{F510}"; // oct-shield_check
const UNTRUST: &str = "\u{F512}"; // oct-shield_slash
const RENAME: &str = "\u{F040}"; // fa-pencil
const SETTINGS: &str = "\u{F013}"; // fa-gear
const FORGET: &str = "\u{F1F8}"; // fa-trash
/// What the menu says in place of the rest while the adapter is off.
const OFF: &str = "Bluetooth is off";
/// In place of the icon of what is being done to a device.
const BUSY: &str = "\u{F110}"; // fa-spinner

/// A device's buttons, left to right, those `abilities` allow: connect or
/// disconnect, pair while it is not paired, trust or untrust, Rename once
/// it is paired, as bluetui does, Settings once it is paired, then Forget.
/// While `busy` is being carried out, its button shows [`BUSY`], also once
/// the device's properties have turned it into its opposite or (pairing)
/// would take it away: BlueZ reports a device connected or paired before the
/// call that asked for it returns.
fn buttons(
    device: &Device,
    abilities: Abilities,
    busy: Option<DeviceAction>,
) -> Vec<(&'static str, Button)> {
    let action = |icon, action: DeviceAction| {
        let icon = if busy.is_some_and(|busy| busy.button() == action.button()) {
            BUSY
        } else {
            icon
        };
        (icon, Button::Action(action))
    };
    let mut buttons = Vec::new();
    if abilities.connect {
        buttons.push(if device.connected {
            action(DISCONNECT, DeviceAction::Disconnect)
        } else {
            action(CONNECT, DeviceAction::Connect)
        });
    }
    if !device.paired || busy == Some(DeviceAction::Pair) {
        buttons.push(action(PAIR, DeviceAction::Pair));
    }
    if abilities.trust {
        buttons.push(if device.trusted {
            action(UNTRUST, DeviceAction::Untrust)
        } else {
            action(TRUST, DeviceAction::Trust)
        });
    }
    if device.paired && abilities.rename {
        buttons.push((RENAME, Button::Rename));
    }
    if device.paired && abilities.settings {
        buttons.push((SETTINGS, Button::Settings));
    }
    if device.paired || abilities.forget_unpaired {
        buttons.push((FORGET, Button::Forget));
    }
    buttons
}

/// What is being done to the device at `path`, of the `busy` actions BlueZ
/// has not answered yet, by device path.
fn busy_with(busy: &[(String, DeviceAction)], path: &str) -> Option<DeviceAction> {
    busy.iter()
        .find(|(device, _)| device == path)
        .map(|&(_, action)| action)
}

/// What the menu shows.
#[derive(Clone, Copy, Debug)]
pub struct Shown<'a> {
    pub adapter: &'a Adapter,
    pub devices: &'a [Device],
    /// What is being done to which device, by its path, that the platform
    /// has not answered yet.
    pub busy: &'a [(String, DeviceAction)],
    pub header: Option<Header<'a>>,
}

/// The menu `shown`: its draw list, its size, and what each click lands
/// on, its text measured by `measure` in lines `line_height` tall. A device
/// that is busy says so on its button, and its buttons take no clicks until
/// the platform answers.
#[must_use]
pub fn draw(
    shown: &Shown<'_>,
    focus: Option<Target>,
    measure: &dyn Fn(&str) -> f32,
    line_height: f32,
    theme: &Theme,
) -> (DrawList, Size, Regions<Target>) {
    let Shown {
        adapter,
        devices,
        busy,
        header,
    } = *shown;
    let across = menu::BUTTON_PADDING.0;
    let row = menu::row(line_height);
    let abilities = adapter.abilities;
    // Off, the rest is hidden behind a line saying so, as in the Wi-Fi menu.
    let on = adapter.powered;
    let status = (!on).then_some(OFF);
    let mut switches = vec![("Bluetooth", Target::Switch(Switch::Powered), on)];
    if on && abilities.visibility {
        switches.push((
            "Discoverable",
            Target::Switch(Switch::Discoverable),
            adapter.discoverable,
        ));
        switches.push((
            "Pairable",
            Target::Switch(Switch::Pairable),
            adapter.pairable,
        ));
    }
    if on {
        switches.push(("Scan", Target::Scan, adapter.discovering));
    }
    let ordered = if on { order(devices) } else { Vec::new() };
    let name = |device: &Device| match device.battery {
        Some(battery) => format!("{} {battery}%", device.alias),
        None => device.alias.clone(),
    };
    let label_width = switches
        .iter()
        .map(|(label, _, _)| measure(label))
        .chain(ordered.iter().map(|device| measure(&name(device))))
        .chain(status.map(measure))
        .fold(0.0, f32::max);
    let button_width = |label: &str| button_width(label, measure);
    // Every icon button is a square a row tall.
    let buttons_width = ordered
        .iter()
        .map(|device| {
            let count = buttons(device, abilities, None).len();
            count as f32 * (row + GAP)
        })
        .fold(2.0 * row, f32::max);
    let typed = header.and_then(|header| header.typed());
    let answers = header.map_or(&[][..], Header::answers);
    // The field holds the longest PIN, so typing never resizes it; a longer
    // name scrolls in it.
    let field_width = measure(&"0".repeat(PIN_LENGTH)) + 2.0 * across;
    let header_width = header.map_or(0.0, |header| {
        measure(&header.text())
            + if typed.is_some() {
                GAP + field_width
            } else {
                0.0
            }
            + answers
                .iter()
                .map(|(label, _)| GAP + button_width(label))
                .sum::<f32>()
    });
    let width = 2.0 * PADDING + (label_width + GAP + buttons_width).max(header_width);
    let mut items = Vec::new();
    let mut regions = Regions::default();
    let text =
        |text: String, x: f32, y: f32, colour| menu::text(text, x, y, measure, line_height, colour);
    let mut y = PADDING;
    // The header first, where it cannot be missed.
    if let Some(header) = header {
        // A failure in the Wi-Fi menu's red.
        let colour = if matches!(header, Header::Failed(_)) {
            theme.battery_critical
        } else {
            theme.workspace_active
        };
        items.push(text(header.text(), PADDING, y, colour));
        if let Some(typed) = typed {
            let field = Rect {
                x: PADDING + measure(&header.text()) + GAP,
                y,
                width: field_width,
                height: row,
            };
            items.extend(menu::field(field, typed, measure, line_height, theme));
        }
        let mut x = width - PADDING;
        for (label, answer) in answers.iter().rev() {
            x -= button_width(label);
            let rect = Rect {
                x,
                y,
                width: button_width(label),
                height: row,
            };
            items.extend(menu::button(rect, label, measure, line_height, theme));
            regions.push(rect, Target::Answer(*answer));
            x -= GAP;
        }
        y += row + 2.0 * GAP;
    }
    for (label, target, on) in switches {
        items.push(text(label.to_owned(), PADDING, y, theme.foreground));
        let rect = Rect {
            x: width - PADDING - 2.0 * row,
            y,
            width: 2.0 * row,
            height: row,
        };
        items.extend(switch(rect, on, theme));
        regions.push(rect, target);
        y += row + GAP;
    }
    if let Some(status) = status {
        items.push(text(status.to_owned(), PADDING, y + GAP, theme.foreground));
        y += GAP + row + GAP;
    }
    for (index, device) in ordered.iter().enumerate() {
        y += if index == 0 { GAP } else { 0.0 };
        let colour = if device.connected {
            theme.workspace_active
        } else {
            theme.foreground
        };
        items.push(text(name(device), PADDING, y, colour));
        let mut x = PADDING + label_width + GAP;
        let busy = busy_with(busy, &device.path);
        for (icon, button) in buttons(device, abilities, busy) {
            let rect = Rect {
                x,
                y,
                width: row,
                height: row,
            };
            items.extend(menu::icon_button(rect, icon, measure, line_height, theme));
            // One thing at a time to a device, as the Wi-Fi menu waits.
            if busy.is_none() {
                regions.push(rect, button.target(index));
            }
            x += rect.width + GAP;
        }
        y += row + GAP;
    }
    let size = Size {
        width,
        height: y - GAP + PADDING,
    };
    let focus = focus.and_then(|focus| regions.rect(&focus));
    (menu::frame(size, items, focus, theme), size, regions)
}

#[cfg(test)]
mod tests;
