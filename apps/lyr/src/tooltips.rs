//! A bar's tooltip (`docs/menus.md#tooltips`): when it
//! shows ([`lyr_core::tooltip`]) and the popup window that shows it, anchored
//! to the module's box, or a tray item's button, and taking no input, so the
//! pointer stays on the bar. A menu panel's buttons show theirs the same way,
//! over the panel.

use std::time::Instant;

use crcbl_shell::{
    LogicalPoint,
    LogicalRect,
    LogicalSize,
    PopupDesc,
    PopupInput,
    Shell,
    ShellCaps,
    ShellEvent,
    WindowDesc,
    WindowId,
    WindowRole,
};
use lyr_config::{
    Module,
    Position,
    Theme,
};
use lyr_core::draw::{
    self,
    DrawList,
    Size,
    Target,
    TextStyle,
};
use lyr_core::hit::{
    Rect,
    Regions,
};
use lyr_core::toast::LayOut;
use lyr_core::tooltip::Tooltip;
use lyr_render::surface::Surface;
use lyr_render::text::Text;
use lyr_shell::bars::NAMESPACE;

/// The popup showing a tooltip.
struct Popup<T> {
    window: WindowId,
    /// The module, tray button or menu button it is for.
    target: T,
    text: String,
    list: DrawList,
    /// The box it was placed against, and its own size.
    anchor: Rect,
    size: Size,
    /// Opened on the window's first resize.
    surface: Option<Surface>,
    /// Whether it must be drawn: it has not presented since it was sized.
    dirty: bool,
}

/// The window a tooltip opens from, a bar or a menu panel: the window, the
/// input regions of its last frame (the module boxes, or the menu's
/// buttons), how far its content is scrolled up (a menu taller than its
/// room), and the screen edge its bar is on, which the tooltip opens away
/// from.
pub struct Anchor<'a, T = Target<Module>> {
    pub parent: WindowId,
    pub regions: &'a Regions<T>,
    pub scroll: f32,
    pub position: Position,
}

impl<T: PartialEq> Anchor<'_, T> {
    /// Where `target` is in the window, through the scroll.
    fn rect(&self, target: &T) -> Option<Rect> {
        let rect = self.regions.rect(target)?;
        Some(Rect {
            y: rect.y - self.scroll,
            ..rect
        })
    }
}

/// How a tooltip looks: the theme's colours, and the bar font's measure.
pub struct Look<'a> {
    pub theme: &'a Theme,
    pub measure: &'a dyn Fn(&str) -> f32,
    /// The same in a style, for text that may be bold or italic
    /// (notification markup).
    pub measure_in: &'a dyn Fn(&str, TextStyle) -> f32,
    /// Lays a notification body's spans out in lines (`Text::lay_out`).
    pub lay_out: &'a LayOut<'a>,
    pub line_height: f32,
    /// The calendar's, in its own font.
    pub calendar_line_height: f32,
}

/// Whether `target` on a bar has a tooltip: a module does, and so does a
/// tray item's button; workspace buttons have none, as in waybar.
const fn on_bar(target: &Target<Module>) -> bool {
    match target {
        Target::Module(_) | Target::Button(Module::Tray, _) => true,
        Target::Button(..) => false,
    }
}

/// One window's tooltip, over targets of type `T`.
pub struct Tooltips<T = Target<Module>> {
    timer: Tooltip<T>,
    popup: Option<Popup<T>>,
}

impl<T> Default for Tooltips<T> {
    fn default() -> Self {
        Self {
            timer: Tooltip::default(),
            popup: None,
        }
    }
}

impl Tooltips {
    /// The pointer is over `target` on a bar, or `None`; only a target
    /// [`on_bar`] takes has a tooltip. `held` opened the menu or panel that
    /// is open, and shows none while it is, so its tooltip does not lie over
    /// what the click opened; nor once it closes, until the pointer moves to
    /// another target, as after any click.
    pub fn hover_bar(
        &mut self,
        target: Option<&Target<Module>>,
        held: Option<&Target<Module>>,
        now: Instant,
    ) {
        let target = target.filter(|target| on_bar(target));
        self.hover(target, now);
        if target.is_some() && target == held {
            self.press(now);
        }
    }
}

impl<T: Clone + PartialEq> Tooltips<T> {
    /// The pointer is over `target`, one that has a tooltip, or `None`.
    pub fn hover(&mut self, target: Option<&T>, now: Instant) {
        self.timer.hover(target.cloned(), now);
    }

    /// A click, which hides the tooltip.
    pub fn press(&mut self, now: Instant) {
        self.timer.press(now);
    }

    /// When the tooltip next has something to do.
    pub fn next_wake(&self) -> Option<Instant> {
        self.timer.next_wake()
    }

    /// Whether `window` is this bar's tooltip.
    pub fn owns(&self, window: WindowId) -> bool {
        self.popup
            .as_ref()
            .is_some_and(|popup| popup.window == window)
    }

    /// Reads one shell event for its surface's frame request.
    pub fn observe(&mut self, event: &ShellEvent) {
        if let Some(surface) = self.popup.as_mut().and_then(|popup| popup.surface.as_mut()) {
            surface.observe(event);
        }
    }

    /// Whether it has a frame to present that it can present now.
    pub fn ready(&self) -> bool {
        self.popup.as_ref().is_some_and(|popup| {
            popup.dirty && popup.surface.as_ref().is_none_or(Surface::frame_due)
        })
    }

    /// Opens, closes or replaces the popup so it shows what should show now:
    /// the hovered target's tooltip (`tooltip_of`) once its delay is up,
    /// anchored to its box in its window.
    pub fn sync(
        &mut self,
        shell: &mut dyn Shell,
        anchor: &Anchor<'_, T>,
        look: &Look<'_>,
        tooltip_of: impl Fn(&T) -> Option<String>,
        now: Instant,
    ) -> anyhow::Result<()> {
        self.timer.tick(now);
        let wanted = self
            .timer
            .shown()
            .and_then(|target| Some((target.clone(), tooltip_of(target)?)));
        let current = self
            .popup
            .as_ref()
            .map(|popup| (&popup.target, popup.text.as_str()));
        if current
            == wanted
                .as_ref()
                .map(|(target, text)| (target, text.as_str()))
            && !self.moved(shell, anchor)?
        {
            return Ok(());
        }
        self.close(shell)?;
        let Some((target, text)) = wanted else {
            return Ok(());
        };
        let Some(rect) = anchor.rect(&target) else {
            return Ok(());
        };
        let (list, size) = draw::tooltip(&text, look.measure, look.line_height, look.theme);
        let window = shell.create_window(&WindowDesc {
            title: NAMESPACE,
            app_id: NAMESPACE,
            size: logical_size(size),
            role: WindowRole::Popup(PopupDesc {
                parent: anchor.parent,
                anchor: logical_rect(rect),
                // Away from the screen edge the bar is on.
                placement: crate::menu_panel::placement(anchor.position),
                input: PopupInput::Passthrough,
            }),
            ..WindowDesc::default()
        })?;
        self.popup = Some(Popup {
            window,
            target,
            text,
            list,
            anchor: rect,
            size,
            surface: None,
            dirty: false,
        });
        Ok(())
    }

    /// Whether the open popup's box has moved and the popup cannot
    /// follow it, so it is to be opened again. It follows by being
    /// repositioned where the window system can.
    fn moved(&mut self, shell: &mut dyn Shell, anchor: &Anchor<'_, T>) -> anyhow::Result<bool> {
        let Some(popup) = &mut self.popup else {
            return Ok(false);
        };
        let Some(rect) = anchor.rect(&popup.target) else {
            return Ok(false);
        };
        if rect == popup.anchor {
            return Ok(false);
        }
        if !shell.caps().contains(ShellCaps::POPUP_REPOSITION) {
            return Ok(true);
        }
        shell.reposition_popup(popup.window, logical_rect(rect), logical_size(popup.size))?;
        popup.anchor = rect;
        Ok(false)
    }

    /// The popup was sized: opens its surface, or resizes it, to draw at
    /// `device` pixels.
    pub fn resized(
        &mut self,
        shell: &dyn Shell,
        device: (u32, u32),
        scale: f32,
    ) -> anyhow::Result<()> {
        let Some(popup) = &mut self.popup else {
            return Ok(());
        };
        match &mut popup.surface {
            Some(surface) => surface.resize(device, scale)?,
            None => popup.surface = Some(Surface::open(shell, popup.window, device, scale)?),
        }
        popup.dirty = true;
        Ok(())
    }

    /// Draws the popup if it has a frame to present.
    pub fn draw(&mut self, shell: &mut dyn Shell, text: &Text) -> anyhow::Result<()> {
        let Some(popup) = &mut self.popup else {
            return Ok(());
        };
        if let (true, Some(surface)) = (popup.dirty, &mut popup.surface) {
            popup.dirty = !surface.draw_bar(shell, &popup.list, text)?;
        }
        Ok(())
    }

    /// Closes the popup, if one is open.
    pub fn close(&mut self, shell: &mut dyn Shell) -> anyhow::Result<()> {
        if let Some(popup) = self.popup.take() {
            if let Some(surface) = popup.surface {
                surface.destroy()?;
            }
            shell.destroy_window(popup.window)?;
        }
        Ok(())
    }

    /// The system destroyed the popup's window (its bar went, say): drops
    /// what drew into it.
    pub fn destroyed(&mut self) -> anyhow::Result<()> {
        if let Some(surface) = self.popup.take().and_then(|popup| popup.surface) {
            surface.destroy()?;
        }
        Ok(())
    }
}

/// `rect` in crcbl's logical units.
fn logical_rect(rect: Rect) -> LogicalRect {
    LogicalRect {
        origin: LogicalPoint {
            x: f64::from(rect.x),
            y: f64::from(rect.y),
        },
        size: logical_size(Size {
            width: rect.width,
            height: rect.height,
        }),
    }
}

/// `size` in crcbl's logical units.
fn logical_size(size: Size) -> LogicalSize {
    LogicalSize {
        width: f64::from(size.width),
        height: f64::from(size.height),
    }
}

#[cfg(test)]
mod tests;
