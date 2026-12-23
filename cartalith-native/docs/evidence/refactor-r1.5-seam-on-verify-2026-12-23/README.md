# Short check of the switch-on of `gen.seam_fit` and `gen.largest_sea_open`

2026-12-23, branch `r1.5-seam-on-verify` on `r1.5-seam-on` (`618320442`). I built none of it; no source file is changed here. Quick release build, CPU.

**MERGE.** My own table (`refactor-r1.5-og11bc-verify-2026-12-23`, section 8) is done in full, and every record moved only where it had to.

| Point | Result |
|---|---|
| The list | Complete: defaults, two hidden rows, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES`, not in `LOADS_WHEN_ABSENT`, off in the engine, 205 rows, neutral lines, `KEYS_SINCE_THE_FIXTURE`, pins, the three documents, the fields' comments |
| Regions | Equal SW-1's to the bit: GT-bench, the 72 tiles of `region800`, the 60 region rows of GT-coast, all of SW-1's 1 862 GT-world lines, the 800 km rows of GT-base |
| Planets | Moved, as they had to: GT-bench planet, 72 of 72 tiles of `world40k`, 30 of 30 coast rows, 10 of 20 rows of `AT_CURRENT` and of `G1_0`. **All 40 of those new pins equal the values of my own earlier trial, made before this branch was** |
| Nothing else moved them | With both forced off my binary gives SW-1's three values (`gates.txt`) |
| **GT-lod** | `789f90a3ddc75d5d`, mine as well. The builder is right: my list had left it out |
| **An old project** (`old.txt`) | Four planets and three regions made with both off, saved and opened through the real writer and reader: land, seven other fields and the volcano table the same to the bit; both switches on after opening; regenerated equal to a new world of the same settings. Planets get new land, regions none |
| My two test gaps | Closed: a sea that reaches an edge later than it begins (south pole, right side), and `owner_near` half a cell west of the line |

**One finding, text only.** The README, the comment of `largest_sea_open` and the test call seed 105887 "the one region known to move", "one of 40 in the check". The list is the OG-11 builder's, not mine, and it has three: 105887 (400 km), 113794 and 145422 (800 km),
of 24 regions with 90 % land; 113794 also at 85 %. Nothing depends on it.

**Not run here:** GT-save's app route, GT-switch, the graphics card, the `ea0` lines (the builder's runs stand), a window, a device.
