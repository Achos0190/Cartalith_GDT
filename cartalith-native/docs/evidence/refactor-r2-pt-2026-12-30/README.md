# The safety tests before T5: PT-1, PT-2, PT-4, PT-5 (2026-12-30, branch `r2-pt`)

`REFACTOR_PLAN.md`, "Tests due before a step". They guard what a user can lose: their places, drawings, notes and undo.
No product code changed. PT-3 comes with T5-a0. Recorded on `e96c33d62`.

All commands run from `cartalith-native/` with `CARGO_TARGET_DIR` set to the tree's own target. `<copy>` is a project
copy made by `refactor-rr-2026-12-28/gui/make_copy.sh`, holding the debug library of the build under test.

| Test | Guards | Command | Time |
|---|---|---|---|
| PT-1 | the user's work over Generate, as the shell does it | `python -I tools/frame_gate.py --ref C:/cw/rr_ref/gui2 --ref C:/cw/rr_ref/gui3 --run <root> --masks docs/evidence/refactor-rr-2026-12-28/gui/masks` after `record.sh <root>` | 8 to 9 min a `regenflow` cell |
| PT-2, PT-5 | the save: what two builds write, what an open and a save keeps, what a Generate keeps | `python -I tools/rr_gates.py <out> populated --proj <copy>/godot-project --parent-proj <parent copy>/godot-project` | 3 to 5 s |
| PT-4 | undo, the keep, colour paint | `python -I tools/rr_gates.py <out> keep --proj <copy>/godot-project` | about 8 min (nine windowed cells under the window lock, three headless) |

## PT-1: `regenflow` green again

The four cells were red on two merged changes: RR-5 took 34 keys out of `params.json` (`resave_gate.rs`,
`REMOVED_KEYS`), and the older-land warning put one more paragraph on the card of `6_older_project`. `gui2` is
untouched. `C:/cw/rr_ref/gui3` holds the four cells only, recorded from this tree, twice: the two passes are equal
(saves, check lines, and every pixel outside the gate's masks; the second pass's extra error lines are its own
instrumentation). `frame_gate.py` takes `--ref` more than once and a cell is compared with the last root that holds it
(two new cases in `frame_gate_selftest.py`).

**The proof** (`gui3.py prove`; its command and output are in `proof.txt`, **PROVEN**). `gui2` also predates
`_probe_kit.gd::steady`, so a middle record splits the difference: the `f057cf090` shell with `gui2`'s own libraries
(sha256 checked against its run records), walked by today's probe (`C:/cw/rr_ref/gui3_proof/mid`, `mid2`).

* **Old to middle is the probe's doing:** saves equal member for member, check lines equal; the error lines differ only
  in the name of the scratch folder; frames differ where `steady` rewrites timings or waits for the picture.
* **Middle to new is the app's, and it is the two changes only:** in all 34 saves only `params.json` differs, by exactly
  the 34 removed keys; the check and error lines are equal; `cards.json` differs on the older-land frame alone, by the one added
  paragraph (on the phone it pushes the last item of the list below the fold); every differing pixel is inside that
  card, but for 150 px of the tablet's status bar and 3 px on the phone that also differ between two records of one
  build (run noise).

`manifest.sha256` pins `gui3`'s files (`gui3.py verify C:/cw/rr_ref/gui3`), `logs/` holds its check and error lines.
These cells are INFO cells of the gate: it judges their saves, `cards.json`, check and error lines, never their pixels.

**What `regenflow` checks of the user's data over a Generate.** Its `same` leg saves, presses Generate at the same seed
and size, saves, and wants every member equal **except `entities/landmarks.json`, `manifest.json` and `preview.png`**;
the `fail` leg wants the same after a run made to fail. The world holds: a label, a point of interest, a placed icon, a
route and a saved journey, a drawn road, a conflict, a selected region, a colour paint mark, biome paint, a sculpt
commit, renamed towns, a frozen town, a recorded year, a bookmark and a saved measurement.

It does **not** hold: **hand-painted borders** (it paints them and then shows a year, which drops them from the save's
claim list, so its two saves hold none), hand-placed or deleted settlements, faction edits, custom religions, the belief
run, name styles, label styles and hidden labels, the travel and asset libraries, vault links, timelines, events and
snapshots, members of another build's, landmark names (the member is not compared), or an uncommitted draft. The
`populated` gate holds those.

Mutants (a library that loses one kind in `regen_settle`; the `same` leg alone, desktop, about 15 s): red for icons,
points of interest, conflicts, biome paint, colour paint and the sculpt draft, each naming its member; the unchanged
library is green. **Green, as said above: the painted borders and the landmark names.**

## PT-2 and PT-5: the populated project

`godot-project/_resavefix_probe.gd --build` makes it (its header lists every kind) and writes, on each side, four
pairs: `populated.ctl`, its Generate with the keep `populated_regen.ctl`, `rules.ctl` (the older-land question
answered), and each one opened and saved again. The gate wants each pair equal, the Generate to keep the user's part
(`rr_gates.py::kept_differences`: every member a Generate does not remake, and in the remade ones the hand-edited
places, the drawn roads, the planned routes, the landmark names and settings), and the two builds to write the same
saves. Equal means the same members in the same order, each with the same method, size, CRC-32 and compressed bytes.

**Set aside, because two runs of one build differ in them** (`CLOCK_FIELDS`, nothing else): `vault.json`
`links[].source_modified` and `timelines[].decided`, `entities/landmarks.json` `results.seconds`.

New kinds since G0-d: a hand-placed, a renamed and a deleted settlement, a faction's name and colour, a custom religion
a faction holds, a belief run, a conflict, a drawn road, a naming style, a landmark's name, a locked hidden colour paint
layer, a hidden label, a label style, committed biome and border paint, a recorded year, a map snapshot, a selected
region, a custom travel animal, a library slot with a picture, a member of another build's, and stand-ins for the
shell's own documents (bookmarks, settlement types, map style, overlay adjustment, assistant conversation). All 31
document slots of `cartalith_io::DOCUMENT_SLOTS` are in the file.

The stand-ins show that the engine carries the shell's text; what the shell reads out of it is the shell probes'.

**Mutants** (a library with one thing broken, against the good one; every one red):

* PT-2: a settlement field left out at save; a conflict written with another start value of a field; the generated roads
  written in the reverse order.
* lost at open: settlements, factions, religions, belief, conflicts, ways, name styles, landmarks, colour paint, labels,
  icons, points of interest, regions, vault, events, timeline, town layouts, journeys, sculpt draft, paint draft, the
  border raster, travel library, asset library, bookmarks, measurements, settlement types, map style, overlay
  adjustment, conversation, the foreign member, the older-land answer.
* lost by the keep: icons, labels, routes and region, points of interest, town layouts, sculpt draft, height log, paint,
  border paint, conflicts, vault links, timeline decisions, snapshots, events, the foreign member, world name, recorded
  years, year, religions, faction names, faction colours, the hand-edited places, colour paint, region, landmark names.

The open mutants of the measurements, icons, points of interest, vault, events, town layouts, journeys, sculpt draft
and shell documents were run before the builder's last three changes (the map snapshot, the foreign member, border paint
after the year) and not again; those changes add to the project and take nothing from it.

`rr_gates.py --selftest` holds 11 cases of the comparison itself (another order, content, a missing member, a clock).

## PT-4: undo, keep, colour paint

`rr_gates.py keep` runs each cell through `run_probe.py` and wants PASS and at least as many passing checks as when it
was recorded (`KEEP`), so that a probe that skips its work is not believed. The count is the probe's own summary where it
prints one: the engine's log lines can land in front of a probe's line, so counting lines gave 109 for 112 on one run. All were green on `e96c33d62` as they
stood; no probe was changed. `_undokinds_probe.gd` is new: it saves, edits, undoes, redoes and compares the saves.

| Undo | Reached by |
|---|---|
| label, icon, name, pin edits | `_announdo_probe` (desktop, tablet, phone) |
| way drag, sculpt commit and carve (height steps), look (map appearance) edit, grouped steps | `_announdo_probe`, `_undogroup_probe` (three forms) |
| paint draft stroke | `_paintundo_probe` |
| colour paint: mark, layer order, delete | `_colourpaint_probe` (three forms) |
| point of interest add, move, delete; a landmark's kind; a frozen town; a drawn road deleted; a sphere made a faction; a sculpt draft stamp; Seed villages; Rename all; a vault timeline import and re-sync; the older-land answer; nothing left after a Generate | `_undokinds_probe` |

**Not reached by the gate:** the planner's stop presses (`journey_planner_view.stops_undo`, only
`tools/touch_grab_drive.gd`) and Record year (`year_record_history.gd`, `_pcl_strip_probe`). Both live in the shell's
own scripts; T5-c moves the engine's. **No undo exists** in the app for a conflict, a border paint commit, a settlement
edit or deletion, a saved measurement; a deleted road has no redo.

`_undokinds_probe` sets aside two counters an undo leaves advanced (`next_id`, `name_stream`), and on the Seed villages
leg alone the generated roads' ids (a finding, below).

Mutants, every one red: on `_undokinds_probe` (a library that does not take one undo back) way, label/icon/pin, sphere,
sculpt, villages, Rename all, timeline import, timeline re-sync, older-land answer, and a Generate that leaves the undo
entries; `_announdo_probe` with the annotation undo gone (43 of 162); `_undogroup_probe` with a group undone as its parts
(35 checks); `_colourpaint_probe` with a mutant of the shell's colour paint; `_paintundo_probe` with the paint undo branch
of the shell gone; `_regenkeep_cases_probe` with the keep losing the points of interest. `undogroup` and `colourpaint`
refuse `--density`, so `run_probe.py` states their phone form without it, as `factionhub`'s.

## Gates run on this tree (debug library of `e96c33d62`'s sources)

* `rr_gates.py <out> names layer has save --parent e96c33d62`: 4 of 4.
* `func`, `save-app`, `populated` (two copies of one library, `--same-build`): green twice in a row.
* `keep`: green twice in a row (12 cells).
* `frame_gate.py --ref gui2 --ref gui3` on a third, clean recording of the four `regenflow` cells: PASS
  (4 cells, 85 frames and saves, 2,095 reference check lines).
* `rr_gates.py --selftest`, `run_probe.py --selftest` (17 of 17), `frame_gate_selftest.py` (103 checks).

## Found in the app (each one line in `OUTSTANDING_WORK.md`)

1. A save after an open can lose the asset library's record: pictures neither on the device nor embedded leave the slot
   with 0 items and `library/assets.json` is not built.
2. Undoing Seed villages gives the generated roads new ids.
3. A save carries how long the landmark run took (`results.seconds`).

Also seen, by design: a world default naming style set after generation renames unedited factions at the next Generate
(`seeded_roster`); showing or recording a year drops hand-painted borders from what a later Generate can put back
(Ruling AT); an uncommitted paint stroke is not saved.

## What no test guards still

* The shell's reading of its own documents after an open (bookmarks, measurements, map style, settlement types, the
  conversation): the builder only shows the engine carries their text.
* Embedded pack art (`art/` members) through an open on another device and a Generate.
* A save made by an older build going through a Generate, beyond the older-land leg of `regenflow`.
* Planner stop undo and Record year undo (above).
* Android: no device run.
