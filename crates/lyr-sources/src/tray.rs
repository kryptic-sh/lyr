//! The tray's source (`docs/modules.md#tray`): StatusNotifierItems on
//! Linux ([`linux`]) and their icons ([`icon`]). Windows and macOS have no
//! tray to host.

#[cfg(target_os = "linux")]
pub mod icon;
#[cfg(target_os = "linux")]
pub mod linux;
