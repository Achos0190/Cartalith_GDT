# R1.5 FX-08b: Generate keeps the user's work, in the shell; and the last faults of its engine side (2026-12-22)

Branch `r1.5-fx08b` from `r1.5-userdata-verify` (`de595757`), with `claude/codebase-refactor` merged in without a conflict. Worktree
`C:/cw/fx08`, `CARGO_TARGET_DIR=C:/cw/fx08-target`. Not pushed. Answers `../refactor-r1.5-userdata-verify-2026-12-22/README.md`,
`../refactor-r1.5-fx08a-fix-2026-12-22/README.md` ("What FX-08b must show") and Ruling LC items 3, 10, 12, 19, 22, 26, 27.

## A. The three faults

| # | Fault | Now | Case (red before) |
|---|---|---|---|
| 1 | a note on a label or a map icon lost it at "Center landmasses" | filed again under the mark's new number, all at once: a mark can land where another stood. Map pictures, timeline choices and imported events that name one follow too | `turnnotes` |
| 2 | the world's own name styles were not saved while the settlement layer is held | `entities/name_styles.json` is written for a held layer, and its `names_tracked` is read back into it. That second half was not in the verifier's fix: without it "Rename all" still knew no name | `turnstyles` |
| 3 | after the button the map was drawn from old water and shading | the turned world has a new `world_epoch`; live tiles, a reopened project's stored tiles and the baked ones are dropped | `turndrawn` |

The three cases had 26 failed checks before the fixes. They also hold what no test held: a conflict's anchor, a border stroke that is not
committed, a running measurement. New with 3: **a finalized world is not turned**, because that would delete the tiles it was finalized for.

## B. What the user reads

**Generate, same seed and size.** Nothing is asked when nothing is lost, also not on a sculpted world. Otherwise:

> **Regenerate this world?** Your own work is kept and put back. This cannot be made again: *Erode (droplet), 2 times · Carve fjords, once.*
> Save the project first if you want to keep a copy. [Cancel] [Regenerate]

An older project adds: "This project was saved before the app recorded what you remove: roads, sea lanes, borders, factions or whole
settlement layers you removed will come back; what you remove from now on stays removed." and "This project was saved before the app
recorded painted borders, so any you painted are computed afresh."

**Generate, but another seed, size or type:**

> **Regenerate this world?** The seed is different, so this is another world. This is lost if you go on: *3 labels · 1 saved journey · 13
> settlements you changed · …* Save the project first if you want to keep a copy. [Cancel] [Generate without my work]

On a sculpted world Generate is then also locked, as before; the box under it now reads "I understand my sculpting is lost", and the
explanation: "Generate is locked: with the seed, size or type set now it makes a different world, and your sculpting would be lost. Put
them back as they were to keep it, or tick … The next sculpt stamp locks it again."

**After a run** that left something new without a place, the list opens by itself, and the status line says "3 settlements wait, 1 journey
to check: see the Waiting list under WORLD ▸ Generate". Later it is under WORLD ▸ Generate and CIVIL ▸ Settlements ▸ Recompute, as a button
with the number; after opening a project too, and the open says so.

> **Waiting list.** These settlements are kept, but this world has no place for them. *Town 5. This world has no settlement there; its edits
> are kept and come back if one does.* [Put it on the map] … These journeys were checked against the new ground. *My journey. The ground under
> it changed, so its route was laid again between its two ends.* … This is kept too, but no longer fits this world. … [Close]

A press that cannot be done says so in that row: "Not possible: the ground where Town 1 stood is water in this world." One that works:
"The settlement is back on the map. Roads and borders follow with CIVIL ▸ Settlements ▸ Recompute civilisation."

**A run that fails:**

> **The world could not be made.** Something went wrong, so the map is empty. Your work is safe, but only while Cartalith stays open.
> Generate again to get everything back. Later: press Generate world. Do not change the seed or the size first. [Not now] [Generate again]

Until then closing the app, opening a project, making a new world and importing a heightmap ask first: "Your work on the last world is
waiting to be put back and cannot be saved yet. It is lost if you go on. *Exit the app?* Generate again brings it back; then you can save it."
[Cancel] [Discard and exit | Lose it and open | …] [Generate again]. Anything but `true` from `regenerate_sized` is a failure, and the engine is
asked as well whether data waits, because a run that died once answered `true`.

**Center landmasses:**

> Turns the map so that its edge runs through open sea. Everything you placed, drew or painted moves with the land. *Settlements, roads and
> borders leave the map. They come back as you left them when you regenerate the world. · What you did before can no longer be undone.* (· *2
> baked map tiles are deleted, because the land in them moves.*) [Cancel] [Center the map]
>
> **The map is centered.** Your settlements, roads and borders come back when you regenerate the world. (This could not move along whole: …)
> [Later] [Regenerate now]

**A save without a usable height:** "could not open no_height.ctl — the height map is damaged beyond repair: no cell holds a usable height".
Any other refused file shows the engine's reason in the same place.

**A world opened without its rasters** (`substrate.rs`, `erode_bridge.rs` and four notes in the shell): "… regenerate the world, then save it
again, to use this. Your labels, icons and other work are kept; a settlement that no longer fits waits in a list, and you can put it back." A
legacy .zip: "… Regenerating makes it available and keeps them, but the land is made again by this app's rules and can look different."

Words and cards: `shell/regenerate_cards.gd`. The engine calls: `engine_bridge.gd`, each behind `_has`. Deleted: `_authored_inventory`.

## Found on the way, and fixed

- **An opened project was regenerated at another width.** Opening one set the form's seed and grid but not its width (nor villages,
  metropolis, recovery), so a project of 612.5 km was made at the form's width. The plan would have refused it as another world.
- **The shell threw its own part away at every regenerate:** saved measurements and bookmarks (both are in the project file), the
  planner's journeys, an unfinished road or route. Kept now, also over a failed run. A bookmark follows its settlement by id; while that is
  off the map, it holds minus the id. At "Center landmasses" saved measurements and unfinished lines turn with the land.
- `app.gd::_run_pipeline` regenerated without asking. It now goes the same way as every other route; nothing in the shell calls it.

## Pictures for the owner

Desktop left, phone right: `1_before_a_regenerate.png`, `2_waiting_list.png`, `4_center_landmasses.png`; also `3_after_a_failed_run.png` and
`5_another_seed.png`. Judged by script: the probe checks that every text lies inside its card and the card on the screen, `tools/judge.py`
that every text stands out from its ground (at least 3 : 1 as drawn). They were not looked at.

## Checks

The code the engine gates cover did not change after them. After the last gate the shell changed in one place (the count under
"GT-frame"); that was checked again by itself. The windowed flow runs are from before two small fixes: that count, and a bookmark that
lost its town when "Center landmasses" had nothing to turn. After the bookmark fix `center` ran again on the three forms and `waiting` on
desktop, after the count both on phone, without a window: 75, 40, 40 and 89 checks, none failed.

| Check | Result |
|---|---|
| The flow, `_regenflow_probe.gd`, windowed, real clicks and taps | desktop 182, tablet 211, phone 211 checks, none failed; for the pictures 112 and 112 |
| Cases, `_regenkeep_cases_probe.gd` | 25 cases, 410 checks, none failed; keep gate 6 passed |
| Parse check, 21 files and `shell/app.gd` | clean |
| GT-has, GT-func | the expected set; the 4 lines the verifier had, nothing else |
| GT-save | io 4 and app 1 passed |
| Damaged saves, forced lakes | passed; 15 of 15 |
| `newworld_sync` | desktop, tablet and phone passed |
| GT-world | 420 lines, `cfc29afb...`, the C-2 preparation's record |
| `cartalith-vault`, `-godot`, `-llm` (GT-layer among them) | 3167 passed, 0 failed, 201 ignored |
| clippy | nothing on a line of this lane; against R0 5 new and 9 gone, all from before |
| Ruling JR's lock, `tools/jr_lock_drive.gd`, adapted | desktop 64, tablet 64, phone 60 checks, none failed |
| GT-frame, against this lane's base shell on the same library | below |

**GT-frame.** `declutter` desktop and phone and `factionhub` desktop: passed. `factionhub` phone: 11 frames differed outside the mask. Ten of them
differ in the same 5 to 13 pixels between two runs of the base itself. The eleventh was this lane's: the count beside a phone
category counted the hidden button, 3 instead of 2. Hidden, it is left out now (`DccWidgets.UNCOUNTED_META`). Run again: no step outside the mask is
larger than 1 of 255, which is also what two runs of the base give. The gate allows none, so it still prints FAIL, on the base against itself too.

**Neighbours' probes**, run because this lane could have turned them red: `_gf8rock`, `_jprestore`, `_measurestore` and `_sp2journey` pass (three of
them adapted to what is true now). `_projpath` (17 lines), `_backnav` (3), `_pc10modules` (1) and `_legacyimport` (1) are red with the same lines on
the base shell. The last one prints a script error there too: `map_overlay.gd::_attach_route_ends`, index 4 out of bounds, on an imported legacy
.zip; not looked into. `_llmparams` is red with the same 28 lines there: its assistant cards never apply, so **the assistant's "Apply and regenerate" was not
walked through the new question**; it calls the same `_regenerate_live`.

**Mutants.** Shell 25 of 25 killed (`logs/mutants_shell.txt`; two survived at first, and the probe now holds them), engine 11 of 11
(`logs/mutants_engine.txt`), the verifier's three survivors among them. Controls green first.

Not run: the full suite (the verifier's), GT-coast, GT-bench and GT-switch (nothing generated changed: GT-world), a device.

## Exact text for `SAVEFILE_COMPAT.md`

- **§8.3**, replace "A tree project is told to regenerate and save again, and that a regenerate places the settlements afresh and keeps no
  labels or icons. A flat legacy archive (§15) is **not** told to regenerate: that would discard the settlements, labels and icons Ruling AU
  imported, and no path carries them across one. It is told what is unavailable and why." by: "A tree project is told to regenerate and save
  again, and that its labels, icons and other work are kept (FX-08, 2026-12-22: a regenerate of the open world keeps the user's data). A flat
  legacy archive (§15) is told what is unavailable and why, and that a regenerate keeps its settlements, labels and icons but makes the land
  again by this implementation's rules, which are not the browser app's."
- **§9.1**, add to the document's own members: "Since 2026-12-22 (FX-08) this implementation also writes the following, each **left out when
  empty** and absent in every older archive; a reader MUST NOT take an absent one for 'nothing was generated' or 'nothing was removed'.
  `generated` `{places, factions, set?, faction_set?}`: the places as the generator made them (rows as in `settlements`), each faction's seeded
  `[culture, ag_tech]`, and the fields the user set (`id -> ["name", …]`, `id -> [culture, ag_tech]` as booleans). `parked`: the places a regenerate
  found no room for, `{id, generated?, place?, reason, set?, placed?}`; `generated` absent is a place the user put down, `place` absent one the
  user deleted. `placed`: what the generator had made of a parked place the user put back on the map. `claim_paint`: the borders painted by
  hand, as runs of `first cell, length, faction`. `network` `{roads, lanes, gone_roads?, gone_lanes?}`: the ways as the router laid them, a way being
  `[end, end, ordinal]`; a way in it that is not on the map was removed by the user. `road_order`, `seat_order`: settlement ids, only between a
  deletion and the next recompute. `named_provinces`, `named_landmasses`: the names a rename-all gave. `cleared`: any of `"claims"`, `"ways"`,
  `"places"`, what the user cleared as a whole."
- **§12, `drafts/sculpt.json`**, add: "**`baked`** (FX-08): what was committed to the ground, in order: `{op: "sculpt", stamps}`, `{op: "Center
  landmasses", offset}` (columns turned), or `{op}` with the name of an edit that cannot be applied again. **`unlogged`**: `true` when strokes were
  committed before the app recorded them. **`layer`** `{documents, claims?}`: the settlement layer while 'Center landmasses' holds it off the map:
  the entity documents by slot, already turned, and each recorded year's borders as runs. All three are left out when empty." Replace "a
  generate starts a fresh editor, so the next save omits it" by "a new world starts a fresh editor, so its save omits it; a regenerate of the same
  world applies the strokes again and keeps it", and "keeps Generate locked (Ruling JR)" by "locks Generate for any other seed, size or type".
- **§16.6**, replace "The Territory tool's paint layer is not stored either: `rasters/territory.i32` already holds every committed stroke merged
  in. A reopened project's Territory tool therefore starts from the saved claim grid with no paint, and" by "The Territory tool's painted cells are
  stored since 2026-12-22 (§9.1 `claim_paint`); `rasters/territory.i32` holds them merged with the computed borders. An archive without
  `claim_paint` reopens with no paint over the saved claim grid, and there".
- **`annotations/bookmarks.json`**, replace "A generate drops the bookmarks (a new world renumbers its settlements); an open restores the
  project's own." by "A new world drops the bookmarks; a regenerate that keeps the user's data keeps them. While a bookmarked settlement is not on the
  map (it waits, or 'Center landmasses' holds the layer), its `id` is **minus the settlement's own id**: no row, so an older build shows it as gone,
  with its name."
- **`entities/name_styles.json`**, add: "Also written while 'Center landmasses' holds the settlement layer off the map (§12 `layer`); `names_tracked` is
  then that layer's."
- **§9.10** and the slots table need nothing. §18 and `format_version` need nothing: every member is optional.

## Limits

- After a failure the work is only in memory: the app cannot save it. Android can end an app in the background without asking.
- The waiting list opens by itself only for rows that were not there at the last look. It is a card, not a window: it closes the way to the
  map while it is open.
- Notes on landmarks still lose them at "Center landmasses" (reported in the card after it, as the verifier accepted).
- With an engine too old to keep anything, every regenerate asks, also when there is nothing to lose. No such pair is shipped.
- `civ_populate_keep` (Auto-populate that keeps the user's edits) is built and still not called by the shell. It is in neither list.
- Opening a project over unsaved changes asks nothing, as before; only work that waits after a failure is asked about.
- Other documents: `STATUS.md`, `OUTSTANDING_WORK.md` and `REFACTOR_PLAN.md` are left to the documentation pass, as in the lanes before.

## How to run

`tools/sync.sh` copies the shell into the project copy `C:/cw/fx08_run` and parse-checks it; `tools/windowed.sh <form> <tag> [legs]` runs the probe
through `tools/run_probe.py` (`regenflow`; `regenflow_shots` for the pictures); `tools/headless.sh` runs it without a window, for logic only.
`tools/gates.sh`, `tools/mutants_shell.py`, `tools/mutants_engine.py`. The scripts call each other as `C:/cw/fx08_*.sh`: copy them there first
(`build`, `cases`, `gate`, `test` and `damaged` are in `../refactor-r1.5-fx08a-fix-2026-12-22/tools/`, as `fx08_b`, `_cases`, `_gate`, `_t`, `_dam`).
