# One name at a planet's date line: ranges, rivers, landmass labels (2026-12-27, R1.5)

Branch `r1.5-dateline-names`, base `0025ffd60`. Labels only: land, rivers, towns and people are unchanged (section 4).

## 1. What was wrong

- `labels/range.rs::range_features` filled high ground without going over the east-west edges, so a range over the date
  line was two ranges with two names.
- `cartalith_hydrology::river_entities` cuts a river's chain at the seam into two entities, and each drew its own name.
- `cartalith_civ::civ_continents_with_styles` placed a landmass at the plain mean of its columns. For a landmass with
  columns at both edges that mean is often on the far side of the world.

## 2. What it does now (worlds that wrap only)

- **One mechanism.** The edits are settled by OG-11d's (`label_bridge/lake.rs`): the other date-line labels are noted as
  rows beside the lakes (`Joined`, `LabelBridge::river_joins`). No stored edit or lock is rewritten by the join.
- **No name is drawn anew**, so no other feature's name moves. A river takes its mouth piece's name
  (`name_style_bridge.rs::join_chains`, by `River::chain`). A range takes its larger side's (`share_range_names`).
- A range long enough only as a whole is found on its larger side and appended after all the others, so their
  uniqueness order stands.
- A landmass reaching both edges is centred on the mean of its cells turned into one piece (`seam_shift`,
  `date_line_centre`); if that is sea, on its own nearest cell. The column is never past the last one.
- Ranges and rivers are joined exactly when lakes are (`lakes_wrap`): a project saved before `joined_lakes` keeps its
  two names until the world is generated again or turned. A landmass's stored centre is kept on opening.

### Saved worlds and edits

Range and river label rows are derived and never saved. A landmass's `cx`/`cy` are saved (`entities/continents.json`).
User edits and locks are keyed `class|generated name|x|y`. When two halves become one:

- an edit made under one side's own name is still that side's (an alias to the shared key), and its typed name shows on
  the other side;
- an edit of a landmass label at its old place is found by the landmass's name;
- renaming one side renames both; Reset resets both;
- a lock under an old key survives the labelling run's pruning and is removed by unlocking the category.

One choice for the owner: the older-project gate (second bullet of section 2's last item) follows the lakes. Joining
ranges and rivers on older projects too is possible, since no name is drawn anew and edits are kept by alias.

## 3. Tests and checks

- New tests: 22, all in memory, and one ignored measurement. Made-up grids for a range over the line, at one edge, with a stub facing it, all round
  the world, on a region, meeting diagonally, joined through a third piece, long enough only as a whole, and a compact
  massif; for a landmass over the line, at the line, a horseshoe, all round, at one edge and on a region; a cut river's
  chain ids and names; the settling of edits (rename, reset, lock, save and reopen, older run, lake of the same name).
  `generated_planets_change_only_at_the_date_line` generates 8 planets of 512 x 256 and asserts that only what crosses
  the line differs from the same grids read as a region's.
- `tools/mutants.py`: 47 literal mutants of the new branches and constants, all red. Two survived the first run
  (`land_on_region`, `river_no_refile`), each closed by a sharper fixture and re-run alone. Equivalent, not listed: `seam_shift` turning the free column to the west edge
  (`gw - free`) instead of the east (`gw - 1 - free`) puts the body in one piece either way.
- `tools/dateline_probe.gd` (`run_probe.sh`), headless: the build at `0025ffd60` makes a planet with a river, a range
  and a landmass over the line, renames one side of each and saves; this build opens it (all three names kept, shown on
  both sides), regenerates keeping the edits (kept; the landmass label moves from x 222.75 to 219.50, on land), then a
  new planet: shared names, rename, undo and redo, save and reopen, reset. `tools/probe_mutants.py` kills the wiring
  only Godot reaches.

- `layering.rs`: the Godot-free ceilings of `label_bridge.rs` (+10), `label_bridge/lake.rs` (+400, two thirds of them
  tests) and `name_style_bridge.rs` (+59) are raised with reasons; the first full run failed on exactly these two checks.

Full suite on `7e4f51b36` (`tools/par_test.py`): 7 950 passed, 0 failed, 259 ignored, 92 binaries; doctests 1 passed.

## 4. Before and after

Twenty planets of 2048 x 1024 at the app's settings, seeds `k x 7919`, `k` 1..20 (`measure_names_at_the_date_line`).

| | Planets of 20 | Count | Before | After |
|---|---|---|---|---|
| River cut at the line (stream order 1 up) | 19 | 651 rivers, 1336 pieces | a name for each piece | one name |
| Range over the line, a label each side | 6 | 6 | two names | one name |
| Range found only as a whole | 0 | 0 | no name | one name |
| Landmass label moved | 11 | 13 labels, 7 of them on sea before | plain mean of columns | on its land: moved 184 to 17916 km, median 1858 km |

A river's name is drawn on the map only where the piece is long enough for a line label. Per planet: `planets.txt`.

Region maps: the range list, the river chains and names, and the landmass centres are those of before by construction
(`wrap`/`world` false) and by the region cases in the tests.

**Generated world unchanged** (GT-bench, `SNAP_REPS=1`, this tree): CPU region `terrain=3656d9253a701518 civ=0d494bae12c38067` (46 towns, 67 ways) and planet `terrain=a0e150a7df257a30 civ=009441c1bdcc4e8b` (49, 73), both equal to the record. That civ digest holds settlements and ways,
not landmass centres; `world_digest.rs` does hold `civ.continents`, so a planet with a landmass over the line moves
those lines and no other.

## 5. Not run, and left

- No windowed run, no device, no app build: label placement on screen was not looked at. A label that moves can change
  which neighbouring labels the culler keeps.
- GT-bench GPU, GT-world and the other gates were not run.
- A project saved before this keeps its stored landmass centre, and before `joined_lakes` its two range and river names,
  until the world is generated again or turned.
- A landmass that goes all round the world has no one-piece turn: it keeps the plain mean, or its nearest own cell.
- Province names at the line were not looked at.

## 6. Lines for the status files (not edited by this lane)

- `OUTSTANDING_WORK.md`: the rows "Mountain ranges and rivers get two names at the date line" and "A landmass's label
  over the date line stands at a plain mean of columns" are done (move to `archive/OUTSTANDING_DONE_LOG.md`).
- `OUTSTANDING_WORK.md`, owner question, if wanted: "Join range and river names on planets saved before `joined_lakes`
  too? No name is drawn anew and edits are kept; today they join on regeneration, as the lakes do."
- `STATUS.md`: "R1.5 date-line names (2026-12-27): ranges and rivers over a planet's date line have one name, and a
  landmass label over it stands on its land. Labels only. `docs/evidence/refactor-r1.5-dateline-names-2026-12-27/`."
