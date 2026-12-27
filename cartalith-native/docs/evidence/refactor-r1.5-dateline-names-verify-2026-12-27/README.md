# Independent check of the date-line name fix (2026-12-27)

Subject: branch `r1.5-dateline-names`, commits `34424ebee`, `7e4f51b36`, `d053ae09a`, base `0025ffd60`.
Method: two libraries (base and branch) run through the same headless Godot probes; a Python comparer with its own
flood fills. No product code was changed. No windowed run, device or app build.

## Verdict

PASS. Nothing found that blocks the merge. One point for the owner, two comment or test gaps.

## Findings

1. **Saves that already carry `joined_lakes` change names on open, before any regeneration.** The flag has been written
   since 2026-12-23 (`92b415a8e`, on the refactor branch, not on `origin/main`). A base-build planet save opened by the
   branch showed 20 label rows differing: the non-mouth piece of each river over the line, and one range side, took the
   joined name. Edits, locks, hidden state and colours stayed. A save without the flag showed exactly what the base
   showed until regenerated. This is what `SAVEFILE_COMPAT.md` now says; it is not "names stay until regenerated" for
   saves made on the branch between 2026-12-23 and 2026-12-26. If that rule is meant for them too, it needs a new flag.
2. **Doc comment split** in `crates/cartalith-civ/src/labels/follow.rs`: `seam_shift` was inserted inside
   `principal_axis`'s doc comment, so each function now documents the other's text (Ruling BK). Comment only.
3. **Three mutants survive** (re-run alone against whole crate libraries):
   - range join loses one diagonal (`range.rs`, `y.saturating_sub(1)..=` to `y..=`): no test has the east side higher.
     The code is right (`tools/range_edges_test.rs`).
   - the landmass snap's own-cell test floors instead of rounding: untested.
   - an alias claim's `same_spot` set false (`lake.rs`): no observable difference found.

## Checks

| # | check | result |
|---|---|---|
| 1 | 10 region maps: rivers, towns, continents, every label row, line, range line and label-manager hash | identical to base |
| 1 | planets: height field, towns, river geometry, landmass values other than the centre | identical; label differences only on crossing rivers, ranges over the line, landmasses; order unchanged |
| 2 | 10 planets (seeds 101, 2024, 31337, 4242, 555, 8675309, 12, 99991, 271828, 161803; 512x256, 40075 km) | pieces of one traced river: one name; no name on two rivers |
| 2 | same planets | one name per massif, none shared; landmass label on its own land |
| 2 | made-up fields: top and bottom rows, a ring round the world, ends two rows apart, east side higher | behave |
| 3 | the map overlay's own stretch cutter and name placement over every river | no segment or glyph step across the map (worst segment 1.5 % of width) |
| 4 | halves renamed differently; one half renamed and the other resized; one hidden; range colour and rename; landmass rename; locks; open, save, regenerate, reopen, regenerate first, unlock | all held. Halves renamed differently each keep their own name; a one-half rename shows on both |
| 5 | base save without `joined_lakes`, opened and regenerated | unchanged until regenerated; no edit lost |
| 6 | `layering.rs` ceilings +10, +400, +59 | justified: the lake file holds its tests (about +286 of the +400); moving them would need a ceiling of its own. No second mechanism beside the lake one |
| 7 | GT-bench CPU `3656d9253a701518`/`0d494bae12c38067`, GPU `92263429a11864e6`/`28e238d7b30d1603`, planet `a0e150a7df257a30`/`009441c1bdcc4e8b`; GT-world 1918 of 1918 lines; GT-info `6744e633f182a2f8`; GT-export `5b3b227ee250afb5`; GT-lod `4207cf25c14503fc`; GT-save io route | all equal the record |
| 8 | 8 of the builder's mutants | all red |
| 8 | own: join only two sides; older-project gate using `world` (probe) | red |
| 8 | own: unlock leaving old locks (probe) | red |

The only other labels whose culling changed are the moved ones (landmasses, a renamed range side). No planet had a
range long enough only as a whole; the made-up fields cover that. `compare.txt` has the comparer's per-world counts.

`export` shares the overlay's drawing code (read, not run). The river-chain check used a build that also returned
`chain` from `get_rivers` (removed afterwards); `chain` itself is covered by the builder's unit test and mutant.

## Not run

Windowed rendering and export images, GT-save app route, device, app build, the full test suite (already run on the
committed code).

## Tools (`tools/`)

`dump.gd` and `compare.py` (items 1 to 3), `edits.gd` and `mkold.py` (4, 5), `chains.gd` (2), `mutate.py` (8),
`range_edges_test.rs` (appended to `range.rs` for one run, then removed), `run2.sh`, `batch.sh` (`rest.sh`, `run3.sh` for what was left). Paths are the
verifier's scratch root `C:/cw/dlv`.
