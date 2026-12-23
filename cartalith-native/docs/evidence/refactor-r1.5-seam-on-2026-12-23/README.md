# LC-32, OG-11b and OG-11c switched on: a planet's land fits at the date line, one open sea

2026-12-23, branch `r1.5-seam-on`: `r1.5-merge7` (`59212d4c5`) with `r1.5-og11bc-verify` (`c9bcacb14`) merged in. Not pushed. `gen.seam_fit` and `gen.largest_sea_open` are **on in the app**, for saved worlds too at their next regenerate (Ruling LC items 32, 43 and 44).
C-8's two switches stay off.

- **No regional map moved** in any record: every region value is SW-1's to the bit.
- **Every planet moves**, as shown on the sheets the owner said yes to.
- **With both forced off, the same binary gives SW-1's records**, so nothing but these two moved anything. `largest_sea_open` alone moves nothing that is recorded.
- **The one region known to move:** seed 105887, 400 km, 90 % land (`WorldStructureParams::continentality` 0.9), 1 024 cells wide: 8 to 10 cells. No record holds it; `an_old_save_regenerates_with_the_fixes` now does.

## 1. The commits

| | |
|---|---|
| The merge | `layering.rs`: `lod_worker.rs` is 3 915. **One break git did not see:** a test SW-1 brought calls `breach_belt_valleys` without the date line argument (`orogen.rs`); given `false` |
| Tests first | `open_sea::tests`: a planet's sea at the south pole alone, a region's at the right side alone, both reaching the edge later than they begin. `seam_tests`: the place half a cell west of the date line, where the volcano's foot is the first column. **Both surviving mutants are red now** (a sea judged by its first cell; `owner_near` clamped at the last column) |
| README of OG-11b/c | findings 1 to 3 of the check |
| The switch-on | the check's table, point by point; plus the GF-0 harness, which keeps both off as it does SW-1's three (its replay knows neither) |

`an_old_save_regenerates_with_the_fixes` holds `gen.seam_fit` on a planet of 256 cells and `gen.largest_sea_open` on the region above. Mutants of the switch-on: `mutants.txt`.

## 2. Reference values of this tree

Moved against `refactor-r1.5-sw1-2026-12-23/merge/README.md` in **bold**.

| Gate | Value |
|---|---|
| GT-bench CPU | `terrain=0ea1661af214cc3c civ=6d83c248aadf3130`, 45 towns, 65 ways |
| GT-bench GPU (this PC's graphics card) | `terrain=2a03108bf9bb0eef civ=e5c247c04553aad8`, 44 towns, 59 ways |
| **GT-bench planet** (`SNAP_WORLD=1`) | **`terrain=68d03a925841ffea civ=e6e8aba29fe95e0a`, 52 towns, 76 ways** (was `05b8618c45fe2276`, `7060ab11ee846eaa`, 56, 90) |
| **GT-lod** | **`789f90a3ddc75d5d`** (was `506cbceb63a218e0`): the 72 tiles of `world40k`; the 72 of `region800` are the same. The check's list did not have this one |
| GT-export | `77b9b4d63b082ad4`, 12 artifacts |
| GT-info | `03089b1bc6c1e6ff`, 96 tiles |
| **GT-world** | `world_lines.txt` here, 1 897 lines, 271 a route. The world is a region: only the seven `params.seam_fit` lines changed, and seven `params.largest_sea_open` are new |
| **GT-coast** | `coast_digests.txt` here, 90 digests: the 60 of the regions equal, the 30 of `world40k` moved |
| **GT-switch** | R0's four dumps plus the five keys of `R15_FIXES` (on in the app, off in the engine; rows and hidden list too) and `rebound_lifts_beds`, `civ.rock_column` (off in both, no row) |
| **GT-save** | the io records as they are; the three app records: `params.json` 60 bytes longer, the two keys, nothing else |
| **GT-base** | `AT_CURRENT` and `G1_0`: the 10 rows of 40 075 km (relations, belief, urban, manpower; roster and governments on none); no 800 km row. The `ea0` lines: standing 145 / 10 / 135, 118 with E over 1, 12 at the cap, industrial 252 / 0 / 38, six hashes; **still 290 of 290 ordered, every ruled bar holds** (`ea0.txt`) |
| GT-trace | `stage_reference.txt`, `stage_reference_causal.txt` as they are |
| Parameters | 205 rows |

## 3. Gates

On the switch-on commit (`gates.txt`), and the release binary of the same tree (`runs_log.txt`, arm `on` at the end):

| Gate | Result |
|---|---|
| Tests, 0 failed | hydrology 94, terrain 641, engine 434 (JS goldens, layering, stage graph), civ 1 617, knowledge 100 (its fixtures as they are), `cartalith-godot` 2 553 |
| Stage graph with trace; stage references, both orders | 15; 13 |
| GT-base on the new pins | 7 and 5 passed. With both off, and with `largest_sea_open` alone, on the old pins: 7 and 5 |
| GT-save | io route 4 passed; app route: the probe's own PASS, then 5 of 5 on the new records |
| GT-switch | as section 2 says, no other line |
| Clippy, capped | 984 warnings against SW-1's 986, no error |
| Mutants | 8 of the switch-on (one only after a line was added to its test, in the last commit), 2 of the new tests: all red |

## 4. For the documents pass

`DECISIONS.md` §7p, `GENERATION_PARAMETERS.md` and `SAVEFILE_COMPAT.md` are done in the switch-on commit. Lines owed:

- **`REFACTOR_PLAN.md`,** LC-32: "built, checked, **on** since 2026-12-23 (`refactor-r1.5-seam-on-2026-12-23/`)"; OG-11b and OG-11c the same. GT-lod's row: `789f90a3ddc75d5d` (it already changed with SW-1, to `506cbceb63a218e0`; the row still names the dome cap's value). GT-switch's row: five keys, `true` in the app.
  §3's "wrapped app worlds change at OG-11b and OG-11c": they are in `seam_fit`, one switch.
- **`STATUS.md`:** "**LC-32, OG-11b, OG-11c**: on a planet the land, the rivers and the volcanoes fit at the date line, and the largest sea counts as sea wherever it lies; on in the app, for saved worlds at their next regenerate. Regions unchanged but for a rare inland sea."
  Take the three out of "Open" (block D) and out of "Not built".
- **`OUTSTANDING_WORK.md`:** remove LC-32, OG-11b and OG-11c from R1.5 D. New small lines: *a flood basalt, a lava flow, a lava bench and a maar's kept lake still end at the date line (the basalt needs a field in the volcano table)*; *`gf0_bars` cannot be run on the shipped order (SW-1's finding), nor with these two*.

## 5. Not run

The full suite (the merge does that), GT-frame (its frames show the old worlds since SW-1), GT-func, a window, a device, the timing, any look at a picture. `r1.5-merge7`'s mends of `C:/cw/t8`, if any, are not in here.

Files: `runs_log.txt`, `gates.txt`, `mutants.txt`, `world_lines.txt`, `coast_digests.txt`, `ea0.txt`; `tools/`: `wire.py` (the measuring binary, both switches by environment), `arms.sh`, `rec.py`, `app_save.sh`, `gates.sh`, `mutants.py`.
