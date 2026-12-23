# Map the bar's font instead of reading it?

2026-10-29

The regular face sits in the heap, 2.8 MB for Hack Nerd Font Propo. crcbl 0.13.0
added `FontData: From<Arc<dyn AsRef<[u8]> + Send + Sync>>`, which shares the
caller's bytes with the shaper, so it could be a mapped file.

- Map it: a new crate (`memmap2`) or an `unsafe` mmap, and a file truncated
  under the map faults.
- Keep reading the file.

Recommendation (not an answer): keep reading it; 2.8 MB does not pay for a
mapping that can fault when the font file changes under it.
