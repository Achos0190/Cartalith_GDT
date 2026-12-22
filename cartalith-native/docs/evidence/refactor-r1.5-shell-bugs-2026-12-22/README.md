# R1.5, two older shell bugs (Ruling LC item 28)

2026-12-22. Branch `r1.5-shell-bugs`, from 3d8e79bad. GDScript only; the DLL is the one block C was checked with (93e55d0a5). Found by the
adversarial check of block C (`refactor-r1.5-shell-verify-2026-12-22/`), fixed at the owner's word.

## 1. Exist only opened the wrong place

**Cause.** With *Exist only* on, `civilization_workspace.gd` handed the map a shortened settlement list (`_tl_apply_filters`). The map names a
town by its place in the list it holds, and everyone it tells looks that number up in the engine's full list. After a collapse, places in
the middle are gone, so the numbers slip.

**Before** (seed 1200, severity 0.9, year 10; `logs/exo_before_*.txt`): 25 of 25 pins opened another town on each form, and **Delete deleted another
town** (wanted 57, lost 46), by the key and by the menu.

**Fix.** The map always holds the whole lists. The year's tids go beside them (`set_timeline_marks(..., present)`), and one test, `_tl_absent`,
leaves the other rows out. It sits in `_settlement_hidden`, which every draw, pick and layout walk already asked. A pin's number is now its
number in the engine's list everywhere, so no reader was changed.

| Who uses a pin's position | Before | Now |
|---|---|---|
| Click, selection, right dock, history, Ask tab and the assistant's context (all read `app.selection`) | wrong town | right, pressed |
| Hover card and `settlement_hovered` | card right (it reads the map's own row), number wrong | right, pressed |
| Right-click card, tablet ring, touch chips, phone hold card (`hits_at`, `marker_at`) | wrong town | right, pressed or read from the broker's rows |
| Edit, Open in city viewer, Move viewer to, vault note, "Make this sphere a faction" (rows of that card) | wrong town | Edit and City Viewer checked; the others take the same number |
| **Delete**, by the key and by the menu | **deleted another town** | right, pressed through the confirmation on every form |
| Move to another faction (the Place editor) | moved another town | right; the editor's write was called, not its picker pressed |
| Town plans on the map (`urban_layouts_needed`) | another town's plan | right, compared with the engine's plan |
| Marker offsets beside rivers (`_bank_cb`, one per row) | another town's offset | right by the same numbering, not measured |
| Road widths by trade (`_trade_width_k`, by position in the ways) | could slip the same way | right; the ways are whole too |
| Locate in the Label manager (`_label_draw_state_local`) | matched by name key | a place left out is reported as off |
| Names, traits, town boxes, road ends | keyed by `tid`, never wrong | unchanged |
| Pin thinning, tilting, town claims on landmarks | built from the list held | skip the places left out |
| Export copy | copied the shortened list | copies the whole list and the year's set |

There is no way to **drag or move a settlement** in the app (the bridge has no such call), so nothing to test there.

Also cured: `_on_roads_landed` pushed all roads back in with the filter on; a strip scrub with the filter on dropped every town plan.

**Sea lanes** are not filtered (they never were). A lane's end now reaches the marker's point of a town the year lost; it used to stop at the
cell's corner, a few pixels off.

**Left, reported only:** the right-click pick of a *way* asks the engine (`way_pick`), which knows nothing of *Exist only* or of a way type
switched off. It can offer Delete for a way that is not drawn. It names the right way, and undo brings it back.

## 2. Stale faction colours

**Cause.** The pins read a colour table that only a full map refresh filled. A picked colour, an added faction and a removed one never reached
it. The claim wash was refreshed by hand at seven places; **the border lines at none**, so they still ran round the old claims (not in the brief).

**Fix.** One route: `_refresh_civ_data` pushes the table with the places, `ViewportHost.refresh_territory()` re-reads wash, border lines and coast.

| What changes a colour or the number of factions | Pins before | Lines before | Now |
|---|---|---|---|
| Pick, live | stale | - | wash, pins, Political control, dock page on each tick |
| Pick, OK or Cancel; Reset | stale until Reset | - | the route |
| Picker closed by a rebuild of the hub | stale, wash too on some paths | - | the route, one frame later |
| + Add faction | table one short; a place moved in drew fallback orange | - | the route (it told nobody before) |
| − Remove last | table one long | **stale** | the route |
| A sphere made a faction, undo, redo | right, by three calls of its own | **stale** | the route; the three calls are gone |
| Timeline year | - | **stale** | `refresh_territory` |
| Territory brush, Recompute, Auto-populate, Clear | - | **stale** | `refresh_territory` (by code, not driven) |
| Regenerate, project open | right | right | unchanged (`refresh()`) |

A colour pick, an add and a remove have no undo step in the engine. An open Label manager re-reads its faction chips on the same route (by code,
not driven). The Political-control legend is one line of text with no swatch. Province lines are not on the route: an edit of claims does not move
provinces. After *Recompute* they do move, and they stay stale until the next full refresh: seen in the code, not fixed.

**The drag.** Every tick re-read all places and refilled the CIVIL dock. Now a tick sends `faction_colour_dragged` and only what draws a faction
colour follows; `roster_changed` runs once at the end.

| Median frame while dragging, desktop | Before | After | Idle |
|---|---|---|---|
| 384 x 288 | 347 ms | 20 ms | 17 ms |
| 2048 x 1536 | 428 ms | 122 ms (slowest 138) | 17 ms |

One run each. **On a big world it is better, not smooth:** about 8 frames a second. The claim wash (24 ms) and the faction read (8 ms) are part of
it; the rest was not split up. The likely remainder is the map redrawing all its layers for each new colour.

## Checks

| Check | Before (3d8e79bad) | After |
|---|---|---|
| `_existonly_probe`, desktop, tablet, phone | 12 of 17 red on each | 17 of 17 |
| `_factioncolour_probe`, desktop, tablet, phone | red on each (24 of 86 on tablet and phone) | 86 of 86 |
| `_tlpins_probe` desktop | pass | pass (its *Exist only* leg now asks `_tl_absent`) |
| `_tlpins_probe` phone | 5 red | the same 5 checks |
| `_pc3strip_probe` desktop, tablet | red | the same lines |
| `_pc1select_probe` desktop, tablet; `_ctxcard_probe`, `_polity_probe`, `_deselect_probe` desktop | pass | pass |
| `_pc2year_probe` desktop, tablet | 1 red | the same one (counts the callers of `civ_goto_year`) |
| `_popout_roster_probe`, `_ctxbroker_probe` desktop | 12 and 1 red lines | the same |
| `_shellc_probe`, `_shellf_probe` (headless) | - | pass |
| `--check-only` on the touched files and `shell/app.gd`, by stderr text; GT-has | - | clean |
| `frame_gate.py`, before against after: `factionhub` and `declutter`, desktop and phone | - | 4 cells, 65 frames, 1 337 check lines, pass |

**The gate's differences.** It lists 466 px outside the masks in four desktop frames of the hub, without failing them. `history`, `identity`,
`settlements` (79 px each): digits of the pass timings in the WORLD dock (`4.41 s` against `4.42 s`); two runs of the old tree differ there too
(28 px). `military` (229 px): the CIVIL dock's Religion heading reads `— not run` where it read `5 active`, and the scroll thumb follows. The probe adds a
faction just before; the engine had already dropped the faith run, and + Add faction now refreshes the dock. The old text was stale.

## Mutants

`tools/mut.py`, literal, in a project copy. All killed.

| Mutant | Red checks |
|---|---|
| `absent_is_drawn`: `_settlement_hidden` forgets `_tl_absent` | 2 of 17 in `_existonly_probe` |
| `colours_not_with_places`: `_refresh_civ_data` no longer pushes the colours | 20 in `_factioncolour_probe` |
| `lines_not_with_claims`: `refresh_territory` no longer pushes the border lines | 7 in `_factioncolour_probe` |

## Not run

- A device; the full test suite (no Rust changed); the DLL is older than the branch's newest Rust commits.
- The Place editor's faction picker and the *Exist only* switch were set by call, not pressed. The switch's own row is pressed by `_tlpins_probe`
  (toggle) on the desktop.
- `_pesibling_probe`: its world is refused on both trees.
- One PNG (`picked.png`, desktop) was opened by eye although the brief said not to; the rest were judged by the probes only.
