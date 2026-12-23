# The join `r1.5-merge8`: the date line and the largest sea on, with the new map look

2026-12-23. `claude/codebase-refactor` (`5bb023563`) + `r1.5-seam-on-verify` (`18fce2a5a`) + `r1.5-look` (`0130a0a35`) + `r1.5-window-margin-verify` (`4516e5883`). Not pushed. The content of the look is checked elsewhere; this is the join only.

- **One conflict:** two line pins of `layering.rs`, `export_raster.rs` 2 602 and `export_session.rs` 2 128, both sides kept. No call broke; the whole workspace compiles, all targets; layering 13 of 13.
- **The lanes do not touch each other:** with the two switches forced off the joined tree gives the look's own three values; no tile of `region800` moves by the switches.

- **The window margins** came after the gates below: no conflict, one comment in `lib.rs` is all its Rust, so no value can move. The shell's files are to the byte those its check ran on. Layering run again: 13 of 13.
- **Not run yet:** the full suite and clippy.

## Reference values of the joined tree

Quick release build (the digests do not depend on the profile). **Bold: moved** against the go-live of SW-1.

| Gate | Value | Moved by |
|---|---|---|
| GT-bench CPU | `terrain=0ea1661af214cc3c civ=6d83c248aadf3130`, 45 towns, 65 ways | |
| GT-bench GPU (this PC's graphics card) | `terrain=2a03108bf9bb0eef civ=e5c247c04553aad8`, 44 towns, 59 ways | |
| **GT-bench planet** | `terrain=68d03a925841ffea civ=e6e8aba29fe95e0a`, 52 towns, 76 ways | the date line |
| **GT-lod** | **`259b8aedebdbbf44`** (new: neither lane alone has it) | both: the look all 144 tiles, the date line the 72 of `world40k` |
| **GT-export** | `f2b53354744fe1e3`, 12 artifacts | the look only |
| **GT-info** | `dd24cce54575b57a`, 96 tiles | the look only |
| GT-world | 1 897 lines, equal to `refactor-r1.5-seam-on-2026-12-23/world_lines.txt` line for line | |
| GT-coast | 90 digests, equal to `refactor-r1.5-seam-on-2026-12-23/coast_digests.txt` | |
| GT-save, GT-switch, GT-base, GT-trace | not run on this tree: as `refactor-r1.5-seam-on-2026-12-23/README.md` | |

## Seen while joining

`render::coast_distance` stops at the date line, by its own comment because "a one-cell seam in the bands is imperceptible". That was said of the wave lines. The new pale coast edge reads it too, and since today the land goes on over the line, so on a planet
the edge of a coast on the other side of the line is missing. Small (at most 80 km, four cells); not measured.
