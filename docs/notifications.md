# Notifications

On Linux lyr is the notification daemon, with toasts and, in the clock panel
under the calendar, the history and media players (the owner's decision,
2026-10-16). It replaced swaync. The interface is the Desktop Notifications
Specification 1.3; where the spec leaves a choice, lyr does what swaync 0.12.6
did with the dotfiles' config.

## Choices

- **Another daemon keeps the name** unless `notifications.replace = true`, so
  switching daemons is a dotfiles change rather than a race at start-up
  ([lyr does not take it back later](backlog/never-retakes-notification-name.md)).
  A swaync that is merely installed is such a daemon: its D-Bus activation file
  starts it whenever nobody holds the name, so it has to be uninstalled.
- The history is in memory and lost when lyr exits, MPRIS art is read from
  `file://` and `data:` URLs only, since lyr has no HTTP client, and critical
  notifications show during do-not-disturb, as swaync's do
  ([the first two are provisional](backlog/provisional-defaults.md)).
- A body's link opens only when it is `http` or `https`, with no confirmation
  (the owner's choice, 2026-10-26).
- swaync's inhibited states come from its inhibitors, which nothing in the
  dotfiles uses, so lyr has none and the bell has no inhibited state.
- lyr's close button on a centre entry sits where a toast's does: swaync's
  margins would put it partly outside lyr's entry.
- A picture file over `icons::MAX_FILE_BYTES` is not read, and one over crcbl's
  limits is refused [rather than scaled](backlog/large-notification-images.md).

## Clicks focus the sender

A click on a notification's body brings the sender's window forward, switching
to its workspace (the owner's request, 2026-10-29).

- **Linux:** the compositor is asked to focus the most recently focused window
  whose class or app id matches the `desktop-entry` hint or the application's
  name, then the `default` action is invoked after an `ActivationToken`. The
  token alone is not enough on Hyprland: with `misc:focus_on_activate` off, its
  default, an activation only marks the window urgent. An action button does not
  focus. Thunderbird's notifications and window match (read on 158, 2026-11-01).
  X11 is not covered: lyr has no X11 backend.
- **Windows:** lyr's click brings forward the sender's window, or starts the
  sender by its AppUserModelID when it has none. It cannot do what the toast's
  own click does (open that email, say): the listener cannot activate a toast.
  [Some senders are not matched](backlog/notification-click-misses-senders.md).
- **macOS:** lyr draws no notifications.

## Windows

Windows draws its own toasts and keeps its own centre; lyr lists its
notifications in the clock panel (the owner's decision, 2026-10-30) through
crcbl-notify's `UserNotificationListener`.

- An unpackaged program may use the listener once Windows' notification-access
  setting allows it, but subscribing to `NotificationChanged` fails there
  (`0x80070490`), so lyr polls.
- Dismissing in the panel dismisses in Windows. Windows' Do Not Disturb has no
  public API, so the panel has no switch for it.
- The bell shows whether any are waiting; its click opens the notification
  centre (`ms-actioncenter:`).

## macOS

No public API reads notifications, opens Notification Center or toggles Focus,
so the module is left out.
