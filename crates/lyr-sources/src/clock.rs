//! The clock module's source: the system time zone's name. [`linux`] follows
//! systemd's timedate1, so a zone changed with `timedatectl set-timezone` (or
//! `krypt menu time`) redraws the clock at once.

#[cfg(target_os = "linux")]
pub mod linux;
