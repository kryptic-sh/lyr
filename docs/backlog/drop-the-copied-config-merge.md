# `lyr-config` copies hjkl-config's table merge

2026-10-18

`lyr-config`'s `merge` repeats `hjkl_config`'s `deep_merge`, which is not
exported (checked in 0.46.0 and 0.47.0; the copy's doc comment still says
0.42.2). lyr needs it to layer the platform tables between files. If hjkl
exports it, drop the copy.
