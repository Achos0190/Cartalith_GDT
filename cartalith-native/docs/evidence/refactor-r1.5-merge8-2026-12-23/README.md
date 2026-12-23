# The join `r1.5-merge8`: the date line and the largest sea on, with the new map look

2026-12-23. `claude/codebase-refactor` (`5bb023563`) + `r1.5-seam-on-verify` (`18fce2a5a`) + `r1.5-look` (`0130a0a35`) + `r1.5-window-margin-verify` (`4516e5883`). Not pushed. The content of the look is checked elsewhere; this is the join only.

- **One conflict:** two line pins of `layering.rs`, `export_raster.rs` 2 602 and `export_session.rs` 2 128, both sides kept. No call broke; the whole workspace compiles, all targets; layering 13 of 13.
- **The lanes do not touch each other:** with the two switches forced off the joined tree gives the look's own three values; no tile of `region800` moves by the switches.

- **The window margins** came after the gates below: no conflict, one comment in `lib.rs` is all its Rust, so no value can move. The shell's files are to the byte those its check ran on. Layering run again: 13 of 13.
- **Full suite and the other gates, on `212c0a06c`: green.** Below, "The go-live gates".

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
| GT-save, GT-switch, GT-base, GT-trace | the records of `refactor-r1.5-seam-on-2026-12-23/README.md` hold as they are | |

## Seen while joining

`render::coast_distance` stops at the date line, by its own comment because "a one-cell seam in the bands is imperceptible". That was said of the wave lines. The new pale coast edge reads it too, and since today the land goes on over the line, so on a planet
the edge of a coast on the other side of the line is missing. Small (at most 80 km, four cells); its own row (the look's checker: 3 of 1 024 rows of one planet could show it).

## The go-live gates

`gates.txt`, on `212c0a06c`:

| Gate | Result |
|---|---|
| Full workspace suite, once | **7 851 passed, 0 failed**, 258 ignored, 90 binaries, doctests 1 / 0 / 2 |
| GT-save | io and app route: the probe's PASS, then 5 of 5 against the committed records |
| GT-base | 12 of 12 on the committed pins, every ruled bar |
| GT-switch | R0's four dumps plus the five fixes (on in the app, off in the engine) and C-8's two (off in both, no row); no other line |
| GT-trace | stage graph with trace 15 of 15; `stage_reference`, both orders, 13 of 13 |
| Clippy, workspace, all targets | exit 0, 986 warnings, as SW-1's record; **none on a line this join changes** |

**Windowed on the desktop** (1600 by 900, a project copy, the debug library of this tree, scratch settings; no script error on import or in any run; `logs/`):

| Run | Result |
|---|---|
| `_m8w_probe`, leg `walk`: New world by its own form, 2 048 cells, look round, save, open, Generate, Generate with a higher sea | 17 of 17: the five fixes are on; opened and generated again, land and towns are the same to the bit; nothing waits |
| the same, leg `planet`: a whole world of 512 cells, saved, opened, generated again | 7 of 7: the land steps no more at the date line than at the steepest column; the same land and towns |
| `_closebutton_probe`, leg `save`: the title bar's x, "Save and exit" | 10 of 10, the x ended the app, exit code 0 |
| `_closebutton_probe`, leg `world`: the x over every window | passed, exit code 0 |

The planet's first run failed by my own fault: the probe gave the "whole world" setting a number instead of yes or no and so made a region. The log is of the second.
The frames were not looked at. Tablet, phone, a device and the release build were not run.
