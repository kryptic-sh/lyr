# Which of swaync's looks should lyr still match?

2026-10-26

Compared with swaync 0.12.6 (`data/ui/mpris_player.blp`, `mpris_player.vala`),
these differ and nobody has ruled on them. swaync is uninstalled on the owner's
machines, so a side-by-side comparison needs it installed again.

- Media art: no `http(s)` art (no HTTP client), no rounded corners (crcbl's
  `DrawList::image` takes no radius), no blurred art behind the card
  (`mpris-background`). The last two need crcbl.
- Media card layout: controls are not centred under art and text, and there are
  no shuffle or repeat buttons.
- An artist without an album is shown, where swaync shows no subtitle
  (`lyr_core::media::subtitle`).
- The centre's title and switch label are at the bar's text size, not 2rem.

The choices:

- Match them all, or the ones named.
- Leave them.

Recommendation (not an answer): leave them. The art needs an HTTP client lyr
does not have and a radius crcbl's `DrawList::image` does not take; the card
already has previous, play/pause and next, so the layout is looks and two extra
buttons; showing the artist alone says more than no subtitle, since many players
send no album; and the title follows the bar's configured text size.
