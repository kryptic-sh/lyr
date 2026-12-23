# Custom modules lack some of waybar's keys

2026-11-04

Not built, against `waybar-custom(5)`
([what does differ](../config.md#custom-modules)):

- **Markup styling.** Labels and tooltips draw plain text, so a script's Pango
  colour, weight and size are lost. It needs styled spans in `Content::Label`.
- **`expand`.** The zone layout has no module that takes the leftover space.
- **`image_path`, `image_name`, `icon_size`.** `Content::Label` carries no
  picture, and loading a file or a themed icon outside the tray is new.
- **`justify`** would do nothing to one-line labels.
- **`smooth_scrolling_threshold`.** Touchpad travel becomes steps per bar
  (`input::Pointer`) before the target is known.
- **`min_length`** pads with spaces, where GTK reserves `width-chars`, so the
  width is close to waybar's, not equal.

Open beside them:

- On Unix a script can outlive lyr: one that leaves its process group (`setsid`)
  or ignores `SIGTERM` survives the next run, and killing lyr orphans its
  scripts.
- On Windows each run finds the suspended shell's thread in a snapshot of every
  thread. std's `ChildExt::main_thread_handle` replaces that once it is stable.
- The hide and tooltip rules follow waybar's `custom.cpp` from memory; check
  them against it.

Unverified: the Unix side (`process_group`, `kill(1)`, `sh -c`) has run only in
CI's tests, and custom tooltips were not hovered on Windows. A custom module
named in two zones of one bar runs one script, shown in both.
