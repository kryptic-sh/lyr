# A network source for machines without NetworkManager?

2026-10-15

The network module reads NetworkManager over zbus, which the dotfiles use; on a
machine without it the module is left out.

- Build the design's fallback: rtnetlink for links and addresses (a new crate,
  `rtnetlink` or `neli`) and an nl80211 read every 30 s for the Wi-Fi signal,
  which lyr would have to poll.
- Leave the module out there.

Recommendation (not an answer): leave it out; the fallback adds a dependency and
a poll, and the Wi-Fi menu would still need NetworkManager.
