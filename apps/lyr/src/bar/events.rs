//! What the running bar does with a window-system event: keeping a bar on
//! every output, sizing bars and tooltips, and the pointer.

use std::time::Instant;

use anyhow::Context as _;
use crcbl_shell::{
    Shell,
    ShellBackend,
    ShellEvent,
    WindowId,
};
use lyr_core::hit::Regions;
use lyr_render::surface::Surface;
use lyr_shell::bars::Bars;

use lyr_config::{
    Builtin,
    Platform,
};
use lyr_core::centre::Target;
use lyr_core::control::Request;
use lyr_core::pointer::Press;
use lyr_core::power_menu;

use super::App;
use super::window::Window;
use crate::bluetooth_menu::Outcome as BluetoothOutcome;
use crate::clock_panel::{
    Contents,
    Outcome as ClockOutcome,
};
use crate::control;
use crate::input::{
    self,
    Pointer,
};
use crate::list_popup::Outcome;
use crate::power_menu::PowerMenu;
use crate::toasts::Clicked;
use crate::tooltips::{
    Look,
    Tooltips,
};

impl App {
    /// Applies `event`, which arrived at `instant`.
    pub(super) fn event(
        &mut self,
        shell: &mut dyn Shell,
        event: &ShellEvent,
        instant: Instant,
    ) -> anyhow::Result<()> {
        if !self.hidden {
            let bar = self.config.bar.clone();
            self.keep_bars(shell, &bar, Some(event))
                .context("keeping a bar on every output")?;
        }
        if self
            .bluetooth_menu
            .as_ref()
            .is_some_and(|menu| event.window().is_some_and(|window| menu.owns(window)))
        {
            return self.bluetooth_event(shell, event);
        }
        if self
            .wifi_menu
            .as_ref()
            .is_some_and(|menu| event.window().is_some_and(|window| menu.owns(window)))
        {
            return self.wifi_event(shell, event);
        }
        if self
            .audio_menu
            .as_ref()
            .is_some_and(|menu| event.window().is_some_and(|window| menu.owns(window)))
        {
            return self.audio_event(shell, event);
        }
        if self
            .tray_menu
            .as_ref()
            .is_some_and(|menu| event.window().is_some_and(|window| menu.owns(window)))
        {
            return self.tray_menu_event(shell, event);
        }
        if self
            .clock_panel
            .as_ref()
            .is_some_and(|panel| event.window().is_some_and(|window| panel.owns(window)))
        {
            return self.panel_event(shell, event);
        }
        if event
            .window()
            .is_some_and(|window| self.toasts.owns(window))
        {
            let clicked = self.toasts.event(shell, event, instant)?;
            self.toast_clicked(shell, event.window(), clicked);
            return Ok(());
        }
        if self
            .power_menu
            .as_ref()
            .is_some_and(|menu| event.window().is_some_and(|window| menu.owns(window)))
        {
            return self.menu_event(shell, event, instant);
        }
        // A tooltip's own window: sized, or gone with its bar.
        if let Some(owner) = event.window().and_then(|popup| {
            self.windows
                .values_mut()
                .find(|window| window.tooltips.owns(popup))
        }) {
            match *event {
                ShellEvent::Resized {
                    size, scale_factor, ..
                }
                | ShellEvent::ScaleFactorChanged {
                    size, scale_factor, ..
                } => owner
                    .tooltips
                    .resized(shell, (size.width, size.height), scale_factor as f32)
                    .context("opening a tooltip's surface")?,
                ShellEvent::WindowDestroyed { .. } => owner.tooltips.destroyed()?,
                _ => {}
            }
            return Ok(());
        }
        match *event {
            ShellEvent::Resized {
                window,
                size,
                scale_factor,
            }
            | ShellEvent::ScaleFactorChanged {
                window,
                size,
                scale_factor,
            } if self.bars.contains(window) => {
                let device = (size.width, size.height);
                let scale = scale_factor as f32;
                let width = size.width as f32 / scale;
                let height = size.height as f32 / scale;
                let output = self
                    .bars
                    .windows()
                    .find(|&(_, bar)| bar == window)
                    .map(|(monitor, _)| monitor);
                let info = output.and_then(|monitor| shell.monitor(monitor));
                // Unknown, a menu beside it is not held short of the far edge.
                let (output_width, output_height) =
                    info.map_or((f32::INFINITY, f32::INFINITY), |info| {
                        let logical = |pixels: u32| (f64::from(pixels) / info.scale_factor) as f32;
                        (logical(info.bounds.width), logical(info.bounds.height))
                    });
                let monitor = info.map(|info| info.name.clone());
                if let Some(open) = self.windows.get_mut(&window) {
                    open.surface.resize(device, scale)?;
                    open.width = width;
                    open.height = height;
                    open.output_width = output_width;
                    open.output_height = output_height;
                    open.scale = scale;
                    open.dirty = true;
                    open.shown = None;
                } else {
                    let surface = Surface::open(shell, window, device, scale)
                        .context("opening a bar's surface")?;
                    tracing::info!("drawing on {}", surface.describe());
                    self.windows.insert(
                        window,
                        Window {
                            surface,
                            width,
                            height,
                            output_width,
                            output_height,
                            scale,
                            monitor,
                            output,
                            pointer: Pointer::default(),
                            regions: Regions::default(),
                            workspaces: Vec::new(),
                            hovered: None,
                            dirty: true,
                            shown: None,
                            tooltips: Tooltips::default(),
                        },
                    );
                }
            }
            // A bar the window system destroyed without asking.
            ShellEvent::WindowDestroyed { window } => self.drop_bar(shell, window, true)?,
            // Windows' appbar steps aside while a game or a video is full
            // screen on its monitor (`ABN_FULLSCREENAPP`), keeping its edge.
            ShellEvent::FullScreenApp { window, active } if self.bars.contains(window) => {
                if let Some(open) = self.windows.get_mut(&window) {
                    open.tooltips.close(shell)?;
                    open.dirty = true;
                }
                shell
                    .set_visible(window, !active)
                    .context("showing or hiding a bar")?;
            }
            _ => {
                let held = event.window().and_then(|id| self.held(id));
                let Some((id, window)) = event
                    .window()
                    .and_then(|id| Some((id, self.windows.get_mut(&id)?)))
                else {
                    return Ok(());
                };
                let presses = window.pointer.handle(event, window.scale);
                if window.hovered() != window.hovered {
                    window.dirty = true;
                }
                let hovered = window.pointer.target(&window.regions);
                window.tooltips.hover_bar(hovered, held.as_ref(), instant);
                if !presses.is_empty() {
                    window.tooltips.press(instant);
                }
                // Applied once the bar is no longer borrowed.
                let mut toggle_dnd = false;
                // Where the clock panel is to open; a second press in the
                // batch cancels the first.
                let mut toggle_panel = None;
                let mut bluetooth_at = None;
                let mut wifi_at = None;
                let mut audio_at = None;
                // The power menu's anchor, when there is room for it.
                let mut power_at = None;
                let mut tray_press = None;
                // The target whose click opens a menu or panel.
                let mut opener = None;
                for press in presses {
                    let Some(target) = window.pointer.target(&window.regions) else {
                        continue;
                    };
                    // A tray button is its item's, not a binding's.
                    if let lyr_core::draw::Target::Button(lyr_config::Module::Tray, index) = *target
                        && let Some(rect) = window.regions.rect(target)
                    {
                        tray_press = Some((rect, index, press));
                        continue;
                    }
                    let opens = input::act(
                        target,
                        press,
                        &self.config,
                        &self.data,
                        &input::Bar {
                            workspaces: &window.workspaces,
                            monitor: window.monitor.as_deref(),
                        },
                        &self.commands,
                        &self.custom,
                    );
                    if opens == Some(Builtin::ToggleDnd) {
                        toggle_dnd = !toggle_dnd;
                        continue;
                    }
                    if matches!(
                        opens,
                        Some(
                            Builtin::OpenClockPanel
                                | Builtin::OpenBluetoothMenu
                                | Builtin::OpenAudioMenu
                                | Builtin::OpenWifiMenu
                                | Builtin::OpenPowerMenu
                        )
                    ) {
                        opener = Some(target.clone());
                    }
                    if opens == Some(Builtin::OpenClockPanel) {
                        toggle_panel = match toggle_panel {
                            Some(_) => None,
                            None => window.place_under(target, self.config.bar.position),
                        };
                        continue;
                    }
                    if opens == Some(Builtin::OpenBluetoothMenu) {
                        bluetooth_at = window.place_under(target, self.config.bar.position);
                        continue;
                    }
                    if opens == Some(Builtin::OpenAudioMenu) {
                        // The mic's opens on the input devices, the
                        // volume's on the output devices.
                        let tab = if matches!(
                            target,
                            lyr_core::draw::Target::Module(lyr_config::Module::Mic)
                        ) {
                            lyr_core::audio_menu::Tab::Input
                        } else {
                            lyr_core::audio_menu::Tab::Output
                        };
                        audio_at = window
                            .place_under(target, self.config.bar.position)
                            .map(|place| (place, tab));
                        continue;
                    }
                    if opens == Some(Builtin::OpenWifiMenu) {
                        wifi_at = window.place_under(target, self.config.bar.position);
                        continue;
                    }
                    if opens == Some(Builtin::OpenPowerMenu) {
                        power_at = Some(window.popup_anchor(target, self.config.bar.position));
                    }
                }
                // A second click closes it.
                if let Some(anchor) = power_at {
                    if let Some(menu) = self.power_menu.take() {
                        menu.close(shell, false)?;
                    } else if self.menu_dismissed_at != Some(instant)
                        && let Some(anchor) = anchor
                    {
                        self.close_menus(shell)?;
                        let look = Look {
                            theme: &self.config.theme,
                            measure: &|s: &str| self.text.measure(s),
                            measure_in: &|s: &str, style| self.text.measure_in(s, style),
                            lay_out: &|spans, width| self.text.lay_out(spans, width),
                            line_height: self.text.line_height(),
                            calendar_line_height: self.text.calendar_line_height(),
                        };
                        self.power_menu = PowerMenu::open(
                            shell,
                            id,
                            anchor,
                            self.config.bar.position,
                            power_menu::rows(&power_menu::entries(Platform::current())),
                            &look,
                        )
                        .context("opening the power menu")?;
                    }
                }
                if let Some(place) = toggle_panel {
                    self.toggle_clock_panel(shell, place)?;
                }
                if let Some(place) = bluetooth_at
                    && let Err(why) = self.toggle_bluetooth_menu(shell, place)?
                {
                    tracing::warn!("open_bluetooth_menu: {why}");
                }
                if let Some((place, tab)) = audio_at
                    && let Err(why) = self.toggle_audio_menu(shell, place, tab)?
                {
                    tracing::warn!("open_audio_menu: {why}");
                }
                if let Some((rect, index, press)) = tray_press {
                    self.tray_press(id, rect, index, press);
                }
                if let Some(place) = wifi_at
                    && let Err(why) = self.toggle_wifi_menu(shell, place, instant)?
                {
                    tracing::warn!("open_wifi_menu: {why}");
                }
                if let Some(target) = opener {
                    self.opened_from = Some((id, target));
                }
                if toggle_dnd {
                    let reply = self.notifications(Request::Dnd);
                    if reply != control::OK {
                        tracing::warn!("toggle_dnd: {reply}");
                    }
                }
            }
        }
        Ok(())
    }

    /// Applies `event`, which is for the Bluetooth menu's window.
    fn bluetooth_event(&mut self, shell: &mut dyn Shell, event: &ShellEvent) -> anyhow::Result<()> {
        let Some(menu) = &mut self.bluetooth_menu else {
            return Ok(());
        };
        if let ShellEvent::WindowDestroyed { .. } = event {
            if let Some(menu) = self.bluetooth_menu.take() {
                menu.close(shell, true)?;
            }
            return Ok(());
        }
        match menu.event(shell, event)? {
            BluetoothOutcome::Kept => {}
            outcome @ (BluetoothOutcome::Close | BluetoothOutcome::Closed) => {
                if let Some(menu) = self.bluetooth_menu.take() {
                    menu.close(shell, outcome == BluetoothOutcome::Closed)?;
                }
            }
            BluetoothOutcome::Act(target) => {
                self.bluetooth_act(target);
                // A device's button says what is being done to it.
                self.refresh_bluetooth_menu(shell)?;
            }
            BluetoothOutcome::Answer(reply) => {
                self.bluetooth_answer(reply);
                // The question goes from the menu.
                self.refresh_bluetooth_menu(shell)?;
            }
            BluetoothOutcome::Rename(device, name) => {
                self.bluetooth_rename(device, name);
                // The name's field goes from the menu.
                self.refresh_bluetooth_menu(shell)?;
            }
            BluetoothOutcome::Redraw => self.refresh_bluetooth_menu(shell)?,
        }
        Ok(())
    }

    /// Carries out a click in the Bluetooth menu.
    #[cfg(any(target_os = "linux", windows))]
    fn bluetooth_act(&mut self, target: lyr_core::bluetooth_menu::Target) {
        use lyr_core::bluetooth_menu::{
            Switch,
            Target,
            order,
        };

        use crate::sources::BluetoothRequest;
        let Some(adapter) = &self.data.bluetooth_adapter else {
            return;
        };
        let devices = order(&self.data.bluetooth_devices);
        let request = match target {
            Target::Answer(_) => return,
            Target::Switch(switch) => {
                let on = match switch {
                    Switch::Powered => adapter.powered,
                    Switch::Discoverable => adapter.discoverable,
                    Switch::Pairable => adapter.pairable,
                };
                BluetoothRequest::Switch(adapter.path.clone(), switch, !on)
            }
            Target::Scan => BluetoothRequest::Scan(adapter.path.clone(), !adapter.discovering),
            Target::Device(index, action) => {
                let Some(device) = devices.get(index) else {
                    return;
                };
                let path = device.path.clone();
                // Its buttons wait for the answer every device action gets.
                if self
                    .commands
                    .bluetooth(BluetoothRequest::Device(path.clone(), action))
                {
                    self.data.bluetooth_busy.push((path, action));
                }
                return;
            }
            Target::Rename(_) => return,
            // Where Windows connects a paired device; BlueZ's menu draws no
            // Settings button.
            Target::Settings => {
                #[cfg(windows)]
                crate::settings::open(crate::settings::Page::Bluetooth);
                return;
            }
            Target::Forget(index) => {
                let Some(device) = devices.get(index) else {
                    return;
                };
                BluetoothRequest::Forget(adapter.path.clone(), device.path.clone())
            }
        };
        self.commands.bluetooth(request);
    }

    /// Answers the pairing agent's question.
    #[cfg(any(target_os = "linux", windows))]
    fn bluetooth_answer(&mut self, reply: lyr_core::bluetooth_menu::Reply) {
        if let Some((id, _, _)) = self.data.bluetooth_ask.take() {
            self.commands
                .bluetooth(crate::sources::BluetoothRequest::Answer(id, reply));
        }
    }

    /// Gives the device at `device` the name `name` (BlueZ's own name back
    /// when it is empty).
    #[cfg(target_os = "linux")]
    fn bluetooth_rename(&self, device: String, name: String) {
        self.commands
            .bluetooth(crate::sources::BluetoothRequest::Rename(device, name));
    }

    /// macOS: the menu has no adapter to open on.
    #[cfg(target_os = "macos")]
    fn bluetooth_act(&mut self, _target: lyr_core::bluetooth_menu::Target) {}

    /// Windows and macOS: there is no device to rename (Windows draws no
    /// Rename button).
    #[cfg(not(target_os = "linux"))]
    fn bluetooth_rename(&self, _device: String, _name: String) {}

    /// macOS: there is no pairing agent to answer.
    #[cfg(target_os = "macos")]
    fn bluetooth_answer(&mut self, _reply: lyr_core::bluetooth_menu::Reply) {}

    /// Applies `event`, which is for the clock panel's window.
    fn panel_event(&mut self, shell: &mut dyn Shell, event: &ShellEvent) -> anyhow::Result<()> {
        let Some(panel) = &mut self.clock_panel else {
            return Ok(());
        };
        if let ShellEvent::WindowDestroyed { .. } = event {
            if let Some(panel) = self.clock_panel.take() {
                panel.close(shell, true)?;
            }
            return Ok(());
        }
        let look = Look {
            theme: &self.config.theme,
            measure: &|s: &str| self.text.measure(s),
            measure_in: &|s: &str, style| self.text.measure_in(s, style),
            lay_out: &|spans, width| self.text.lay_out(spans, width),
            line_height: self.text.line_height(),
            calendar_line_height: self.text.calendar_line_height(),
        };
        let store = self.data.notification_store().map(|store| {
            store
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        });
        let contents = Contents {
            today: jiff::ZonedDateTime::now().date(),
            store: store.as_deref(),
            dnd_switch: crate::clock_panel::DND_SWITCH,
            players: &self.data.players,
            now: Instant::now(),
        };
        let outcome = panel.event(shell, event, &look, &contents)?;
        drop(store);
        match outcome {
            ClockOutcome::Kept => {}
            ClockOutcome::Close | ClockOutcome::Closed => {
                if let Some(panel) = self.clock_panel.take() {
                    panel.close(shell, outcome == ClockOutcome::Closed)?;
                }
            }
            ClockOutcome::Centre(target, press) => {
                // swaync's `hide-on-action`.
                if self.centre_clicked(shell, event.window(), target, press)
                    && let Some(panel) = self.clock_panel.take()
                {
                    panel.close(shell, false)?;
                }
            }
        }
        Ok(())
    }

    /// Carries out a click in the clock panel's notification centre: Clear
    /// All and the switch as `lyr clear` and `lyr dnd` do, and an entry as a
    /// toast does, `window` being the panel's. Returns whether it invoked a
    /// notification's action.
    fn centre_clicked(
        &mut self,
        shell: &mut dyn Shell,
        window: Option<WindowId>,
        target: Target,
        press: Press,
    ) -> bool {
        let reply = match (target, press) {
            (Target::ClearAll, Press::Left) => self.notifications(Request::Clear),
            (Target::Dnd, Press::Left) => self.notifications(Request::Dnd),
            (Target::Notification(id), Press::Left) => {
                return self.toast_clicked(shell, window, Some(Clicked::Invoke(id)));
            }
            (Target::Media(index, control), Press::Left) => {
                if let Some(player) = self.data.players.get(index) {
                    self.commands.media(player.bus_name.clone(), control);
                }
                return false;
            }
            (Target::Action(id, index), Press::Left) => {
                return self.toast_clicked(shell, window, Some(Clicked::Action(id, index)));
            }
            (Target::Link(id, index), Press::Left) => {
                return self.toast_clicked(shell, window, Some(Clicked::Link(id, index)));
            }
            (Target::Close(id), Press::Left)
            | (
                Target::Notification(id)
                | Target::Action(id, _)
                | Target::Link(id, _)
                | Target::Close(id),
                Press::Middle,
            ) => {
                return self.toast_clicked(shell, window, Some(Clicked::Dismiss(id)));
            }
            _ => return false,
        };
        if reply != control::OK {
            tracing::warn!("clock panel: {reply}");
        }
        false
    }

    /// Applies `event`, which is for the power menu's window.
    fn menu_event(
        &mut self,
        shell: &mut dyn Shell,
        event: &ShellEvent,
        instant: Instant,
    ) -> anyhow::Result<()> {
        let Some(menu) = &mut self.power_menu else {
            return Ok(());
        };
        if let ShellEvent::WindowDestroyed { .. } = event {
            if let Some(menu) = self.power_menu.take() {
                menu.close(shell, true)?;
            }
            return Ok(());
        }
        let look = Look {
            theme: &self.config.theme,
            measure: &|s: &str| self.text.measure(s),
            measure_in: &|s: &str, style| self.text.measure_in(s, style),
            lay_out: &|spans, width| self.text.lay_out(spans, width),
            line_height: self.text.line_height(),
            calendar_line_height: self.text.calendar_line_height(),
        };
        match menu.event(shell, event, &look)? {
            Outcome::Kept => {}
            Outcome::Chosen(entry) => {
                if let Some(menu) = self.power_menu.take() {
                    menu.close(shell, false)?;
                }
                match crate::power_menu::configured(&self.config.power.menu, entry) {
                    Some(command) => {
                        if let Err(error) = crate::exec::spawn(&command.exec) {
                            tracing::warn!("`{}` did not start: {error}", command.exec);
                        }
                    }
                    None => self.commands.power(entry),
                }
            }
            Outcome::Dismissed => {
                if let Some(menu) = self.power_menu.take() {
                    menu.close(shell, true)?;
                }
                self.menu_dismissed_at = Some(instant);
            }
        }
        Ok(())
    }

    /// Carries out a click on a toast: its `default` action when it has one,
    /// another action, opening a link, or dismissing it. A click on the body
    /// also focuses the sender's window, on the workspace it is on. An action is sent
    /// with an activation token made from the click in `window`, so the
    /// application can raise its window. Returns whether it invoked an
    /// action.
    #[cfg(target_os = "linux")]
    fn toast_clicked(
        &self,
        shell: &mut dyn Shell,
        window: Option<WindowId>,
        clicked: Option<Clicked>,
    ) -> bool {
        use lyr_core::notifications::CloseReason;
        use lyr_core::toast::DEFAULT_ACTION;
        // The action's key, as the notification's store holds it.
        let key = |id: u32, wanted: &dyn Fn(usize, &str) -> bool| {
            let store = self.toasts.store()?;
            let store = store
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            store
                .get(id)?
                .content
                .actions
                .iter()
                .enumerate()
                .find(|(index, (key, _))| wanted(*index, key))
                .map(|(_, (key, _))| key.clone())
        };
        match clicked {
            Some(Clicked::Invoke(id)) => {
                // The window comes forward whether or not the application
                // raises it for the token: Hyprland only marks a window
                // urgent for one unless `misc:focus_on_activate` is set.
                if let Some(names) = self.sender_names(id) {
                    self.commands.focus_app(names);
                }
                if let Some(key) = key(id, &|_, key| key == DEFAULT_ACTION) {
                    self.commands
                        .invoke(id, key, activation_token(shell, window));
                    return true;
                }
            }
            Some(Clicked::Action(id, wanted)) => {
                if let Some(key) = key(id, &|index, _| index == wanted) {
                    self.commands
                        .invoke(id, key, activation_token(shell, window));
                    return true;
                }
            }
            Some(Clicked::Link(id, index)) => {
                let href = self.toasts.store().and_then(|store| {
                    let store = store
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    lyr_core::markup::links(&store.get(id)?.content.body)
                        .into_iter()
                        .nth(index)
                });
                match href {
                    Some(href) if lyr_core::markup::openable(&href) => {
                        if let Err(error) = crate::exec::open_url(&href) {
                            tracing::warn!("notifications: opening {href}: {error}");
                        }
                    }
                    Some(href) => {
                        tracing::info!("notifications: not opening {href}: not http or https")
                    }
                    None => {}
                }
            }
            Some(Clicked::Dismiss(id)) => {
                self.commands.close_notification(id, CloseReason::Dismissed);
            }
            None => {}
        }
        false
    }

    /// The names the application that sent notification `id` goes by, its
    /// `desktop-entry` hint and its name, for finding its window; `None`
    /// when it gave neither or the notification is gone.
    #[cfg(target_os = "linux")]
    fn sender_names(&self, id: u32) -> Option<Vec<String>> {
        let store = self.toasts.store()?;
        let store = store
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let content = &store.get(id)?.content;
        let names: Vec<String> = content
            .desktop_entry
            .iter()
            .chain([&content.app_name])
            .filter(|name| !name.trim().is_empty())
            .cloned()
            .collect();
        (!names.is_empty()).then_some(names)
    }

    /// Windows: lyr draws no toasts, so this is a click on a clock-panel
    /// entry, one of Windows' notifications. Dismissing it dismisses it in
    /// Windows. A click on the body brings the sender's frontmost window
    /// forward, or starts the sender when it has none; it cannot do what the
    /// toast's own click does (open that email), since Windows lets no other
    /// program activate a toast. Windows' notifications carry no actions lyr
    /// can invoke, so this never invokes one.
    #[cfg(windows)]
    fn toast_clicked(
        &self,
        _shell: &mut dyn Shell,
        _window: Option<WindowId>,
        clicked: Option<Clicked>,
    ) -> bool {
        use lyr_sources::window::windows::focus;
        match clicked {
            Some(Clicked::Invoke(id)) => {
                let Some((aumid, names)) = self.sender(id) else {
                    return false;
                };
                let names: Vec<&str> = names.iter().map(String::as_str).collect();
                match focus::focus(|program| lyr_wm::app::is_app(program, &names)) {
                    Ok(focus::Focused::Forward) => {}
                    // Starting it again would open a second one.
                    Ok(focus::Focused::Refused) => {
                        tracing::info!("notifications: Windows kept {aumid}'s window back");
                    }
                    Ok(focus::Focused::NoWindow) => {
                        tracing::info!("notifications: {aumid} has no window; starting it");
                        let started = focus::start_target(&aumid)
                            .and_then(|target| crate::exec::open_shell(&target));
                        if let Err(error) = started {
                            tracing::warn!("notifications: starting {aumid}: {error}");
                        }
                    }
                    Err(error) => {
                        tracing::warn!("notifications: listing windows for {aumid}: {error}");
                    }
                }
            }
            Some(Clicked::Dismiss(id)) => {
                self.commands
                    .close_notification(id, lyr_core::notifications::CloseReason::Dismissed);
            }
            Some(Clicked::Action(..) | Clicked::Link(..)) | None => {}
        }
        false
    }

    /// Windows: the AppUserModelID of the application that sent
    /// notification `id`, and the names its windows' programs may go by;
    /// `None` when the notification is gone or names no sender.
    #[cfg(windows)]
    fn sender(&self, id: u32) -> Option<(String, Vec<String>)> {
        let store = self.data.notifications.as_ref()?;
        let store = store
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let content = &store.get(id)?.content;
        let aumid = content.desktop_entry.clone()?;
        let names = lyr_sources::notifications::windows::sender_names(&aumid, &content.app_name);
        Some((aumid, names))
    }

    /// macOS has no toasts: lyr is not its notification daemon.
    #[cfg(target_os = "macos")]
    const fn toast_clicked(
        &self,
        _shell: &mut dyn Shell,
        _window: Option<WindowId>,
        _clicked: Option<Clicked>,
    ) -> bool {
        false
    }
}

/// Whether `event` shows that the Wayland compositor dropped a live bar window
/// without a preceding `CloseRequested` (as `crcbl_shell` emits when the
/// Wayland display connection is lost). Checked before `Bars::handle` forgets
/// the window.
pub(super) fn compositor_lost_window(
    backend: ShellBackend,
    bars: &Bars,
    event: &ShellEvent,
) -> bool {
    backend == ShellBackend::Wayland
        && matches!(*event, ShellEvent::WindowDestroyed { window } if bars.contains(window))
}

/// The token the window system makes from the click just received in
/// `window`, for the application whose action it invokes; `None` where it
/// has none (Wayland without xdg-activation, X11) or gave none.
#[cfg(target_os = "linux")]
fn activation_token(shell: &mut dyn Shell, window: Option<WindowId>) -> Option<String> {
    match shell.activation_token(window?) {
        Ok(token) => token,
        Err(error) => {
            tracing::warn!("activation token: {error}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use crcbl_shell::{
        HeadlessShell,
        MonitorId,
        MonitorInfo,
        PhysicalRect,
        Shell,
        ShellBackend,
        ShellError,
        ShellEvent,
        WindowDesc,
    };
    use lyr_config::{
        Bar,
        Layer,
        Position,
    };
    use lyr_shell::bars::Bars;

    use super::compositor_lost_window;

    fn bar_config() -> Bar {
        Bar {
            position: Position::Top,
            height: 30,
            width: 40,
            output: Vec::new(),
            layer: Layer::Top,
        }
    }

    fn one_monitor() -> HeadlessShell {
        HeadlessShell::new().with_monitors(vec![MonitorInfo {
            id: MonitorId(1),
            name: "DP-1".to_owned(),
            connector: Some("DP-1".to_owned()),
            bounds: PhysicalRect::new(0, 0, 1920, 1080),
            work_area: PhysicalRect::new(0, 0, 1920, 1080),
            scale_factor: 1.0,
            refresh_millihertz: 60_000,
            is_primary: true,
        }])
    }

    #[test]
    fn unexpected_window_destroyed_on_wayland_live_bar_signals_loss() {
        let mut shell = one_monitor();
        let mut bars = Bars::default();
        let config = bar_config();
        bars.sync(&mut shell, &config, |_, _| Ok::<(), ShellError>(()))
            .expect("sync");
        let (_, bar) = bars.windows().next().expect("one bar");
        let destroyed = ShellEvent::WindowDestroyed { window: bar };

        assert!(
            compositor_lost_window(ShellBackend::Wayland, &bars, &destroyed),
            "live Wayland bar destroyed without CloseRequested"
        );
        for other in [
            ShellBackend::Win32,
            ShellBackend::AppKit,
            ShellBackend::X11,
            ShellBackend::Headless,
        ] {
            assert!(
                !compositor_lost_window(other, &bars, &destroyed),
                "non-Wayland backend {other:?} must not trigger Wayland loss"
            );
        }
        assert!(
            !compositor_lost_window(
                ShellBackend::Wayland,
                &bars,
                &ShellEvent::CloseRequested { window: bar },
            ),
            "CloseRequested is a normal close, not display loss"
        );

        let popup = shell
            .create_window(&WindowDesc::default())
            .expect("popup window");
        assert!(
            !compositor_lost_window(
                ShellBackend::Wayland,
                &bars,
                &ShellEvent::WindowDestroyed { window: popup },
            ),
            "non-bar window destruction must not trigger loss"
        );

        // Normal monitor unplug / compositor-requested close: CloseRequested
        // forgets the bar first, so the following WindowDestroyed is no longer
        // unexpected.
        shell.request_close(bar).expect("request_close");
        let mut events = Vec::new();
        shell.pump(&mut |event| events.push(event));
        for event in &events {
            assert!(
                !compositor_lost_window(ShellBackend::Wayland, &bars, event),
                "normal close event {event:?} must not trigger loss"
            );
            bars.handle(&mut shell, &config, event, |_, _| Ok::<(), ShellError>(()))
                .expect("handle close sequence");
        }
        assert!(
            !compositor_lost_window(ShellBackend::Wayland, &bars, &destroyed),
            "WindowDestroyed after CloseRequested must not trigger loss"
        );
    }
}
