//! The notification toasts on screen (`docs/notifications.md`):
//! the stack ([`Stack`]) drawn into one panel at the top right of the output
//! the user is on, above windows and clear of the bar.
//!
//! A click on a toast invokes its `default` action when it has one and takes
//! the toast down, and a click on a link opens it and leaves the toast up; a
//! middle click, or a click on the close button the toast under the pointer
//! shows, dismisses the notification. The panel follows
//! the stack's size in place (`Shell::set_panel`), so a toast arriving or
//! going does not flicker the others.

use std::sync::{
    Arc,
    Mutex,
    PoisonError,
};
use std::time::Instant;

use crcbl_shell::{
    Margins,
    PanelAnchor,
    PanelDesc,
    PanelKeyboard,
    PanelLayer,
    Reserve,
    Shell,
    ShellEvent,
    WindowDesc,
    WindowId,
    WindowRole,
};
use lyr_core::draw::{
    DrawList,
    Size,
};
use lyr_core::hit::Regions;
use lyr_core::notifications::Store;
use lyr_core::pointer::Press;
use lyr_core::toast::stack::{
    Part,
    Stack,
};
use lyr_render::surface::Surface;
use lyr_render::text::Text;
use lyr_shell::bars::NAMESPACE;

use crate::input::Pointer;
use crate::tooltips::Look;

/// swaync's `control-center-margin-*`: the clock panel's, and the toasts'
/// too.
pub const EDGE_MARGIN: f64 = 16.0;

/// The panel showing the stack.
struct Panel {
    window: WindowId,
    size: Size,
    list: DrawList,
    regions: Regions<Part>,
    surface: Option<Surface>,
    scale: f32,
    dirty: bool,
}

/// What a click on a toast asks for.
#[derive(Debug, PartialEq, Eq)]
pub enum Clicked {
    /// Invoke the notification's `default` action.
    Invoke(u32),
    /// Invoke the action at this index in the notification's actions.
    Action(u32, usize),
    /// Open the link at this index among the body's links.
    Link(u32, usize),
    /// Dismiss the notification.
    Dismiss(u32),
}

/// The toasts.
#[derive(Default)]
pub struct Toasts {
    store: Option<Arc<Mutex<Store>>>,
    stack: Stack,
    panel: Option<Panel>,
    pointer: Pointer,
    /// Whether the stack changed since the panel was built.
    changed: bool,
    /// When a toast's "N mins ago" next changes, so the panel is rebuilt.
    relabel_at: Option<Instant>,
}

/// The toasts' panel: an overlay at the top right of the output the user is
/// on (the focused one on Hyprland), clear of the screen's edges.
const fn panel_desc() -> PanelDesc<'static> {
    PanelDesc {
        namespace: NAMESPACE,
        monitor: None,
        layer: PanelLayer::Overlay,
        anchor: PanelAnchor::TOP.union(PanelAnchor::RIGHT),
        // Placed clear of every reserved edge, so a bar on the top or the
        // right, which reserves its edge, keeps it clear.
        reserve: Reserve::None,
        margins: Margins {
            top: EDGE_MARGIN,
            right: EDGE_MARGIN,
            bottom: 0.0,
            left: 0.0,
        },
        keyboard: PanelKeyboard::None,
    }
}

/// `size` as the window system's logical size.
fn logical(size: Size) -> crcbl_shell::LogicalSize {
    crcbl_shell::LogicalSize {
        width: f64::from(size.width),
        height: f64::from(size.height),
    }
}

impl Toasts {
    /// lyr became the notification daemon, holding `store`.
    #[cfg(any(target_os = "linux", test))]
    pub fn serve(&mut self, store: Arc<Mutex<Store>>) {
        self.store = Some(store);
    }

    /// The store, while lyr is the notification daemon.
    #[cfg(target_os = "linux")]
    pub fn store(&self) -> Option<&Arc<Mutex<Store>>> {
        self.store.as_ref()
    }

    /// The notification `id` arrived or was replaced; with the clock panel
    /// open (`panel_open`) it gets no toast.
    #[cfg(any(target_os = "linux", test))]
    pub fn notified(&mut self, id: u32, panel_open: bool, now: Instant) {
        if let Some(store) = &self.store {
            let store = store.lock().unwrap_or_else(PoisonError::into_inner);
            self.stack.notified(&store, id, panel_open, now);
            self.changed = true;
        }
    }

    /// The notification `id` closed at `now`: its toast goes.
    pub fn closed(&mut self, id: u32, now: Instant) {
        self.stack.closed(id, now);
        self.changed = true;
    }

    /// Takes every toast down: on Clear All, and when the clock panel opens,
    /// since it lists them.
    pub fn take_down(&mut self) {
        self.stack = lyr_core::toast::stack::Stack::default();
        self.changed = true;
    }

    /// When the toasts next have something to do.
    pub fn next_wake(&self) -> Option<Instant> {
        self.stack
            .next_wake()
            .into_iter()
            .chain(self.relabel_at)
            .min()
    }

    /// Reads one shell event for its surface's frame request.
    pub fn observe(&mut self, event: &ShellEvent) {
        if let Some(surface) = self.panel.as_mut().and_then(|panel| panel.surface.as_mut()) {
            surface.observe(event);
        }
    }

    /// Whether it has a frame to present that it can present now.
    pub fn ready(&self) -> bool {
        self.panel.as_ref().is_some_and(|panel| {
            panel.dirty && panel.surface.as_ref().is_none_or(Surface::frame_due)
        })
    }

    /// Whether `window` is the toasts' panel.
    pub fn owns(&self, window: WindowId) -> bool {
        self.panel
            .as_ref()
            .is_some_and(|panel| panel.window == window)
    }

    /// Takes down the toasts whose time is up. Returns the transient ones
    /// among them: kept nowhere else, they are to close as expired.
    pub fn expire(&mut self, now: Instant) -> Vec<u32> {
        let gone = self.stack.expire(now);
        if gone.is_empty() {
            return gone;
        }
        self.changed = true;
        let Some(store) = &self.store else {
            return Vec::new();
        };
        let store = store.lock().unwrap_or_else(PoisonError::into_inner);
        gone.into_iter()
            .filter(|&id| store.get(id).is_some_and(|held| held.content.transient))
            .collect()
    }

    /// Brings the panel in line with the stack at `now`: rebuilt, resized in
    /// place, opened or closed.
    pub fn sync(
        &mut self,
        shell: &mut dyn Shell,
        look: &Look<'_>,
        now: Instant,
    ) -> anyhow::Result<()> {
        if self.relabel_at.is_some_and(|at| at <= now) {
            self.changed = true;
        }
        // Each frame of a toast coming or going differs from the last.
        if self.stack.settle(now) || self.stack.moving() {
            self.changed = true;
        }
        if !std::mem::take(&mut self.changed) || self.store.is_none() {
            return Ok(());
        }
        let (list, size, regions) = self.stack.draw(
            now,
            look.measure_in,
            look.lay_out,
            look.line_height,
            look.theme,
        );
        self.relabel_at = self.stack.next_label_change(now);
        if size.height == 0.0 {
            return self.close(shell, false);
        }
        if let Some(panel) = &mut self.panel {
            // The new size comes back as the window's next `Resized`.
            if panel.size != size {
                shell.set_panel(panel.window, logical(size), &panel_desc())?;
                panel.size = size;
                if let Some(surface) = &mut panel.surface {
                    surface.awaiting_size(size);
                }
            }
            panel.list = list;
            panel.regions = regions;
            panel.dirty = true;
            return Ok(());
        }
        let window = shell.create_window(&WindowDesc {
            title: NAMESPACE,
            app_id: NAMESPACE,
            size: logical(size),
            transparent: true,
            role: WindowRole::Panel(panel_desc()),
            ..WindowDesc::default()
        })?;
        self.panel = Some(Panel {
            window,
            size,
            list,
            regions,
            surface: None,
            scale: 1.0,
            dirty: false,
        });
        Ok(())
    }

    /// Applies an event for the panel's window, returning what a click asks
    /// for.
    pub fn event(
        &mut self,
        shell: &dyn Shell,
        event: &ShellEvent,
        now: Instant,
    ) -> anyhow::Result<Option<Clicked>> {
        let Some(panel) = &mut self.panel else {
            return Ok(None);
        };
        // A panel recreated at a new size leaves events of the old one behind.
        if event.window() != Some(panel.window) {
            return Ok(None);
        }
        match *event {
            ShellEvent::Resized {
                size, scale_factor, ..
            }
            | ShellEvent::ScaleFactorChanged {
                size, scale_factor, ..
            } => {
                let device = (size.width, size.height);
                panel.scale = scale_factor as f32;
                match &mut panel.surface {
                    Some(surface) => surface.resize(device, panel.scale)?,
                    None => {
                        panel.surface =
                            Some(Surface::open(shell, panel.window, device, panel.scale)?);
                    }
                }
                panel.dirty = true;
                Ok(None)
            }
            ShellEvent::WindowDestroyed { .. } => {
                if let Some(surface) = self.panel.take().and_then(|panel| panel.surface) {
                    surface.destroy()?;
                }
                Ok(None)
            }
            _ => {
                let presses = self.pointer.handle(event, panel.scale);
                let target = self.pointer.target(&panel.regions).copied();
                let id = target.map(Part::id);
                if self.stack.hover(id, now) {
                    self.changed = true;
                }
                let (Some(target), Some(id)) = (target, id) else {
                    return Ok(None);
                };
                let clicked = presses.into_iter().find_map(|press| match (press, target) {
                    (Press::Left, Part::Body(_)) => Some(Clicked::Invoke(id)),
                    (Press::Left, Part::Action(_, index)) => Some(Clicked::Action(id, index)),
                    (Press::Left, Part::Link(_, index)) => Some(Clicked::Link(id, index)),
                    (Press::Left, Part::Close(_)) | (Press::Middle, _) => {
                        Some(Clicked::Dismiss(id))
                    }
                    _ => None,
                });
                if clicked
                    .as_ref()
                    .is_some_and(|clicked| !matches!(clicked, Clicked::Link(..)))
                {
                    self.closed(id, now);
                }
                Ok(clicked)
            }
        }
    }

    /// Draws the panel if it has a frame to present.
    pub fn draw(&mut self, shell: &mut dyn Shell, text: &Text) -> anyhow::Result<()> {
        if let Some(panel) = &mut self.panel
            && let (true, Some(surface)) = (panel.dirty, &mut panel.surface)
        {
            panel.dirty = !surface.draw_bar(shell, &panel.list, text)?;
        }
        Ok(())
    }

    /// Whether the panel is open: whether a toast is up.
    pub const fn is_open(&self) -> bool {
        self.panel.is_some()
    }

    /// Closes the panel, if it is open: its surface, then its window unless
    /// the window system has closed it already (`window_gone`).
    pub fn close(&mut self, shell: &mut dyn Shell, window_gone: bool) -> anyhow::Result<()> {
        if let Some(panel) = self.panel.take() {
            if let Some(surface) = panel.surface {
                surface.destroy()?;
            }
            if !window_gone {
                shell.destroy_window(panel.window)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
