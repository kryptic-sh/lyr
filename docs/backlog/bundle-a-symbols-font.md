# Bundle a symbols font for the default icons?

2026-11-02

The defaults draw their icons with Hack Nerd Font Propo. Without it lyr falls
back to a monospace font, logs that, and every icon is an empty box (seen on
Windows, 2026-11-02, before the Scoop manifest depended on
`nerd-fonts/Hack-NF-Propo`). The Homebrew formula cannot depend on the
`font-hack-nerd-font` cask, the `brew-tap` action has no input for `caveats`,
and crates.io and the release archives install nothing. The AUR package's
missing dependency is ordinary work ([small bugs](small-platform-bugs.md)).

- Bundle a symbols-only Nerd Font as a last fallback: icons draw everywhere
  without an install, at a few MB of binary.
- Leave the install to the packages and the user, as README.md says.

Recommendation (not an answer): leave it to the install; `fonts::load` already
falls back and logs the missing family, and the Scoop manifest depends on the
font.
