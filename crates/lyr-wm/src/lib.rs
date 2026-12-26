//! Workspace backends for lyr.
//!
//! It holds the Hyprland ([`hyprland`]), sway ([`sway`]) and niri ([`niri`])
//! backends, and on macOS AeroSpace's (`aerospace`); there is none for Windows
//! (`docs/modules.md#workspaces`). Each produces the same [`State`], the
//! buttons the workspace module draws, and on Linux `Compositor` picks which
//! of the first three the session runs under.

#[cfg(unix)]
pub mod aerospace;
pub mod app;
#[cfg(unix)]
mod compositor;
pub mod hyprland;
pub mod niri;
mod state;
pub mod sway;

#[cfg(unix)]
pub use compositor::{
    Changes,
    Compositor,
    Error,
};
pub use state::{
    State,
    Step,
    Workspace,
    WorkspaceId,
};
