//! What the Bluetooth, Wi-Fi and audio menus do alike: a panel beside the
//! bar, under the module that opened it and kept inside the output
//! ([`Place`], where every menu and popup of the bar's opens), taking the
//! keyboard, drawn from a draw list and its input
//! regions, the arrow keys moving an outline through the regions in the
//! order drawn, and Escape, losing focus or the window system closing it.
//!
//! It is a panel rather than a popup so `lyr panel …` can open it: a
//! Wayland popup's grab needs the serial of the input that opened it. It
//! follows its content's size in place (`Shell::set_panel`).

use crcbl_shell::{
    ButtonState,
    CloseReply,
    LogicalSize,
    Margins,
    MonitorId,
    PanelAnchor,
    PanelDesc,
    PanelKeyboard,
    PanelLayer,
    PointerButton,
    PopupPlacement,
    Reserve,
    Shell,
    ShellEvent,
    TextPurpose,
    WindowDesc,
    WindowId,
    WindowRole,
};
use lyr_config::Position;
use lyr_core::draw::{
    DrawList,
    Item,
    Size,
};
use lyr_core::hit::{
    Rect,
    Regions,
};
use lyr_core::pointer::Press;
use lyr_render::surface::Surface;
use lyr_render::text::Text;
use lyr_shell::bars::NAMESPACE;

use crate::input::Pointer;
use crate::keys::{
    self,
    Key,
};
use crate::toasts::EDGE_MARGIN;
use crate::tooltips::{
    Anchor,
    Look,
    Tooltips,
};

/// An open menu's panel.
pub struct MenuPanel<T> {
    window: WindowId,
    place: Place,
    /// The window's size: the content's, held to [`Place::max_height`].
    size: Size,
    /// What the menu holds, and how far it is scrolled when it holds more
    /// than the window shows.
    content: Size,
    scroll: f32,
    /// How far a wheel step scrolls it.
    scroll_step: f32,
    list: DrawList,
    regions: Regions<T>,
    /// The keyboard's place, by the target's index in the order drawn.
    focus: Option<usize>,
    pointer: Pointer,
    /// Where the last [`Event::Pick`] was clicked, in logical pixels; `None`
    /// when Enter chose it.
    picked_at: Option<(f32, f32)>,
    /// Which targets a drag picks again as the pointer moves, a slider's.
    drags: fn(&T) -> bool,
    /// The target the left button went down on, while it is held, when it
    /// is one [`Self::drags`] takes.
    dragging: Option<T>,
    /// Where the target the left button went down on was drawn, while it is
    /// held, drawn pushed in; not one [`Self::drags`] takes, which is no
    /// button. The place is kept rather than the target, so the shade stays
    /// when a redraw takes the button's region away (a device turning busy)
    /// or moves its index (a scan finding a device).
    pressed: Option<Rect>,
    /// The tooltip of the target under the pointer, from `tooltip_of`.
    tooltips: Tooltips<T>,
    tooltip_of: fn(&T) -> Option<&'static str>,
    scale: f32,
    surface: Option<Surface>,
    dirty: bool,
}

/// What an event did to the panel.
#[derive(Debug, PartialEq, Eq)]
pub enum Event<T> {
    Kept,
    /// It is to close.
    Close,
    /// The window system is closing its window.
    Closed,
    /// A click on a target, or Enter on the outlined one.
    Pick(T),
    /// Enter with nothing outlined.
    Enter,
    /// The keyboard moved its place: the menu is to be drawn again.
    Redraw,
}

/// Where a menu, popup or panel the bar opens sits: `GAP` past the bar's
/// edge, starting along the bar where the module that opened it starts, and
/// moved back along the bar as far as it takes to stay inside the output.
/// Every one of them opens by this rule, so they line up alike.
///
/// It is measured in the area the window system places a panel that
/// reserves nothing in: the output less every edge something reserves (the
/// work area on Windows and X11, the layer shell's usable area on Wayland),
/// which starts where the bar ends across it and runs the bar's length
/// along it, as the bar is placed in it too. So a margin `GAP` from the
/// bar's edge is `GAP` past the bar, and a module's offset from the bar's
/// start is its offset from the area's start. macOS reserves nothing for a
/// bar, so there a panel lies over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// The bar's edge of the output, which the menu opens away from.
    pub edge: Position,
    /// Where the module starts along the bar, from the bar's start (a top
    /// or bottom bar's left end, a side bar's top), in logical pixels.
    pub along: f64,
    /// The bar's length: the room a menu has along it.
    pub length: f64,
    /// The room a menu has across the bar: from the bar's far side to the
    /// output's far edge.
    pub across: f64,
    /// The output it opens on; `None` leaves that to the compositor, which
    /// puts it on the focused output.
    pub monitor: Option<MonitorId>,
}

/// Lines a wheel step scrolls a menu taller than its room, as the clock
/// panel's centre scrolls.
const SCROLL_LINES: f32 = 3.0;

/// How far past the bar's edge a menu opens: the toasts' margin, so they
/// all keep one distance.
pub const GAP: f64 = EDGE_MARGIN;

impl Place {
    /// At the output's left edge, on an output of unknown size: where
    /// `lyr panel` opens a menu no bar shows the module of.
    pub const EDGE: Self = Self {
        edge: Position::Top,
        along: EDGE_MARGIN,
        length: f64::INFINITY,
        across: f64::INFINITY,
        monitor: None,
    };

    /// Under `module`, a box on a bar `bar` big at `edge` of an output
    /// `output` big (all in logical pixels, the box in the bar's own).
    pub fn beside(
        module: Rect,
        bar: Size,
        output: Size,
        edge: Position,
        monitor: Option<MonitorId>,
    ) -> Self {
        let (along, length, across) = if edge.is_vertical() {
            (module.y, bar.height, output.width - bar.width)
        } else {
            (module.x, bar.width, output.height - bar.height)
        };
        Self {
            edge,
            along: f64::from(along),
            length: f64::from(length),
            across: f64::from(across),
            monitor,
        }
    }

    /// A panel `size` big's extent along the bar.
    fn extent_along(self, size: Size) -> f64 {
        f64::from(if self.edge.is_vertical() {
            size.height
        } else {
            size.width
        })
    }

    /// The margin from the bar's start of a panel `size` big: `along`,
    /// moved back as far as it takes to end a margin short of the bar's
    /// end, but not past its start.
    fn start(self, size: Size) -> f64 {
        self.along
            .min(self.length - self.extent_along(size) - EDGE_MARGIN)
            .max(0.0)
    }

    /// The tallest a panel here can be: beside a top or bottom bar, `GAP`
    /// past it and a margin short of the output's far edge; beside a side
    /// bar, a margin short of both its ends.
    pub fn max_height(self) -> f32 {
        let room = if self.edge.is_vertical() {
            self.length - 2.0 * EDGE_MARGIN
        } else {
            self.across - GAP - EDGE_MARGIN
        };
        room.max(0.0) as f32
    }
}

/// The anchor for a popup under `module`, on a bar `thickness` across at
/// `edge`: the module's box stretched `GAP` past the bar's edge, since a
/// popup opens against its anchor's edge, so it lands where a [`Place`]
/// puts a panel.
pub fn popup_anchor(module: Rect, thickness: f32, edge: Position) -> Rect {
    let gap = GAP as f32;
    match edge {
        Position::Top => Rect {
            height: thickness + gap - module.y,
            ..module
        },
        Position::Bottom => Rect {
            y: -gap,
            height: module.y + module.height + gap,
            ..module
        },
        Position::Left => Rect {
            width: thickness + gap - module.x,
            ..module
        },
        Position::Right => Rect {
            x: -gap,
            width: module.x + module.width + gap,
            ..module
        },
    }
}

/// Which side of its anchor a popup from a bar at `edge` opens on: away
/// from the output's edge the bar is on.
pub const fn placement(edge: Position) -> PopupPlacement {
    match edge {
        Position::Top => PopupPlacement::Below,
        Position::Bottom => PopupPlacement::Above,
        Position::Left => PopupPlacement::Right,
        Position::Right => PopupPlacement::Left,
    }
}

/// The panel, `size` big at `place`: anchored to the bar's edge and to the
/// bar's start, `GAP` past the bar, its margin along the bar moving with
/// its size to keep it inside the output.
pub fn panel_desc(size: Size, place: Place) -> PanelDesc<'static> {
    let start = place.start(size);
    let (anchor, margins) = match place.edge {
        Position::Top => (
            PanelAnchor::TOP | PanelAnchor::LEFT,
            Margins {
                top: GAP,
                left: start,
                ..Margins::default()
            },
        ),
        Position::Bottom => (
            PanelAnchor::BOTTOM | PanelAnchor::LEFT,
            Margins {
                bottom: GAP,
                left: start,
                ..Margins::default()
            },
        ),
        Position::Left => (
            PanelAnchor::LEFT | PanelAnchor::TOP,
            Margins {
                left: GAP,
                top: start,
                ..Margins::default()
            },
        ),
        Position::Right => (
            PanelAnchor::RIGHT | PanelAnchor::TOP,
            Margins {
                right: GAP,
                top: start,
                ..Margins::default()
            },
        ),
    };
    PanelDesc {
        namespace: NAMESPACE,
        monitor: place.monitor,
        layer: PanelLayer::Overlay,
        anchor,
        reserve: Reserve::None,
        margins,
        // Keys from the moment it opens. On Hyprland 0.56 the keyboard is
        // then held while the panel is mapped, and a click elsewhere closes
        // it through `pressed_outside`; on demand, focus followed the
        // pointer onto any window it crossed and closed the panel with no
        // click (2026-10-21). Elsewhere the panel hears focus leave.
        keyboard: PanelKeyboard::Exclusive,
    }
}

/// Whether `event` presses a button outside `window`: a click meant for
/// something else, which closes a panel as it would a grabbing popup.
/// Hyprland 0.56 hands a layer surface holding the exclusive keyboard every
/// click, on the bar or a window or the desktop alike, at a position outside
/// its surface (2026-10-21); elsewhere a panel only hears clicks on itself,
/// and this never answers yes.
pub fn pressed_outside(shell: &dyn Shell, window: WindowId, event: &ShellEvent) -> bool {
    let ShellEvent::Button {
        state: ButtonState::Pressed,
        position: Some(position),
        ..
    } = *event
    else {
        return false;
    };
    let Some(size) = shell
        .window_state(window)
        .ok()
        .and_then(|state| state.size())
    else {
        return false;
    };
    position.x < 0.0
        || position.y < 0.0
        || position.x >= f64::from(size.width)
        || position.y >= f64::from(size.height)
}

/// The window's size for `content` at `place`: as big, but no taller than
/// the room beside the bar.
fn held(content: Size, place: Place) -> Size {
    Size {
        width: content.width,
        height: content.height.min(place.max_height()),
    }
}

/// `size` as the window system's logical size.
pub fn logical(size: Size) -> LogicalSize {
    LogicalSize {
        width: f64::from(size.width),
        height: f64::from(size.height),
    }
}

/// The panel's window, `size` big, at `place`.
fn create(shell: &mut dyn Shell, size: Size, place: Place) -> anyhow::Result<WindowId> {
    Ok(shell.create_window(&WindowDesc {
        title: NAMESPACE,
        app_id: NAMESPACE,
        size: logical(size),
        transparent: true,
        role: WindowRole::Panel(panel_desc(size, place)),
        ..WindowDesc::default()
    })?)
}

impl<T: Copy + PartialEq> MenuPanel<T> {
    /// Opens a panel showing `list`, `size` big, with its input `regions`,
    /// at `place`; text in it is `line_height` a line.
    pub fn open(
        shell: &mut dyn Shell,
        place: Place,
        line_height: f32,
        (list, content, regions): (DrawList, Size, Regions<T>),
    ) -> anyhow::Result<Self> {
        let size = held(content, place);
        Ok(Self {
            window: create(shell, size, place)?,
            place,
            size,
            content,
            scroll: 0.0,
            scroll_step: SCROLL_LINES * line_height,
            list,
            regions,
            focus: None,
            picked_at: None,
            drags: |_| false,
            dragging: None,
            pressed: None,
            tooltips: Tooltips::default(),
            tooltip_of: |_| None,
            pointer: Pointer::default(),
            scale: 1.0,
            surface: None,
            dirty: false,
        })
    }

    /// Has a drag that starts on a target `drags` takes pick it again at
    /// every move until the button is let go.
    #[must_use]
    pub fn with_drags(mut self, drags: fn(&T) -> bool) -> Self {
        self.drags = drags;
        self
    }

    /// Has a target `tooltip_of` names show that tooltip while the pointer
    /// rests on it, as a module's shows on the bar: an icon button's word.
    #[must_use]
    pub fn with_tooltips(mut self, tooltip_of: fn(&T) -> Option<&'static str>) -> Self {
        self.tooltip_of = tooltip_of;
        self
    }

    /// Whether `window` is the panel's, or its tooltip's.
    pub fn owns(&self, window: WindowId) -> bool {
        self.window == window || self.tooltips.owns(window)
    }

    /// When its tooltip next has something to do.
    pub fn next_wake(&self) -> Option<std::time::Instant> {
        self.tooltips.next_wake()
    }

    /// Its window, which a popup over it is anchored to.
    pub const fn window(&self) -> WindowId {
        self.window
    }

    /// Its size.
    #[cfg(test)]
    pub const fn size(&self) -> Size {
        self.size
    }

    /// Reads one shell event for its surface's frame request, and its
    /// tooltip's.
    pub fn observe(&mut self, event: &ShellEvent) {
        if let Some(surface) = &mut self.surface {
            surface.observe(event);
        }
        self.tooltips.observe(event);
    }

    /// Whether it has a frame to present that it can present now; one whose
    /// last frame's answer has not come waits for it rather than for nothing.
    pub fn ready(&self) -> bool {
        self.dirty && self.surface.as_ref().is_none_or(Surface::frame_due) || self.tooltips.ready()
    }

    /// Where the last pick was clicked across `target`, 0 – 1 of its width;
    /// `None` when Enter chose it or it is not drawn.
    pub fn picked_across(&self, target: &T) -> Option<f32>
    where
        T: PartialEq,
    {
        let (x, _) = self.picked_at?;
        Some(self.regions.rect(target)?.across(x))
    }

    /// Turns the window system's text input on for `purpose`, or off.
    pub fn set_typing(
        &self,
        shell: &mut dyn Shell,
        purpose: Option<TextPurpose>,
    ) -> anyhow::Result<()> {
        Ok(shell.set_text_input(self.window, purpose)?)
    }

    /// Takes the keyboard's outline away, so Enter is the menu's own.
    pub const fn unfocus(&mut self) {
        self.focus = None;
    }

    /// The target the keyboard is on.
    pub fn focused(&self) -> Option<T> {
        self.regions.targets().nth(self.focus?).copied()
    }

    /// Shows `list`, `content` big, with its input `regions`, keeping the
    /// keyboard's place within them, and resizing the window in place if its
    /// size changed; the new size comes back as its next `Resized`.
    pub fn show(
        &mut self,
        shell: &mut dyn Shell,
        (list, content, regions): (DrawList, Size, Regions<T>),
    ) -> anyhow::Result<()> {
        let count = regions.targets().count();
        self.focus = self.focus.filter(|_| count > 0).map(|at| at.min(count - 1));
        let size = held(content, self.place);
        if size != self.size {
            shell.set_panel(self.window, logical(size), &panel_desc(size, self.place))?;
            self.size = size;
            if let Some(surface) = &mut self.surface {
                surface.awaiting_size(size);
            }
        }
        self.content = content;
        self.list = list;
        self.regions = regions;
        self.scroll_to(self.scroll);
        // What is under the pointer may have moved (a scan finding a device
        // renumbers the rows), and the tooltip names what is there now.
        self.hover(std::time::Instant::now());
        self.dirty = true;
        Ok(())
    }

    /// How far it can scroll: what it holds beyond what the window shows.
    fn scroll_max(&self) -> f32 {
        (self.content.height - self.size.height).max(0.0)
    }

    /// Scrolls to `scroll`, held to what there is.
    fn scroll_to(&mut self, scroll: f32) {
        self.scroll = scroll.clamp(0.0, self.scroll_max());
    }

    /// Scrolls the keyboard's place into view.
    fn reveal_focus(&mut self) {
        let Some(rect) = self.focus.and_then(|at| self.regions.rect_at(at)) else {
            return;
        };
        if rect.y < self.scroll {
            self.scroll_to(rect.y);
        } else if rect.y + rect.height > self.scroll + self.size.height {
            self.scroll_to(rect.y + rect.height - self.size.height);
        }
    }

    /// Where `target` is in the window, through the scroll: what a popup
    /// over it is anchored to. `None` when it is not drawn.
    pub fn rect_of(&self, target: &T) -> Option<Rect>
    where
        T: PartialEq,
    {
        let rect = self.regions.rect(target)?;
        Some(Rect {
            y: rect.y - self.scroll,
            ..rect
        })
    }

    /// The target under the pointer, through the scroll.
    fn under_pointer(&self) -> Option<&T> {
        let (x, y) = self.pointer.position()?;
        self.regions.hit(x, y + self.scroll)
    }

    /// Has the tooltip follow the target under the pointer, if it has one.
    fn hover(&mut self, now: std::time::Instant) {
        let tooltip_of = self.tooltip_of;
        let hovered = self
            .under_pointer()
            .copied()
            .filter(|target| tooltip_of(target).is_some());
        self.tooltips.hover(hovered.as_ref(), now);
    }

    /// What the window shows: the list with the held button pushed in, or
    /// when it holds more than fits, its frame at the window's size and the
    /// rest scrolled inside it.
    fn visible(&self) -> DrawList {
        let mut items = self.list.items.clone();
        if let Some(rect) = self.pressed {
            // Its corners are the frame's, which `lyr_core::menu::frame`
            // puts first: the theme's radius, as every button's.
            let radius = match items.first() {
                Some(Item::Box { radius, .. }) => *radius,
                _ => 0.0,
            };
            items.push(lyr_core::menu::pressed(rect, radius));
        }
        if self.scroll_max() <= 0.0 {
            return DrawList { items };
        }
        let whole = |rect: &lyr_core::hit::Rect| {
            rect.x == 0.0
                && rect.y == 0.0
                && rect.width == self.content.width
                && rect.height == self.content.height
        };
        // `lyr_core::menu::frame` puts the box first; anything else is
        // clipped and scrolled whole.
        let frame = match items.first() {
            Some(Item::Box { rect, .. }) if whole(rect) => Some(items.remove(0)),
            _ => None,
        };
        let view = lyr_core::hit::Rect {
            x: 0.0,
            y: 0.0,
            width: self.size.width,
            height: self.size.height,
        };
        let (mut shown, inset) = match frame {
            Some(Item::Box {
                radius,
                fill,
                border,
                ..
            }) => (
                vec![Item::Box {
                    rect: view,
                    radius,
                    fill,
                    border,
                }],
                border.map_or(0.0, |(width, _)| width),
            ),
            _ => (Vec::new(), 0.0),
        };
        shown.push(Item::Clip {
            rect: lyr_core::hit::Rect {
                x: inset,
                y: inset,
                width: (view.width - 2.0 * inset).max(0.0),
                height: (view.height - 2.0 * inset).max(0.0),
            },
            items: items
                .into_iter()
                .map(|item| item.offset(0.0, -self.scroll))
                .collect(),
        });
        DrawList { items: shown }
    }

    /// Applies an event for the panel's window. A menu that types takes
    /// its text, Backspace and its own Escape before this.
    pub fn event(&mut self, shell: &mut dyn Shell, event: &ShellEvent) -> anyhow::Result<Event<T>> {
        // Its tooltip's window: sized, or gone with the panel.
        if event
            .window()
            .is_some_and(|window| self.tooltips.owns(window))
        {
            match *event {
                ShellEvent::Resized {
                    size, scale_factor, ..
                }
                | ShellEvent::ScaleFactorChanged {
                    size, scale_factor, ..
                } => {
                    self.tooltips
                        .resized(shell, (size.width, size.height), scale_factor as f32)?
                }
                ShellEvent::WindowDestroyed { .. } => self.tooltips.destroyed()?,
                _ => {}
            }
            return Ok(Event::Kept);
        }
        if event.window() != Some(self.window) {
            return Ok(Event::Kept);
        }
        match *event {
            ShellEvent::Resized {
                size, scale_factor, ..
            }
            | ShellEvent::ScaleFactorChanged {
                size, scale_factor, ..
            } => {
                let device = (size.width, size.height);
                self.scale = scale_factor as f32;
                match &mut self.surface {
                    Some(surface) => surface.resize(device, self.scale)?,
                    None => {
                        self.surface = Some(Surface::open(shell, self.window, device, self.scale)?);
                    }
                }
                self.dirty = true;
            }
            ShellEvent::CloseRequested { window } => {
                shell.reply_close_request(window, CloseReply::Close)?;
                return Ok(Event::Closed);
            }
            ShellEvent::Focus { focused: false, .. } => return Ok(Event::Close),
            ShellEvent::Button { .. } if pressed_outside(shell, self.window, event) => {
                return Ok(Event::Close);
            }
            ShellEvent::Key { .. } if keys::pressed(event) == Some(Key::Escape) => {
                return Ok(Event::Close);
            }
            ShellEvent::Key { .. } => {
                let count = self.regions.targets().count();
                if count == 0 {
                    return Ok(Event::Kept);
                }
                let key = keys::pressed(event);
                if let Some(focus) = keys::moved(self.focus, count, key) {
                    self.focus = Some(focus);
                    self.reveal_focus();
                    return Ok(Event::Redraw);
                }
                if key == Some(Key::Enter) {
                    self.picked_at = None;
                    return Ok(self.focused().map_or(Event::Enter, Event::Pick));
                }
            }
            ShellEvent::Button {
                button: PointerButton::Left,
                state: ButtonState::Released,
                ..
            } => {
                self.dragging = None;
                if self.pressed.take().is_some() {
                    self.dirty = true;
                }
            }
            _ => {
                let presses = self.pointer.handle(event, self.scale);
                let scrolled = presses
                    .iter()
                    .fold(self.scroll, |scroll, press| match press {
                        Press::ScrollUp => scroll - self.scroll_step,
                        Press::ScrollDown => scroll + self.scroll_step,
                        _ => scroll,
                    });
                if scrolled != self.scroll {
                    let before = self.scroll;
                    self.scroll_to(scrolled);
                    if self.scroll != before {
                        self.dirty = true;
                    }
                }
                let now = std::time::Instant::now();
                self.hover(now);
                if presses.contains(&Press::Left) {
                    self.tooltips.press(now);
                }
                if presses.contains(&Press::Left)
                    && let Some(&target) = self.under_pointer()
                {
                    self.picked_at = self.pointer.position();
                    self.dragging = (self.drags)(&target).then_some(target);
                    if self.dragging.is_none() {
                        self.pressed = self.regions.rect(&target);
                        self.dirty = true;
                    }
                    return Ok(Event::Pick(target));
                }
                if let (ShellEvent::PointerMotion { .. }, Some(target)) = (event, self.dragging) {
                    self.picked_at = self.pointer.position();
                    return Ok(Event::Pick(target));
                }
            }
        }
        Ok(Event::Kept)
    }

    /// Draws the panel if it has a frame to present, and opens, closes or
    /// draws its tooltip, in `look`, as the pointer and the clock call for.
    pub fn draw(
        &mut self,
        shell: &mut dyn Shell,
        text: &Text,
        look: &Look<'_>,
    ) -> anyhow::Result<()> {
        if self.dirty {
            let visible = self.visible();
            if let Some(surface) = &mut self.surface {
                self.dirty = !surface.draw_bar(shell, &visible, text)?;
            }
        }
        let anchor = Anchor {
            parent: self.window,
            regions: &self.regions,
            scroll: self.scroll,
            position: self.place.edge,
        };
        let tooltip_of = self.tooltip_of;
        self.tooltips.sync(
            shell,
            &anchor,
            look,
            |target| tooltip_of(target).map(str::to_owned),
            std::time::Instant::now(),
        )?;
        self.tooltips.draw(shell, text)
    }

    /// Closes the panel: its tooltip and surface, then its window unless the
    /// window system has closed it already (`window_gone`), and its tooltip
    /// with it.
    pub fn close(mut self, shell: &mut dyn Shell, window_gone: bool) -> anyhow::Result<()> {
        if window_gone {
            self.tooltips.destroyed()?;
        } else {
            self.tooltips.close(shell)?;
        }
        if let Some(surface) = self.surface {
            surface.destroy()?;
        }
        if !window_gone {
            shell.destroy_window(self.window)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crcbl_shell::{
        ButtonState,
        HeadlessShell,
        KeyCode,
        MonitorId,
        PanelAnchor,
        PhysicalPoint,
        PointerButton,
        ScrollDelta,
        Shell,
        ShellEvent,
    };
    use lyr_config::{
        Platform,
        Position,
        from_sources,
    };
    use lyr_core::draw::{
        Item,
        Size,
    };
    use lyr_core::hit::{
        Rect,
        Regions,
    };
    use lyr_core::menu;

    use super::{
        Event,
        GAP,
        MenuPanel,
        Place,
        held,
        panel_desc,
        placement,
        popup_anchor,
    };
    use crate::toasts::EDGE_MARGIN;

    #[test]
    fn a_panel_stays_inside_its_output() {
        let size = Size {
            width: 600.0,
            height: 200.0,
        };
        let place = |along| Place {
            along,
            length: 1920.0,
            ..Place::EDGE
        };
        assert!(
            (place(100.0).start(size) - 100.0).abs() < f64::EPSILON,
            "room"
        );
        assert!(
            (place(1500.0).start(size) - (1920.0 - 600.0 - EDGE_MARGIN)).abs() < f64::EPSILON,
            "moved left to end a margin from the right edge"
        );
        let narrow = Place {
            along: 100.0,
            length: 400.0,
            ..Place::EDGE
        };
        assert!(
            narrow.start(size).abs() < f64::EPSILON,
            "wider than the output"
        );
        assert!((Place::EDGE.start(size) - EDGE_MARGIN).abs() < f64::EPSILON);
    }

    #[test]
    fn panels_open_a_gap_past_the_bar_s_edge() {
        let size = Size {
            width: 300.0,
            height: 200.0,
        };
        let top = panel_desc(size, Place::EDGE);
        assert_eq!(top.anchor, PanelAnchor::TOP | PanelAnchor::LEFT);
        assert!((top.margins.top - GAP).abs() < f64::EPSILON);
        let bottom = panel_desc(
            size,
            Place {
                edge: Position::Bottom,
                ..Place::EDGE
            },
        );
        assert_eq!(bottom.anchor, PanelAnchor::BOTTOM | PanelAnchor::LEFT);
        assert!((bottom.margins.bottom - GAP).abs() < f64::EPSILON);
        assert!(bottom.margins.top.abs() < f64::EPSILON);
        let room = Place {
            across: 1000.0,
            ..Place::EDGE
        };
        assert!((room.max_height() - (1000.0 - 2.0 * GAP as f32)).abs() < f32::EPSILON);
    }

    #[test]
    fn beside_a_side_bar_a_panel_opens_level_with_its_module() {
        let size = Size {
            width: 300.0,
            height: 200.0,
        };
        let place = |edge, along| Place {
            along,
            length: 1000.0,
            edge,
            ..Place::EDGE
        };
        let left = panel_desc(size, place(Position::Left, 300.0));
        assert_eq!(left.anchor, PanelAnchor::LEFT | PanelAnchor::TOP);
        assert!(
            (left.margins.left - GAP).abs() < f64::EPSILON,
            "past the bar"
        );
        assert!((left.margins.top - 300.0).abs() < f64::EPSILON, "level");
        let right = panel_desc(size, place(Position::Right, 900.0));
        assert_eq!(right.anchor, PanelAnchor::RIGHT | PanelAnchor::TOP);
        assert!((right.margins.right - GAP).abs() < f64::EPSILON);
        assert!(
            (right.margins.top - (1000.0 - 200.0 - EDGE_MARGIN)).abs() < f64::EPSILON,
            "moved up to stay on the output"
        );
    }

    #[test]
    fn a_place_runs_along_the_bar_on_every_edge() {
        // A box 300 px along a bar 1920 x 50 or 50 x 1040: the bar's length
        // is the work area's, short of a 1920 x 1080 output's.
        let module = Rect {
            x: 300.0,
            y: 300.0,
            width: 30.0,
            height: 24.0,
        };
        let output = Size {
            width: 1920.0,
            height: 1080.0,
        };
        let across = Size {
            width: 1920.0,
            height: 50.0,
        };
        let down = Size {
            width: 50.0,
            height: 1040.0,
        };
        let place = |bar, edge| Place::beside(module, bar, output, edge, None);
        for edge in [Position::Top, Position::Bottom] {
            let at = place(across, edge);
            assert!((at.along - 300.0).abs() < f64::EPSILON, "{edge:?}");
            assert!((at.length - 1920.0).abs() < f64::EPSILON, "{edge:?}");
            assert!((at.across - 1030.0).abs() < f64::EPSILON, "{edge:?}");
            assert!(
                (at.max_height() - (1030.0 - 2.0 * GAP as f32)).abs() < f32::EPSILON,
                "{edge:?}: a gap past the bar and a margin short of the far edge"
            );
        }
        for edge in [Position::Left, Position::Right] {
            let at = place(down, edge);
            assert!((at.along - 300.0).abs() < f64::EPSILON, "{edge:?}");
            assert!(
                (at.length - 1040.0).abs() < f64::EPSILON,
                "{edge:?}: the bar's length, not the output's height"
            );
            assert!((at.across - 1870.0).abs() < f64::EPSILON, "{edge:?}");
            assert!(
                (at.max_height() - (1040.0 - 2.0 * EDGE_MARGIN as f32)).abs() < f32::EPSILON,
                "{edge:?}: a margin short of both ends"
            );
        }
    }

    #[test]
    fn a_panel_is_anchored_to_the_bar_s_edge_and_start_on_every_edge() {
        let size = Size {
            width: 300.0,
            height: 200.0,
        };
        let place = |edge| Place {
            edge,
            along: 120.0,
            length: 1000.0,
            across: 1000.0,
            monitor: None,
        };
        let close = |a: f64, b: f64| (a - b).abs() < f64::EPSILON;
        let top = panel_desc(size, place(Position::Top));
        assert_eq!(top.anchor, PanelAnchor::TOP | PanelAnchor::LEFT);
        assert!(close(top.margins.top, GAP) && close(top.margins.left, 120.0));
        assert!(close(top.margins.right, 0.0) && close(top.margins.bottom, 0.0));
        let bottom = panel_desc(size, place(Position::Bottom));
        assert_eq!(bottom.anchor, PanelAnchor::BOTTOM | PanelAnchor::LEFT);
        assert!(close(bottom.margins.bottom, GAP) && close(bottom.margins.left, 120.0));
        assert!(close(bottom.margins.top, 0.0) && close(bottom.margins.right, 0.0));
        let left = panel_desc(size, place(Position::Left));
        assert_eq!(left.anchor, PanelAnchor::LEFT | PanelAnchor::TOP);
        assert!(close(left.margins.left, GAP) && close(left.margins.top, 120.0));
        assert!(close(left.margins.right, 0.0) && close(left.margins.bottom, 0.0));
        let right = panel_desc(size, place(Position::Right));
        assert_eq!(right.anchor, PanelAnchor::RIGHT | PanelAnchor::TOP);
        assert!(close(right.margins.right, GAP) && close(right.margins.top, 120.0));
        assert!(close(right.margins.left, 0.0) && close(right.margins.bottom, 0.0));

        // Along a side bar it is held by its height, not its width: 900
        // down a 1000 px bar, a 200 px tall panel moves up to end a margin
        // short of its end.
        let low = Place {
            along: 900.0,
            ..place(Position::Left)
        };
        assert!(close(
            panel_desc(size, low).margins.top,
            1000.0 - 200.0 - EDGE_MARGIN
        ));
        let high = Place {
            along: 700.0,
            ..place(Position::Right)
        };
        assert!(
            close(panel_desc(size, high).margins.top, 700.0),
            "a 300 px wide panel fits 700 px down"
        );
    }

    #[test]
    fn a_popup_opens_away_from_the_bar_s_edge() {
        use crcbl_shell::PopupPlacement;
        assert_eq!(placement(Position::Top), PopupPlacement::Below);
        assert_eq!(placement(Position::Bottom), PopupPlacement::Above);
        assert_eq!(placement(Position::Left), PopupPlacement::Right);
        assert_eq!(placement(Position::Right), PopupPlacement::Left);
    }

    #[test]
    fn a_panel_opens_on_its_place_s_output() {
        let size = Size {
            width: 300.0,
            height: 200.0,
        };
        assert_eq!(panel_desc(size, Place::EDGE).monitor, None);
        let second = Place {
            monitor: Some(MonitorId(2)),
            ..Place::EDGE
        };
        assert_eq!(panel_desc(size, second).monitor, Some(MonitorId(2)));
    }

    /// Ten 60 px rows in a 600 px menu, with room for 200 px of it.
    fn tall() -> (MenuPanel<usize>, HeadlessShell) {
        let theme = from_sources(None, Platform::Linux)
            .expect("the defaults")
            .theme;
        let content = Size {
            width: 100.0,
            height: 600.0,
        };
        let mut regions = Regions::default();
        for row in 0..10_u8 {
            let rect = Rect {
                x: 0.0,
                y: f32::from(row) * 60.0,
                width: 100.0,
                height: 60.0,
            };
            regions.push(rect, usize::from(row));
        }
        let place = Place {
            across: 200.0 + 2.0 * GAP,
            ..Place::EDGE
        };
        let mut shell = HeadlessShell::new();
        let panel = MenuPanel::open(
            &mut shell,
            place,
            20.0,
            (
                menu::frame(content, Vec::new(), None, &theme),
                content,
                regions,
            ),
        )
        .expect("opened");
        (panel, shell)
    }

    /// Feeds the panel its queued events, sizing ones left out (they open
    /// a GPU surface).
    fn pump(panel: &mut MenuPanel<usize>, shell: &mut HeadlessShell) -> Vec<Event<usize>> {
        let mut events = Vec::new();
        shell.pump(&mut |event| events.push(event));
        events
            .iter()
            .filter(|event| !matches!(event, ShellEvent::Resized { .. }))
            .map(|event| panel.event(shell, event).expect("applied"))
            .collect()
    }

    #[test]
    fn a_menu_taller_than_its_room_scrolls() {
        let (mut panel, mut shell) = tall();
        let window = panel.window;
        assert!(
            (panel.size().height - 200.0).abs() < f32::EPSILON,
            "held to the room"
        );

        // The fifth row, 240 – 300, comes into view at the bottom.
        for _ in 0..5 {
            shell.key_press(window, KeyCode::ArrowDown).expect("a key");
        }
        pump(&mut panel, &mut shell);
        assert_eq!(panel.focused(), Some(4));
        assert!(
            (panel.scroll - 100.0).abs() < f32::EPSILON,
            "{}",
            panel.scroll
        );

        // Drawn as the frame at the window's size, the rows clipped in it.
        let visible = panel.visible();
        assert!(matches!(
            visible.items.first(),
            Some(Item::Box { rect, .. }) if (rect.height - 200.0).abs() < f32::EPSILON
        ));
        assert!(matches!(visible.items.get(1), Some(Item::Clip { .. })));

        // A click 10 px down hits the row scrolled under it, the second.
        let at = PhysicalPoint { x: 50.0, y: 10.0 };
        shell.move_pointer(window, at, (0.0, 0.0)).expect("moved");
        shell
            .button(window, PointerButton::Left, ButtonState::Pressed, Some(at))
            .expect("clicked");
        assert!(pump(&mut panel, &mut shell).contains(&Event::Pick(1)));

        // The wheel goes no further than the last row.
        for _ in 0..100 {
            shell
                .scroll(window, ScrollDelta::Lines { x: 0.0, y: -1.0 }, Some(at))
                .expect("scrolled");
        }
        pump(&mut panel, &mut shell);
        assert!(
            (panel.scroll - 400.0).abs() < f32::EPSILON,
            "{}",
            panel.scroll
        );
    }

    #[test]
    fn a_press_outside_the_panel_closes_it() {
        let (mut panel, mut shell) = tall();
        let window = panel.window;
        pump(&mut panel, &mut shell);
        let inside = PhysicalPoint { x: 50.0, y: 10.0 };
        shell
            .button(
                window,
                PointerButton::Left,
                ButtonState::Pressed,
                Some(inside),
            )
            .expect("clicked");
        let events = pump(&mut panel, &mut shell);
        assert!(!events.contains(&Event::Close), "{events:?}");

        // Where Hyprland put a click on the bar above it.
        let outside = PhysicalPoint { x: 569.0, y: -41.0 };
        shell
            .button(
                window,
                PointerButton::Left,
                ButtonState::Pressed,
                Some(outside),
            )
            .expect("clicked");
        assert_eq!(pump(&mut panel, &mut shell), [Event::Close]);
    }

    #[test]
    fn a_menu_that_fits_draws_as_it_is() {
        let (mut panel, _shell) = tall();
        panel.place.across = 1000.0;
        panel.size = held(panel.content, panel.place);
        assert_eq!(panel.visible(), panel.list);
    }

    /// Whether `panel` draws the pressed shade over `rect`.
    fn shaded(panel: &MenuPanel<usize>, rect: Rect) -> bool {
        panel.visible().items.iter().any(|item| {
            matches!(item, Item::Box { rect: at, fill, .. }
                if *at == rect && *fill == menu::PRESSED_SHADE)
        })
    }

    #[test]
    fn a_held_button_shows_pushed_in_until_it_is_let_go() {
        let (mut panel, mut shell) = tall();
        let window = panel.window;
        panel.place.across = 1000.0;
        panel.size = held(panel.content, panel.place);
        let second = Rect {
            x: 0.0,
            y: 60.0,
            width: 100.0,
            height: 60.0,
        };
        assert!(!shaded(&panel, second), "nothing held yet");

        let at = PhysicalPoint { x: 50.0, y: 70.0 };
        shell.move_pointer(window, at, (0.0, 0.0)).expect("moved");
        shell
            .button(window, PointerButton::Left, ButtonState::Pressed, Some(at))
            .expect("pressed");
        assert!(pump(&mut panel, &mut shell).contains(&Event::Pick(1)));
        assert!(shaded(&panel, second), "held down");
        assert!(panel.dirty, "drawn again to show it");
        // A redraw that takes the button's region away, as a device turning
        // busy does, leaves it pushed in where it was.
        panel.regions = Regions::default();
        assert!(shaded(&panel, second), "still held down");

        panel.dirty = false;
        shell
            .button(window, PointerButton::Left, ButtonState::Released, Some(at))
            .expect("released");
        pump(&mut panel, &mut shell);
        assert!(!shaded(&panel, second), "let go");
        assert!(panel.dirty, "drawn again to show it");
    }

    #[test]
    fn only_a_target_with_a_tooltip_starts_its_timer_and_a_click_stops_it() {
        let (panel, mut shell) = tall();
        let mut panel = panel.with_tooltips(|row| (*row == 1).then_some("Connect"));
        let window = panel.window;
        let over = |shell: &mut HeadlessShell, y| {
            let at = PhysicalPoint { x: 50.0, y };
            shell.move_pointer(window, at, (0.0, 0.0)).expect("moved");
            at
        };
        over(&mut shell, 10.0);
        pump(&mut panel, &mut shell);
        assert_eq!(panel.next_wake(), None, "the first row has none");
        let at = over(&mut shell, 70.0);
        pump(&mut panel, &mut shell);
        assert!(panel.next_wake().is_some(), "the second row has one");
        shell
            .button(window, PointerButton::Left, ButtonState::Pressed, Some(at))
            .expect("pressed");
        pump(&mut panel, &mut shell);
        assert_eq!(panel.next_wake(), None, "a click hides it");
    }

    #[test]
    fn a_redraw_that_moves_the_rows_moves_the_tooltip_with_them() {
        let (panel, mut shell) = tall();
        let mut panel = panel.with_tooltips(|row| (*row == 1).then_some("Connect"));
        let window = panel.window;
        let at = PhysicalPoint { x: 50.0, y: 70.0 };
        shell.move_pointer(window, at, (0.0, 0.0)).expect("moved");
        pump(&mut panel, &mut shell);
        assert!(panel.next_wake().is_some(), "over the second row");

        // A row comes in above it, as a scan finds a device: the pointer is
        // now over row 2, which has no tooltip.
        let mut regions = Regions::default();
        for row in 0..10_u8 {
            let rect = Rect {
                x: 0.0,
                y: f32::from(row) * 60.0,
                width: 100.0,
                height: 60.0,
            };
            regions.push(rect, usize::from(row) + 1);
        }
        let (list, content) = (panel.list.clone(), panel.content);
        panel
            .show(&mut shell, (list, content, regions))
            .expect("shown");
        assert_eq!(panel.next_wake(), None, "its tooltip went with it");
    }

    #[test]
    fn a_dragged_target_is_not_shown_pushed_in() {
        let (panel, mut shell) = tall();
        let mut panel = panel.with_drags(|_| true);
        let window = panel.window;
        panel.place.across = 1000.0;
        panel.size = held(panel.content, panel.place);
        let at = PhysicalPoint { x: 50.0, y: 10.0 };
        shell.move_pointer(window, at, (0.0, 0.0)).expect("moved");
        shell
            .button(window, PointerButton::Left, ButtonState::Pressed, Some(at))
            .expect("pressed");
        pump(&mut panel, &mut shell);
        let first = Rect {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 60.0,
        };
        assert!(!shaded(&panel, first), "a slider is not a button");
    }

    #[test]
    fn a_popup_lands_where_a_panel_does() {
        // A 37 px module box 7 px down a 50 px bar.
        let module = Rect {
            x: 120.0,
            y: 7.0,
            width: 40.0,
            height: 37.0,
        };
        let gap = GAP as f32;
        let below = popup_anchor(module, 50.0, Position::Top);
        assert!((below.x - 120.0).abs() < f32::EPSILON, "left edges aligned");
        assert!((below.y + below.height - (50.0 + gap)).abs() < f32::EPSILON);
        let above = popup_anchor(module, 50.0, Position::Bottom);
        assert!((above.y + gap).abs() < f32::EPSILON, "a gap above the bar");
        assert!((above.y + above.height - (module.y + module.height)).abs() < f32::EPSILON);
    }

    #[test]
    fn beside_a_side_bar_a_popup_s_anchor_reaches_past_it() {
        // A box 10 px into a 50 px side bar, 300 px down it.
        let module = Rect {
            x: 10.0,
            y: 300.0,
            width: 30.0,
            height: 24.0,
        };
        let gap = GAP as f32;
        let right_of = popup_anchor(module, 50.0, Position::Left);
        assert!(
            (right_of.y - 300.0).abs() < f32::EPSILON,
            "top edges aligned"
        );
        assert!((right_of.x + right_of.width - (50.0 + gap)).abs() < f32::EPSILON);
        let left_of = popup_anchor(module, 50.0, Position::Right);
        assert!(
            (left_of.x + gap).abs() < f32::EPSILON,
            "a gap left of the bar"
        );
        assert!((left_of.x + left_of.width - (module.x + module.width)).abs() < f32::EPSILON);
    }
}
