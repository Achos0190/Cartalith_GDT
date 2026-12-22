# R1.5 block C, the shell items: FX-03, FX-13 (with S-02), S-03, S-04, S-05

2026-12-22, branch `r1.5-shell-c` from `3a11eca0`, one commit per item. GDScript only; the DLL is the base commit's. Approved in Ruling
LC items 7 and 18. **S-04 moves pictures the owner looks at (OG-10): `crops/` holds before and after. S-04 stays unmerged until the owner
has seen them (NQ-4).**

## What merged, what stayed apart

| Item | Merged | Kept apart, and why |
|---|---|---|
| FX-03 | nine population lists sort through `DccWidgets.largest_first` (last key: the row index); the vault's "Places without notes" list gets the index as its fourth key. The census had missed that one: its comparator spans several lines | the sorts on other figures (military, garrison alone, defensibility, trade volume): not populations, not in the row. They have no tie key either |
| FX-13, S-02 | **13** digit-grouping loops go into `DccUnits.group_digits` (`thousands` for a whole number): the census's nine and four it had not found, `city_viewer_window._pop_text`, `colour_paint_notice._km` (a comma) and the two `_pyramid_tiles`. `FactionRosterWindow._thousands`, `right_dock._thousands` and `journey_planner_view._fmt_thousands` stay as one-line names for it, the first two because probes and sibling files call them | `map_overlay._format_pop` (`1.2k`) and `new_world_dialog._format_count` (`M cells`): abbreviations, not grouping |
| S-03 | `DccWidgets.walk_menu`; `CommandIndex._index_item` and `ShortcutsDialog._list_item` are its visitors | **`phone_menu.gd`**: `_fill_popup` draws ONE popup as a page, keeps separators as bands, emits `about_to_popup`, and reaches a submenu only when the user drills into it. It has no recursion to share |
| S-04 | `CityViewerWindow.fit_box(layout)`, static; the dock's `_plan_fit_box` and its false comment go | nothing |
| S-05 | `map_overlay._lin` and `markdown_highlighter._luminance` read `overlay_adjust._eotf` | probes and tool drives keep their own copy as independent oracles |

## Places kept plain (no U+202F)

| Place | How |
|---|---|
| the name a measured route is saved under (`right_dock.plan_route_name`) | `DccUnits.plain` |
| the suggested journey name (`journey_planner_view`, Save journey) | `DccUnits.plain` |
| place search and command search (typed "20 655" must find "20 655") | `plain` on both sides: `place_search.search`, `command_index.search`, `dcc_shell`'s band headings |
| measurements CSV, stage-table CSV, Copy reading, GeoJSON, generation info, diagnostic report | formatted without grouping; not touched |
| Rust: `vault_bridge.rs::thousands` (comma, written into notes), `print_sheet.rs` (a printed sheet), `landmark.rs::thousands` (ordinary space, landmark facts) | not touched. **Only the landmark facts are read on screen beside the shell's numbers**; whether they follow is a Rust change |

**Hand-written numbers still have an ordinary space or a comma** (they are prose, not output of a formatter): the New world size names
(`Region · 2 000 km` and three more), its plates tooltip (`40 075 km`), the manpower note (`~250 000`), `above 2 000 m` in the section
readout, tooltips in `tool_bar.gd`, `right_dock.gd`, `world_workspace.gd`, `data_manager_window.gd`, and `1,200` in a City Viewer tooltip.

## The glyph (all three forms, `glyph.txt` of `_shellc_dump_probe`)

| Face | U+202F in the font | Advance at 11 px (`0` / space) | Ink |
|---|---|---|---|
| Fira Sans (text) | no | 2 px (7 / 3) | 0 |
| Fira Sans with system fonts switched off | no | 2 px (7 / 3) | 0 |
| IBM Plex Mono, Regular and Medium | yes | 7 px, one cell (7 / 7) | 0 |

No box and no zero width, at 9, 10, 11, 28 and 40 px, the same on desktop, tablet and phone. Fira Sans draws its **own** space glyph,
narrowed by the text shaper (checked through the glyph's font id; the control character U+2630 did fall to a system font, and to a box
with system fonts off). So no device font is needed. Not run on an Android device.

## Gates

| Gate | Result |
|---|---|
| `_shellc_probe.gd` (headless) | 42 checks, 0 failures; also green at each of the five commits (8, 27, 32, 36, 42 checks) |
| mutants (`tools/shellc_mutants.py`, `mutants.txt`) | 12 of 12 killed, control and restore green |
| S-03 lists (`tools/shellc_compare.py`) | command index 597 / 624 / 619 rows (desktop / tablet / phone), refreshed and not; shortcuts 40 / 38 / 36: equal row for row. No blank-titled submenu exists, so nothing was gained |
| screen text | every text, tooltip and list item of the docks, the hub's seven tabs, the place editor, world data, export, the planner with a route, and each window a menu opens: 68 702 / 68 688 / 66 819. **From FX-03 to the final tree: 0 texts differ in anything but the separator.** Before: 1 273 spaces, 7 commas, 13 U+202F (desktop); after: 1 223 U+202F and the hand-written ones |
| FX-03 effect | base to FX-03: only which places fill a cut list ("first 12", "first 60") when their populations are equal; on this world they are the hamlets of population 0 |
| S-05 | 34 of 16 777 216 pin fills change ink, all to white; no 8-bit channel value moves |
| parse check | 23 touched scripts, both new probes and `shell/app.gd`: 0 parse errors. GT-has: the 12 known names |
| GT-frame | below. The reference is the base commit's own shell run here on the same DLL, not R0's frames |

### GT-frame, cell by cell

In every cell run, the check lines (OK and FAIL) are the same on both trees; every probe that was red was red before, for reasons FX-12 has since repaired.
The cells below are the unmerged branch against `3a11eca0`, unless a row says otherwise.

| Cell | Pixels | Explained by |
|---|---|---|
| `viewerframe` desktop | 5 frames, byte equal | the City Viewer draws as before (S-04 only made its box static) |
| `pc1roster` desktop, tablet; `vault` desktop | no frames | |
| `civilcensus` desktop, phone | `census.tsv` differs; 0 of 1 935 / 1 733 rows differ once the grouping is removed | FX-13 |
| `exportdialog` desktop, tablet, phone | the estimate line (`2 154 x 1 642 px`), 1 528 px; the exported PNG is byte equal | FX-13. On desktop about 50 px more lie at the WORLD dock's stage times (`done 0.24s`) |
| `factionhub` desktop, tablet | `factionhub_{desktop,tablet}_by_item.txt`: a second base run differs by 0 px in all 28 frames; the rest splits over FX-03 and FX-13; S-03 to S-05 add 0 (desktop: 79 px on three frames, over the WORLD dock's stage times) | FX-13: a narrower separator moves the text after it and some line breaks. FX-03: which equal places are listed |
| `factionhub`, `military_conflict_dock` | 270 535 / 315 725 px, all in the FX-03 step | the probe presses the LAST garrison row, which centres the map; that row is at a tie, so it is another place |
| `factionhub` phone | differs, not split by item | as above |
| `fgui2_walk` desktop, phone | equal | |
| `fgui2_walk` tablet | 684 px | two clock readings: a stage time in the WORLD dock and a digit in the status bar |
| `townpins` desktop | equal | |
| `townpins` phone | not compared (excluded frames) | |
| `ctxphone` phone (an INFO cell) | 25 333 px outside the mask on 4 of 22 frames, 22 090 of them in the roster frame | FX-13 and FX-03 in the roster; the rest were not traced |
| `declutter` desktop, tablet, phone | equal, exported frames byte for byte | The first pair differed by 27 325 px on desktop `circles_fit`: map tiles still arriving, the FX-12 finding. Repeated with the repaired probe on the merged tree: 0 px outside the mask on all three forms |
| `llmpanel`, `lmglyph`, `newproj`, `newworld_sync` | not run | no changed screen in them |

**After merging `claude/codebase-refactor` (90370cd1e, the FX-12 probe repairs)**, with the DLL rebuilt: `factionhub` on three forms, `ctxphone`,
`vault`, `exportdialog` desktop, `civilcensus` phone, `townpins` phone, `polity`, `terrmissing` and `declutter` on three forms all PASS.
`claimsabsent` has the 2 failures the FX-12 README records before and after its own work. `_shellc_probe` passes 42 of 42.


## S-04, for the owner's eye

`crops/seed*_<n>_<kind>_<site>.png`: left before, right after, the 84 px picture the dock shows and the same drawing at 336 px.
`crops/dock_104_<form>_{before,after}.png`: the whole shell with that town selected.

Changed: 11 of 238 towns on seed 483920 and 16 of 237 on seed 1200 (384 x 288, 800 km), **all hamlets**. No village, town or capital moves,
because their built mass already touches the water.

| Town | Site | Frame's longer side | Water in the 84 px picture |
|---|---|---|---|
| 128 Hurnmorgbrakstone | river through | 384 -> 614 m | 5 -> 35 % |
| 139 Vesanweshallows | river through | 436 -> 872 m | 5 -> 42 % |
| 198 Lethtaelorathalglen | bay | 428 -> 442 m | 4 -> 6 % |
| 207 Casulptibprisiana | river | 476 -> 503 m | 10 -> 10 % |
| 214 Mirasilawick | river | 389 -> 677 m | 34 -> 35 % |
| 235 Orenbrynbrynnessreach | river | 318 -> 757 m | 25 -> 41 % |
| **104 Zafwahgate** | river | **412 -> 1 275 m** | 35 -> 45 % |
| **147 Sahwahmarch** (seed 1200) | river | **239 -> 994 m** | 19 -> 37 % |
| 0, 1 (coast), 5 (town), 33 (inland) | | unchanged | pixels equal |

**A question the crops raise.** Beside a very wide river the viewer's rule adds a margin of two whole river widths, so the hamlet is drawn at a
third or a quarter of its old size (104, 147), and three of the changed towns already showed water before (104, 214, 235). `WATER_FIT_MAX_GAP`'s
comment said a town never shrinks below about 60 %; that was wrong for the viewer too, and is corrected. Limiting the margin would
change the City Viewer as well, so it is the owner's call, not part of this item.

## Existing probes whose expected text is now stale (another lane's; not edited)

Run on both trees (headless, `--max-fps 60` where the probe counts frames), so each line below is a new red caused by this work:

| Probe | What goes red | Why |
|---|---|---|
| `_foodshed_probe` | `supplied`, `unsustainable` (1 failure before, 3 after) | literals with an ordinary space: `supports 12 401 people` ... |
| `_peptraj_probe` | 4 trajectory rows (0 before) | its own `_thousands` writes an ordinary space |
| `_jpunits_probe` | 4 `headline is plan.km / ...` rows (2 failures before, 6 after) | `_lead_num` strips only the ordinary space |
| `_fx15_probe`, leg C | 4 `the literal occurs 0 times` | it was the proof before the merge and replaces the 0.03928 literal, which is gone |
| `tools/f1_measure_journey_drive.gd` | the status-line check (read, not run) | its own `_thousands`; the route's NAME check still holds, since the name is plain |

Same result on both trees: `_unitsflip`, `_rdb18`, `_lanedfoodshed`, `_cmdindex`, `_placesearch`, `_in13`, `_chordcap` (aborts on both). This is the
set a search for grouped literals and for own grouping helpers turned up, not a run of every probe.

## Not run

- An Android device (none allowed here). The glyph result does not depend on system fonts, so none is expected to matter.
- `tools/f1_measure_journey_drive.gd`, read only. No Rust test: no Rust file changed.
- The frame cells named "not run" above, and any probe outside the list in the section before this one.

## Reproduce

`_shellc_probe.gd` and `_shellc_dump_probe.gd` carry their commands. `tools/shellc_compare.py`, `shellc_crops.py` and `shellc_mutants.py` take
the folders as arguments.

## Seen on the way, not changed

- **CIVIL ▸ Territory, food and resources names the wrong faction.** `civilization_workspace.gd::_fill_faction_economy` reads
  `names[f]` with the faction's id, but `get_factions()` starts at id 1: each row has the next faction's name and the last reads
  "Faction 6". On seed 1200 Veldmark (18 936 people) is printed as "Korrath -- 67 756 km², 18 936 people". It was so before this work.
- `_draw` order of settlement pins (`map_overlay._settlement_draw_order`) sorts on tier rank alone, also without a last key; it is not a population sort.
