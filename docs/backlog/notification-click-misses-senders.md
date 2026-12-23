# A notification click misses some senders

2026-10-29

**Linux:** a sender whose window class or app id matches neither its name nor
its `desktop-entry` hint is not found (`lyr_wm::app::is_app`).

**Windows:** the window is found by matching each top-level window's program
against the sender's names
(`lyr_sources::notifications::windows::sender_names`), so these are started
instead of brought forward, which usually brings them forward or opens another
window: a program whose AppUserModelID and display name both differ from its
file's name, and a packaged app whose program is named apart from its package
(new Outlook's `olk.exe`). Reading each window's own AppUserModelID
(`SHGetPropertyStoreForWindow`, `PKEY_AppUserModel_ID`) would match those; it
needs COM bindings lyr does not have (`windows-bindgen` makes Bluetooth's). A
UWP app, whose windows belong to `ApplicationFrameHost.exe`, has not been tried.
`focus` and the window listing have no unit test, since they act on the real
desktop: only the found and no-window paths have run, on one machine (Chrome,
Thunderbird and PowerShell entries, 2026-11-28).

Not run anywhere: a window Windows keeps back (`Focused::Refused`), a failed
`EnumWindows`, access withdrawn while lyr runs, and a toast that fails to read
(the switch to `listing`, 2026-11-29, was checked from Linux by cross-target
clippy only).
