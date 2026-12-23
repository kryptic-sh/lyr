# Checks only a person at the machine can run

2026-10-20

Most of [the manual checks](../manual-checks.md) have no recorded run. Much of
the Linux side was seen in compositors nested on the owner's laptop, and the
owner runs lyr on the live desktop, but a real monitor turned off by hypridle, a
battery charging or discharging, a successful Wi-Fi join and disconnect, and
pairing a Bluetooth device have not been seen. On Windows there has been no
working Bluetooth adapter, wireless interface or battery. No Mac with hardware
has run lyr: the macOS sources have run only on CI's Mac, which has no battery,
Wi-Fi or AeroSpace.

- Run the Linux ones on the owner's laptop.
- Run the Windows and macOS ones too, on machines with the hardware.
- Hold nothing for them.

Recommendation (not an answer): the Linux ones first; the laptop has the
battery, Wi-Fi and Bluetooth they need.
