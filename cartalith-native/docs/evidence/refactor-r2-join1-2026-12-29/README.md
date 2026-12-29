# T3-b and T2-d joined onto the working branch after RR-5 (2026-12-29)

Branch `r2-join1` from `1a72dfa8b` (RR-5 in), worktree `C:/cw/fx08c`. Two checked moves, `r2-t3b` (`1307f4460`) and `r2-t2d` (`8ccb6fbb7`), both cut from `9cee3fd61`, before RR-5 took
34 switches out of the same files. No world, saved byte or picture moved.

| Commit | What |
|---|---|
| `f94e193f6` | Merge of T3-b |
| `66364c74c` | Merge of T2-d |
| `5cfe9ac31` | The two tests T2-d's check found lost |
| `1cf791142` | The sentences both moves left stale; the old test gaps of both checks in `OUTSTANDING_WORK.md` |
| `b60eb9be8` | `#[inline]` on six functions of `cartalith_render::sample`, for the debug build |
| `4c78fbb62` | `tools/frame_gate.py` reads a run root called `frames` as a run root |
| `d449ef669` | Seven layering ceilings follow what RR-5 took away |
| `1544f7300`, `e3490b045` | The lint list, and the `par` and `gold` records, written anew from the joined tree |
| the last | This page, the speed in `STATUS.md` |

## How each conflict in code was settled

- **T3-b.** RR-5 changed no file T3-b moved, so every line of its change went in once (each compared by script). By hand: `layering.rs`, both reductions counted again (`lib.rs` 6 927), `names.list` (both blocks), the
  backlog's lines.
- **T2-d.** Git's text merge was **not** taken for the two files that matter. It gave a `pipeline.rs` with three reads of switches RR-5 had removed (`opts.crater_keep_out` twice, `opts.rock_column` once) and the `opts`
  argument of `hamlet_ground`, because the moved text is new to git. T2-d's own scripts were run again on the joined tree instead, step by step, and their `pipeline.rs` and `lib.rs` taken.
- `cartalith-engine/src/lib.rs` (the docs and fields of `rock_column` and `crater_keep_out`) and `tests/params_mapping.rs` (`an_old_save_regenerates_with_the_fixes`): RR-5's side, they stay out. `layering.rs`: `lib.rs` 3 831 = 6 927 - 3 096.

## Proof that RR-5's changes stand in the moved code

- **The replay, before against after** (`move_check commits`, T2-d's four lists unedited): green on all four steps, the driver among them. What stands in `cartalith_civ::pipeline` is, item by item, the working branch's text after RR-5.
  `pipeline.rs` and `mil_world.rs` in the merge have the replay's hash.
- **A second count, without that tool:** 2 408 code lines left cartalith-godot, 2 396 came to cartalith-civ; the difference is `use` and `mod` lines, closing braces and the pins of one test.
- **No removed name is back:** the 34 keys and their fields, searched over all crates and the Godot project against `1a72dfa8b`: one line reads otherwise, `crate::civ_lithology(.., rock_column)`, a local value whose path word changed.
  `R15_FIXES`, `settle_fixes`, `tail_reference` and `opts.rock_column` stand nowhere.

## What the two checks found, mended

- **The wrapper `compute_civilisation`** is held against the pass itself on a world with a forced lake and a faction culture (`the_wrapper_hands_on_the_forced_lakes_and_the_cultures`).
- **`the_shell_reads_the_worlds_own_record_of_its_sea_floor`** reads `cartalith-civ/src/pipeline.rs` too.
- **Mutants**, each red in that test alone: the wrapper drops the forced lakes; it drops the cultures; `coarse_ocean_wind_fields` reads `p.sea_floor_earth`.
- **`frame_gate.py`** knows the frames folder by its form. The new self-test case is red with the old pattern; 105 432 lines of the three recorded sets of logs normalise as before; 101 self-tests pass.
- **`#[inline]`** on `temp_color`, `rain_px`, `bil_c`, `push`, `sample_cell`, `slope_at`. The debug figures were T3-b's check's; they were not measured again here.

## Gates, on the joined tree

| Gate | Result |
|---|---|
| names, layer, deny, has, switch, save | green |
| lod, info, export, world, bench, bench-planet, base, trace, coast, android, surface (`--parent 1a72dfa8b`, both steps' lists) | green, every value the working branch's |
| save-app, func (windowed) | green |
| lint | the list written anew: 974 findings for 983. The nine are T3-b's second copies; none is new |
| par, gold (the full suite, twice, on `1544f7300`; only records and pages changed after it) | 7 383 passed, 0 failed, 226 ignored, 64 programs; both records written anew |

**GT-frame**, eight cells against `C:/cw/rr_ref/gui2`: factionhub (desktop, tablet, phone), exportdialog, vault, newproj and lmglyph (desktop) pass. vault has no picture and newproj none that two
runs share (RR-5's own two runs differ as much), so those two answer by their check lines; lmglyph's pixels are for information only.
`regenflow` desktop is red, as expected, and only for its saves: ten saves, each other in `params.json` alone, by the 34 removed keys and nothing else (member by member, key by key).
Its 583 check lines are the record's, and its 12 pictures equal RR-5's own run to the pixel.
`par` and `gold` were red by their count alone until written anew: the working branch's 7 397, less 12 tests of
`river_realism` and 3 of `river_straight` that ran twice before T3-b, plus the one new test. By name nothing else comes or goes.

## Speed of the map tiles, release

GT-lod's 30 views, eight rounds of five repetitions by turns, nobody else compiling or running a window (`tile_times.txt`). Parent `1a72dfa8b`, a byte copy of its program, the joined tree. One digest throughout, the record's.

| | joined tree | copy |
|---|---|---|
| median of the 30 views | **+1.3 %** (-0.6 to +2.7 %) | 0.0 % (-1.4 to +1.4 %) |
| views slower | 28 of 30 | 8 of 30 |
| all views together | +1.1 %, slower in 7 of 8 rounds | -0.1 %, slower in 4 of 8 |

So the small loss T3-b's check read (+1.7 % and +2.1 %) is still there: about 0.1 ms on a tile of 5 to 23 ms. The six `#[inline]` hints did not take it away. The views' times are printed to 0.1 ms, so one view's per cent is coarse.
Nothing was tuned for it.

## Not run

The other 32 cells of GT-frame, `bench-gpu`, `time`, any device; the debug speed of the info tiles after the `#[inline]` hints.
