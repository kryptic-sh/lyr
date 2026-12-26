//! One bar per output, kept in step with the outputs and the config
//! (`docs/surfaces.md`).

use crcbl_shell::{
    CloseReply,
    LogicalSize,
    Margins,
    MonitorId,
    MonitorInfo,
    PanelAnchor,
    PanelDesc,
    PanelKeyboard,
    PanelLayer,
    Reserve,
    Shell,
    ShellError,
    ShellEvent,
    WindowDesc,
    WindowId,
    WindowRole,
};
use lyr_config::{
    Bar,
    Layer,
    Position,
};

/// The layer-shell namespace and app id, which compositor rules match on.
pub const NAMESPACE: &str = "lyr";

/// The window for a bar on `monitor`: a panel along the configured edge,
/// stretched along it and reserving its own thickness.
#[must_use]
pub fn window_desc(bar: &Bar, monitor: MonitorId) -> WindowDesc<'static> {
    WindowDesc {
        title: NAMESPACE,
        app_id: NAMESPACE,
        size: size(bar),
        transparent: true,
        role: WindowRole::Panel(panel_desc(bar, monitor)),
        ..WindowDesc::default()
    }
}

/// A bar's size: its thickness across its edge, and 0 along it, since a
/// panel anchored to both ends of an axis takes its size along that axis
/// from the monitor, not from here.
fn size(bar: &Bar) -> LogicalSize {
    let thickness = f64::from(bar.thickness());
    if bar.position.is_vertical() {
        LogicalSize {
            width: thickness,
            height: 0.0,
        }
    } else {
        LogicalSize {
            width: 0.0,
            height: thickness,
        }
    }
}

/// The panel a bar on `monitor` is.
fn panel_desc(bar: &Bar, monitor: MonitorId) -> PanelDesc<'static> {
    // The edge, and the two it is stretched between.
    let anchor = match bar.position {
        Position::Top => PanelAnchor::TOP | PanelAnchor::LEFT | PanelAnchor::RIGHT,
        Position::Bottom => PanelAnchor::BOTTOM | PanelAnchor::LEFT | PanelAnchor::RIGHT,
        Position::Left => PanelAnchor::LEFT | PanelAnchor::TOP | PanelAnchor::BOTTOM,
        Position::Right => PanelAnchor::RIGHT | PanelAnchor::TOP | PanelAnchor::BOTTOM,
    };
    PanelDesc {
        namespace: NAMESPACE,
        monitor: Some(monitor),
        layer: match bar.layer {
            Layer::Background => PanelLayer::Background,
            Layer::Bottom => PanelLayer::Bottom,
            Layer::Top => PanelLayer::Top,
            Layer::Overlay => PanelLayer::Overlay,
        },
        anchor,
        reserve: Reserve::OwnExtent,
        margins: Margins::default(),
        keyboard: PanelKeyboard::None,
    }
}

/// Whether `monitor` gets a bar: every output when `bar.output` is empty,
/// otherwise the outputs it names, by connector (`DP-2`) or by the name the
/// window system shows, which on some backends is the monitor's model or a
/// made-up `wl-output-N`.
fn wanted(bar: &Bar, monitor: &MonitorInfo) -> bool {
    bar.output.is_empty()
        || bar.output.iter().any(|output| {
            monitor.connector.as_deref() == Some(output.as_str()) || *output == monitor.name
        })
}

/// The bar windows, by the monitor each is on.
#[derive(Debug, Default)]
pub struct Bars {
    windows: Vec<(MonitorId, WindowId)>,
}

impl Bars {
    /// The bar windows, by monitor.
    pub fn windows(&self) -> impl Iterator<Item = (MonitorId, WindowId)> + '_ {
        self.windows.iter().copied()
    }

    /// Whether `window` is one of the bars.
    #[must_use]
    pub fn contains(&self, window: WindowId) -> bool {
        self.windows.iter().any(|&(_, bar)| bar == window)
    }

    /// Makes the bars match `shell`'s monitors and `bar`: a bar on each
    /// monitor that should have one and none on any other. Returns whether a
    /// window was created or destroyed.
    ///
    /// `retire` runs for each bar about to go, while its window is still
    /// open: crcbl wants what draws into a window destroyed before the window
    /// is.
    ///
    /// # Errors
    ///
    /// When `retire` fails, or the shell refuses to create or destroy a
    /// window. The bars made or removed before the error stay so.
    pub fn sync<E: From<ShellError>>(
        &mut self,
        shell: &mut dyn Shell,
        bar: &Bar,
        mut retire: impl FnMut(&mut dyn Shell, WindowId) -> Result<(), E>,
    ) -> Result<bool, E> {
        let mut changed = false;
        let unwanted: Vec<WindowId> = self
            .windows
            .iter()
            .filter(|&&(monitor, _)| !shell.monitor(monitor).is_some_and(|info| wanted(bar, info)))
            .map(|&(_, window)| window)
            .collect();
        for window in unwanted {
            retire(shell, window)?;
            self.forget(window);
            // The window may already be on its way out (its monitor was
            // unplugged), in which case the handle is stale and there is
            // nothing left to destroy.
            match shell.destroy_window(window) {
                Ok(()) | Err(ShellError::InvalidWindow { .. }) => changed = true,
                Err(error) => return Err(error.into()),
            }
        }

        let missing: Vec<MonitorId> = shell
            .monitors()
            .iter()
            .filter(|info| wanted(bar, info))
            .map(|info| info.id)
            .filter(|id| !self.windows.iter().any(|&(monitor, _)| monitor == *id))
            .collect();
        for monitor in missing {
            let window = shell.create_window(&window_desc(bar, monitor))?;
            self.windows.push((monitor, window));
            changed = true;
        }
        Ok(changed)
    }

    /// Gives every bar `bar`'s thickness, layer and edge in place, the window
    /// and its surface kept, a move from a top or bottom edge to a side
    /// included: the new size comes back as each window's next
    /// `Resized`. [`Bars::sync`] then adds or removes bars if `bar` changed
    /// which outputs have one.
    ///
    /// # Errors
    ///
    /// When the shell refuses a change; the bars before it have changed.
    pub fn reshape(&mut self, shell: &mut dyn Shell, bar: &Bar) -> Result<(), ShellError> {
        for &(monitor, window) in &self.windows {
            shell.set_panel(window, size(bar), &panel_desc(bar, monitor))?;
        }
        Ok(())
    }

    /// Applies a shell event that concerns the set of bars. Returns whether
    /// the bars changed, so the caller can lay out and draw the new ones.
    ///
    /// A bar asked to close (its monitor was unplugged, or the compositor took
    /// it away) is retired, closed and forgotten, and the next monitor change
    /// puts back any bar that is still wanted. `retire` is as for
    /// [`Bars::sync`].
    ///
    /// # Errors
    ///
    /// As [`Bars::sync`], and when the shell refuses the close reply.
    pub fn handle<E: From<ShellError>>(
        &mut self,
        shell: &mut dyn Shell,
        bar: &Bar,
        event: &ShellEvent,
        mut retire: impl FnMut(&mut dyn Shell, WindowId) -> Result<(), E>,
    ) -> Result<bool, E> {
        match *event {
            ShellEvent::MonitorsChanged => self.sync(shell, bar, retire),
            ShellEvent::CloseRequested { window } if self.contains(window) => {
                retire(shell, window)?;
                self.forget(window);
                shell.reply_close_request(window, CloseReply::Close)?;
                Ok(true)
            }
            ShellEvent::WindowDestroyed { window } => Ok(self.forget(window)),
            _ => Ok(false),
        }
    }

    /// Drops `window` from the bars. Returns whether it was one.
    fn forget(&mut self, window: WindowId) -> bool {
        let before = self.windows.len();
        self.windows.retain(|&(_, bar)| bar != window);
        self.windows.len() != before
    }
}

#[cfg(test)]
mod tests;
