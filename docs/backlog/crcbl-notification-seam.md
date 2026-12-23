# Move notifications onto crcbl's seam

2026-10-20

The owner asked (2026-10-20) that crcbl gain one API for creating, reading,
updating and dismissing notifications on every platform, and that lyr's
notification work use it. crcbl has released the Windows read and dismiss side
(`crcbl-notify`, which lyr uses). When the rest lands: move lyr's Linux daemon
(`lyr_sources::notifications::linux`) and `notify_session` onto it, and the
Windows bell to real state where the seam can read it.
