# R1.5 FX-08b: the six faults of its check, fixed (2026-12-22)

Branch `r1.5-fx08b-fix` from `r1.5-shell3-verify` (`fa81587bf`). Worktree `C:/cw/fx08`, `CARGO_TARGET_DIR=C:/cw/fx08-target`. Not pushed.
Answers `../refactor-r1.5-shell3-verify-2026-12-22/README.md`; what the lane is about is in `../refactor-r1.5-fx08b-2026-12-22/README.md`.

| # | Cause | Fix | Red without it |
|---|---|---|---|
| F1 | the lane never ran `cartalith-engine --test layering` | the 39 lines looked at one by one. What files notes under new numbers reads nothing but the vault crate's own data, so it lives there now, with its test (`LinkStore::refile_marks`): `regen_turn.rs` is back at its pin of 329. One pin goes up, `regen_bridge.rs` 177 to 185, for F5's words beside the report rows that use them; the total falls | the test itself |
| F2 | confirmed: `_sync_from_engine()` sets the extent, `_update_extent_state()` then suggests that extent's shape and works the rows out again, over the grid adopted just before | the call comes first in `adopt_opened_world` | `f2_sync_last`, leg `shape`: four projects of other extents and shapes, Generate pressed, the project the same member by member |
| F3 | the engine's list counted one draft, the shell added nothing of its own | see below | four engine and two shell mutants, leg `unsaid`: each thing alone on a world, another seed, the question names it and nothing else, Cancel keeps it |
| F4 | texts from before the lane | three sentences | `f4_hand_edits_asked`, leg `words` |
| F5 | the sentence claimed what nobody can know | "its landmass changed or is gone" | `f5_no_such_landmass`, `f5_no_such_province`, case `movednote` |
| F6 | `InfrastructureWorkspace` is a child of CIVIL's workspace and in no list of the app's | CIVIL passes the turn on | `f6_nested_not_told`, `drafts_do_not_turn`, leg `begun` |

## F3: what is named now

Beside the five of the check (uncommitted paint, border stroke, road begun, saved measurement, bookmark), looked for in everything
`release_world` and the shell's own `generation_finished` listeners drop: **a route begun, a conflict begun, stops picked for a journey, label
styles set in the Label manager, label places locked.** A settlement put down by hand was named already (the check's probe had dropped it on another
one, which only selects that).

- **One thing is no longer named: colour marks.** They lie at their kilometres over any world (Ruling CN), so "This is lost" was untrue.
- Not named, because nobody made them by hand: the faith simulation, a landmark pass, a trade match (all runs that can be run again), and a
  measurement on the map that was not saved.
- The five label class dials are not named: the panel hands them to the next world.

## F6: the other nested workspace, and the line itself

`CartographyWorkspace` nests `RenderWorkspace`; it holds no place on the map. A **conflict** begun is held by CIVIL itself and did not turn either: it does now. Reaching the
workspace was not enough to see it: after **every** change of the world, a kept regenerate included, the line of what is begun disappeared from the map,
because the sculpt and the colour tool wipe the one preview they all share. It is drawn again (`_draw_begun`). And points of a conflict begun
on one world stayed, unseen, for the next click on another one; they go with their world now. The stops picked for a journey used to go at a
kept regenerate; they stay.

## F5: what a full fix needs (not built)

A landmass is known by its cell count and box, a province by its seat, and its number is dealt afresh when that changes. To bring a note back:

1. remember for each bound number what it stood for when it was last on the map: a landmass' shape and a place inside it, a province's seat;
2. at a regenerate match an unmatched landmass to the one with the largest overlap (the grids of both worlds are not there at once, so the old
   one's cells must be held as runs, about what `claim_paint` costs), a province to the one whose land holds the old seat;
3. keep the old number waiting when nothing matches, as a settlement's edits wait, so that a dial put back finds it;
4. a member in `entities/settlements.json` for 1 and 3 (for example `known_regions`), or it is forgotten at every save; and a rule for which of two
   parts of a split landmass keeps the note. That last one is a question for the owner.

## Texts changed

| Where | Old | New |
|---|---|---|
| the assistant's card, before Apply | "... rebuilds the whole world with them. If you have hand edits, you are asked first." | "... rebuilds the whole world with them. Your own work is kept; you are asked first if something cannot be." |
| its card, after Undo and regenerate | "(you are asked first if you have hand edits; declining leaves the world on screen as it is). Hand edits dropped by the earlier rebuild are not restored." | "(you are asked first if something of yours cannot be kept; declining leaves the world on screen as it is). Changes to the ground that the earlier rebuild could not make again are not restored." |
| Assistant settings, "Regenerate when I apply a proposal" | "(asking first if you have hand edits)" | "(asking first if something of yours cannot be kept)" |
| waiting list, a note on a landmass or province | "the note is kept, but this world has no such continent" / "... province" | "the note is kept, but its landmass changed or is gone; attach it again" / "... its province ..." |
| the same for a map picture, a timeline choice, an imported event | "... is kept, but this world has no such continent" / "... province" | "... is kept, but its landmass changed or is gone" / "... its province ..." |
| the question before another world, new lines | (not named) | "painted stroke not committed yet", "border stroke not committed yet", "road or path you began", "route you began", "conflict you began", "journey stop you picked", "label style you set", "label place you locked", "saved measurement", "bookmark", each with its count and its plural |
| the same | "2 colour marks" | (not named: they are not lost) |

## The eleven surviving mutants

None is equivalent. All of them turn a check red now; `tools/mutants.py`, logs in `logs/`.

| Mutant | The check that catches it |
|---|---|
| `recents_unasked` | `_regenflow_probe`, leg `fail`: the other way to open a project warns too, and Cancel opens nothing |
| `open_draft_forgotten` | leg `begun`: a road begun is still there after Generate |
| `list_opens_each_time` | leg `waiting`: made again with nothing new waiting, the list stays shut |
| `drafts_do_not_turn` | leg `begun`: a road begun turns with the map |
| `map_pictures_not_refiled` | `cartalith-vault`, `what_is_filed_under_a_mark_follows_it`: the test existed, the check ran one case of the probe only |
| `live_tiles_stay` | case `turndrawn`: a tile that was ready when the map turned is not handed out afterwards. The key of the tiles changes with the world, but a finished tile is collected without asking for it |
| `style_of_a_held_faction_not_copied` | case `turnstyles`: a style that one faction alone speaks |
| `cancel_in_a_rebuild_untold` | `_factioncolour_probe`: the leg opened no picker, so there was no preview to take back; and the later drags ended on the colour that was there already. Both have a control now |
| `river_and_sea_added` | `_drawnriver_probe`: a river and a lake that only together fill a tenth |
| `judged_without_the_edge` | the same: a river that comes in with the picture's own edge |
| `three_sides_only` | the same: a river that ends off the west side, out of reach of the corners |

## Checks

| Check | Result |
|---|---|
| `_regenflow_probe`, windowed, real input | desktop 400, tablet 463, phone (393 x 852) 463 checks, none failed |
| `_regenkeep_cases_probe` and the keep gate | 423 checks, pass; 6 of 6 |
| GT-save, both routes | io 4, app 1, pass |
| GT-has | the expected set |
| GT-func | the lane's four known lines (`regenerate_kept`, `regenerate_unfitted`), no other |
| damaged saves | pass |
| `newworld_sync` | pass on three forms |
| `_shellc` 42, `_shellf` 6, `_existonly` 17, `_factioncolour` 88, `_drawnriver` 16 | pass on three forms; `_existonly` on the phone three runs of three |
| `cartalith-vault`, `cartalith-godot` | 2 820 passed, 0 failed, 200 ignored |
| `cartalith-engine --test layering` | 13 passed |
| clippy on the three crates | nothing on a changed line |
| mutants | 16 of 16 shell, 1 of 1 windowed, 10 of 10 engine caught, every control green; the library was built again without them (0 hits for `FX08_MUT`) |

**`_legacyimport_probe` is still red, on a line this step did not touch.** Its script error is gone. "39 of 41 quiet" was there before and is the same on the
base, as the check of 2026-12-22 also found.

**Not run:** the full suite (the verifier's), GT-world and the frame gates (no generation or drawing code changed), a device, the GPU arm, and
`_llmparams`, whose texts changed (28 lines red on the base already): read against the new sentences only.

**`_llmundoregen_probe` (desktop): 31 of 33, the text checks pass; the same two lines are red with the shell from before this step.** One is a panel height.
The other, "the world is the previous world again", is FX-08's doing and not a fault of the world: only `ways_generated` of the digest differs, because it
holds the settlements' numbers. After the settings go away and come back all 15 towns have the same place, name and population, and all 16 roads the same
points, but 14 towns have a new number, since a number is never used twice. The check should compare the world without the numbers; left for a decision.
A town that carries a note is not among those: over three settings moved and put back, 13 of 13 noted towns came back under their own number.

Two checks of this step were wrong at first and are mended: the road of leg `begun` had its ends in the sea, where the routed line says nothing (and the
engine snaps a click to what is near, farther when zoomed out, so the two forms differed); it now runs between two settlements.

## `SAVEFILE_COMPAT.md`

The lane's text had not been applied, so it went in whole, with the check's corrections, each held against its writer: `NetworkDto`, `lane_end`,
`lane_mark`, `ParkReason::key` and `from_key`, `SettlementsDoc::named_provinces` and `named_landmasses`, `height_log_members`.

## Seen, not changed

- The assistant's "Generate is locked" line shows broken characters instead of "▸" (`llm_assistant_window.gd::_apply_effect_text`): the file holds the
  bytes of a wrongly converted "▸".
- "Center landmasses" still empties the stops picked for a journey, as before (`world_loaded`).
- `_existonly` prints "Invalid polygon data, triangulation failed" on every form; so did the check's runs before this step.

## How to run

`tools/mutants.py shell | engine | win`, `tools/win1.py` for one windowed probe; both on the project copy `C:/cw/fx08_run` with the scripts of
`../refactor-r1.5-fx08b-2026-12-22/tools/`. Load kept low: `-j 3`, three test threads, three Rayon threads.
