# lyr never takes the notification name back

2026-10-19

lyr claims `org.freedesktop.Notifications` with `DO_NOT_QUEUE`, so when another
daemon holds it, lyr never gets it after that daemon exits. Queueing for it
(watching `NameOwnerChanged`) would let lyr take over once the daemon goes,
though not while it stays up. It mattered when swaync held the name through its
D-Bus activation file.
