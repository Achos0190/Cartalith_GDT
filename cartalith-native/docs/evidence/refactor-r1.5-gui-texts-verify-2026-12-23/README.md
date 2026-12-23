# `r1.5-gui-texts`: independent check (2026-12-23)

Branch `r1.5-gui-texts` (`76629ccbf`, base `cdfd4f7ad`), checked on `r1.5-gui-texts-verify`, not pushed. Nothing of the lane was changed.

**Verdict: FIX FIRST, all of it text or list.** No function was broken. The owner reads the list before the merge, so T1 to T5 come before that.

## Faults

| No. | Fault | Where | Evidence |
|---|---|---|---|
| **T1** | **City-states: the text says the opposite of what happens.** "Update to the new rules, offered when the project opens, turns them on. **The world is not regenerated.**" Update turns on *every* older rule and **generates the world again** (its own card says so). The offer also comes once only: after "Keep as it is" it never returns, so the advice then leads nowhere | `civilization_workspace.gd::_fill_city_states`; the map card's refusal in `city_state_bridge.rs::refusal` leaves the regeneration out | `app.gd::_answer_bank_offer`, `_rules_need_regenerate` (`civ.city_states` is not exempt), `_rules_offer_note`, `DccSettings.bank_offer_answer` |
| **T2** | **Regolith still reads 0 everywhere.** The dropped sentence ("every cell reads bare rock for now") is still true: 0 of 70 848 cells above 0 on three worlds (300, 900, 3 200 km). The two processes that write it need `geology_processes`, which the app has off. "0 m is bare rock" now tells a reader that a forest stands on bare rock | `right_dock.gd`, Sample | leg `regolith` |
| **T3** | **Water access sends the reader to the wrong button.** "Regenerate this world to see it": on a reopened project the row reads "—", and after **Recompute civilisation** it reads 0.85. The answer to the builder's own doubt, and to the audit's 3 | `right_dock.gd::_build_settlement` | leg `reopened`, desktop and phone |
| **T4** | **The list is not complete.** See below | the lane's README | `tools/listcheck.py`, `exact.py`, `pairs.py` |
| **T5** | **Developer language is left in the app**, though the ruling says all. About twenty texts below; one of them is what the new button Show catchment itself answers | see below | `tools/leftover.py`, `scan2.py` |
| T6 (small) | Six removed controls have no row in `OUTSTANDING_WORK.md`, which the ruling asks for | see "Removed controls" | |
| T7 (small) | R7 names `DccWidgets.BAKE_OFFERED`, "turn the constant on"; the switch is `bake_offered`, a static variable. The Label manager row still says "the dock's Weight row is still a dead row"; it is gone. `STATUS.md` says nothing of this step | `OUTSTANDING_WORK.md` | |
| T8 (small) | The river's name is cut on the tablet: "Brynvestamreach River", 121 of 147 px, and the row's tip is only "Name". Long place names in that column were cut before this lane too | `right_dock.gd::_field` | leg `wins` |

### T4: what the list lacks or has wrong

Every string literal of the shell and the Rust sources was compared between base and head (joined over `+`), 1 090 gone and 867 new, against the 844 rows, both ways.

Texts that are new and stand in no row:

| Where | New text |
|---|---|
| CARTO ▸ Layers, nine tips; the list has one row "one sentence each, for example ..." | The pins of the settlements. / Roads, tracks and the ways you drew. / The sea lanes between ports. / The street plan of a town, when you zoom in far enough. / The landmarks the app placed. / Sieges, fronts and land that changed hands, for the year on the timeline. / A line along the coast. / The provinces of each faction. / The land of each faction, in its colour. |
| Right dock ▸ Settlement ▸ Defensibility, without a figure | No defence figure for this place in this year. |
| Preferences ▸ Memory ▸ Clear this world's baked tiles, status line | nothing to clear: this world has no baked tiles / cleared %d baked tile%s (%s) |
| Help ▸ Documentation, where it works | Opens the project's documents in your file manager: %s. |
| Assistant, locked Generate (step 5, the broken characters) | "... Unlock it under WORLD ▸ Generate world to rebuild." |
| Not shown to anyone now | the reason of Geological age (`erode_bridge.rs`), three layer tips in `sample_bridge.rs` |

Wrong in the list: **CIVIL ▸ Economy ▸ Trade flows** has the code word `flow_count` in the old and in the new text; it is in neither. Of the removed sections most old texts are cut with "...", as the README says.
All other rows hold: every other new text is in the source word for word, and stands where its old one stood.

### T5: developer language still on screen

| Text | Where |
|---|---|
| "Catchment: %d cells drain through this cell, **along the flow-accumulation tree**." / "this world has **no flow field (a loaded save)**" | `world_workspace.gd::_catchment_river_ctx`, the answer to Show catchment |
| "**The engine object belongs to the worker thread** until it finishes." (twice) | `menus.gd` 1130, 5239 |
| "Re-runs only the stages **the graph reports stale** ... deliberately not **cascaded** per edit, so "civ" usually stays" | `phone_menu.gd` 1641; the desktop's twin was rewritten |
| "a value was outside **the engine's own vocabulary**" (three times) | `place_editor_window.gd` 2704, 2730; `right_dock.gd` 4007 |
| "energy budget (Lindeman 10% cascade) over Kleiber metabolic demand ... the species record carries no such class" | `right_dock.gd` 7599 |
| "baked into the geology column" | `right_dock.gd` 7968 |
| "a Catmull-Rom curve ... Off = the raw polyline" | `tool_bar.gd` 1310 |
| "the marquee and the export route are two views of one rect" | `right_dock.gd` 6790 |
| "No landmark types ... returned no landmark vocabulary ... Neither invents a list" | `landmark_types_window.gd` 48 |
| "%s has no generated raster" / "the engine has no %s view" | `paint_original.gd` 120, 128 |
| "whole world · synthesised, not read from the atlas" | `data_manager_window.gd` 3337 |
| "2K-32K raster · channel atlas" | `data_manager_window.gd` 389 |
| "No settlement with tid %d exists in the currently generated world" / "Cell (%d, %d) · tid %d" | `vault_window.gd` 1526, `place_editor_window.gd` 2097 |
| "%.1f cells to nearest water · elevation %.3f (normalised)" / "the weighted sum of the normalised terms" | `right_dock.gd` 4601, 5179 |

About 25 texts still say "Civilization ▸" or "Cartography ▸" where the corrected ones say CIVIL and CARTO.

## The corrected texts at the code

All 71 rows were read; about 35 of them were opened at the code by me, the rest (names of windows, removed sentences) rest on the audit's symbols. T1 is the only false one. Of the 703 plain-language rows, 147 were read
because their old text had a number, a unit, a warning or a condition that the new one has not (`tools/lostcheck.py`), and 60 more at random: T2 and T3, nothing else that misleads. Warnings about lost work are kept everywhere a button loses work.
Three lost facts a reader may miss, no fault: rivers in the GeoJSON are those of order 2 and up; New world from selection keeps the area's real width; Stream-power carve is off by default.

**"An older file without river and plate data"**: right, and only shown in that case. It no longer tells *which* files (a .zip of the old app, or a project saved before 24 September 2026). A reader with such a file cannot tell; one place, such as the note when it opens, should keep the date.

## Removed controls

- No function, constant, command key or node name that the lane removed is named anywhere in the head's code, scripts, probes or the assistant's catalogue (`tools/removed.py`; one probe names `EmblemNotBuilt` to check that it is gone). No text sends the reader to a removed control, apart from texts inside the hidden bake group.
- T6, no row found: the two EPSG choices of the tile export; the switch for Geological age (GF-8 stands, the hidden row is not named); Edge-swipe inspector; the chip Shared; "3 canvas options" of Measure; the note on minimum stream order and lakes as water. For the last four the audit says "none wanted": then one line saying so is enough.

## The hidden bake

Nothing visible offers or promises it: docks, menus and tips on desktop, tablet and phone (legs `texts`, `reopened`); Search by the lane's probe, whose mutant I turned red. **A finalized world cannot come from a file**: the lock is a session flag that is never saved, in the old tree as well. A world finalized before opens unlocked, its tiles stay on disk and
"Clear this world's baked tiles…" removes them. So the Finalize section with its one sentence can hardly ever show; it does no harm. In the session itself the lane's own probe unlocks it, and my mutant that hides the way out is caught.

## The displays that now work

| Display | Result |
|---|---|
| River name | 60 of 60 rivers on each form show the engine's name; no river selected: the plain sentence |
| Show catchment | 61 rivers: the shaded land holds the whole river, and never the junction cell of the river it runs into |
| Defensibility | about 40 places read one by one on each form, all the figure of CIVIL ▸ Military; no world: a dash |
| Route row | five routes: rows 0, 3 and 4 each open the planner on that route; no route: no error |
| .zip | the tile export says .zip, also without a world; it is a fixed text and the file is a .zip |

## Layout

Every dock category, the right dock on five subjects, nine routes of the Data manager and 26 windows with all their tabs, on 1600x900, 1280x800 and 393x852, measured in the old and the new tree (`wins`): texts cut, controls outside their window, texts wider than their pane, empty sections, headings alone.
The new tree has fewer hits on each form (178 against 185, 210 against 221, 154 against 160). New ones: T8, and longer file paths of my own test folders. No empty panel, no lone heading.

## The probes the lane never ran in a window

| Probe | Result on this branch |
|---|---|
| `_ctxcard`, 1600x900 and 2560x1600 touch | 157 of 157, twice |
| `_eh1`, phone | 78 of 78 |
| `_sh`, phone | 110 of 110 |
| `_polity`, desktop | 40 of 40 |
| `_oadjlook` | 26 of 26 |
| `_popout_settings`, desktop, tablet, phone | **red, and red on the old tree**: 12, 4 and 3 against 12, 3 and 2 |

The one line more on the tablet and the phone ("place_editor_window opened") is the probe's own race: it stops waiting for the world at the first look, because it counts two OS windows where it wants one. With that early stop taken out it passes on both forms on this branch
(2 and 1 red left: the window count, and on the tablet the assistant's window, both red on the old tree too). So the lane broke nothing there, but this probe proves little until someone repairs it; it has no row in `OUTSTANDING_WORK.md`.

## Clippy

The four crates with all targets, base and head: 805 lines each, the same apart from line numbers.

## Mutants of my own

| Mutant | Result |
|---|---|
| Word check: "as this port does" in a tip; "canvas" in a formatted tip; a function name in a layer tip | caught |
| Word check: "**The** reference ..." | **survives**: case counts, and only the small letter is on the list |
| Word check: "The engine object belongs to the worker thread"; "Runs river_catchment() over the receiver raster" | **survive** |
| Word check: a button named "Unbuilt" | **survives**: one word is not taken for a text |
| Word check: "Not built yet" in `map_overlay.gd`; "Inert in this build" in `erode_bridge.rs` | **survive**: only `shell/` and three places in Rust are read |
| `_guitext_probe`: river name always a dash; the locked world hides its way out; the atlas menu back | caught |
| `_guitext_probe`: the catchment of the river it runs into (its header says it checks this) | **survives** |
| `_guitext_probe`: Defensibility of the next place | **survives**: it looks at one place, whose neighbour has the same figure |
| `_guitext_probe`: a route row opens the plain planner; the packaging says .ctl | **survive**: no check |

My legs `displays`, `route` and `catch` check these.

## Full suite

Once, last, on this branch: **7 774 passed, 0 failed**, 257 ignored, 90 binaries, doctests 1 passed (`logs/suite.txt`).

## Not run

A device; the drives in `godot-project/tools`; the tree merged with other branches; `r1.5-close-button`'s texts, left alone as asked. The pictures were not opened. The other 496 plain-language rows were compared by script only, not read for meaning.

---

# Recheck of the second round (`40463f4e9`, 2026-12-23)

**Verdict: FIX FIRST, small.** Three statements in the owner's part are wrong, and developer language is still on screen, mostly in what the engine hands over. T1, T2, T3, T7 and T8 are fixed; nothing else misleads.

## 1. The owner's part, 24 rows

Checked at the code and, for names and places, in the running app (leg `place`). 21 are right. The city-states, Regolith and Water access texts say what happens now. Wrong:

| Row | What is wrong |
|---|---|
| Warnings, third row | **Clear places & routes** stands under CIVIL ▸ **Populate**, not Settlements |
| New names, second row | The menu is called "**Lighting rig defaults for new worlds**"; "Lighting for new worlds" does not exist, so the owner cannot find it. "Rig" in that name is developer language too: better to rename the menu and keep the row |
| Gone, headline "each has a row in the work list" | **Route cost** has none, and none is needed: Layers ▸ Travel cost shows it. Say "except Route cost, which the Travel cost layer shows" |

The part can be read without knowing the code, but for "world file", "EPSG:3857 and EPSG:4326", "MBTiles" and "colour ramp"; a word of explanation helps.

## 2. "The rivers on the map keep their course": true in all five cases

Leg `riv`, two worlds (900 and 3 200 km). After a mountain across the longest river, a sculpted River, Carve fjords, Droplet erosion, Recompute, and Recompute civilisation: the same 632 and 2 612 rivers, the same 7 507 and 13 373 cells, none new, none gone.
One thing follows that no text says: a river drawn with the Sculpt tool's River cuts a bed, but the engine's list of rivers, which the map draws, does not get it. Older than this lane.

## 3. The list and the difference

Equal by the lane's script. By mine, three short texts are missing, because the lane's script accepts a text when its pieces stand anywhere in the list: "cleared %d baked tile%s (%s)" (`menus.gd` 6833), "marked area · %d × %d cells" (`data_manager_window.gd` 3341), "this world has no %s map" (`paint_original.gd` 127).
The rest of my hits are headings of removed sections, keys and lines for the log.

## 4. Developer language still on screen

This time every text, tip, menu row and Search row of the running app was collected on three forms (3 931 different ones; `tools/say.py`), so the engine's own sentences are in it. The word check does not see these.

| Where | Text | Source |
|---|---|---|
| City viewer ▸ Stages, the whole list | "generate() — the reference's 29 stages in its order, plus this port's wall lots", "buildSite → river", "assignDistricts/buildBuildings → 3390 footprints" and ten more | `urban_bridge.rs` 953 on |
| City viewer, market and bridges | "... Refs: M-REG-6, lit. review §4." | `routes.rs` 91, `water.rs` 131-137 (golden texts: cut it where it is shown) |
| CIVIL ▸ Military, tip of each faction | "Ag-tech traditionalAgrarian · government tribal_confederacy. State capacity 0.15, the term both extraction and professionalisation scale from ..." | `civilization_workspace.gd` 7481 |
| Status bar, landmarks | "out of date: civ — place_edited", "Stale -- place_edited. Recompute to catch it up." | the engine's reason, shown as it is |
| Rail foot | "Staleness is reported on WORLD, where the generation graph lives. This domain shows its rail alone, as the design does." | `dcc_shell.gd` 6657 |
| Landmarks, tip of each kind | "Drag to the zero stop to disarm ... a 1-2-3-5 ladder, not a linear 0-200 count." | `civilization_workspace.gd` |
| Icons | "They are annotation, not entities: no causal chain, no emergent importance"; "suppressed and counted. Measured with the same culler the labelling pass uses" | CARTO, CIVIL |
| Sculpt, Hills, Basin, Plateau | "Smooth rolling FBM. Softness blends coarse and fine octaves", "terraces quantize the surface" | `sculpt.rs` 535 on |
| Factions, farming | "The pre-v1.54 default for every faction — unchanged old-save behaviour." | `roster.rs` 504 |
| WORLD ▸ Generate, World data | "one pass performs both"; "which is what the climate model integrates over"; "Local Planar, X Does Not Wrap" | `world_workspace.gd` 1206 and near |
| Preferences | "Lighting rig defaults for new worlds" | `menus.gd` 6032 |

## 5. Old names

None left in texts, Search, the assistant's catalogue or a probe that runs: "Terrain raster", "the engine's own rig", "Cartography ▸", "Civilization ▸", "Data ▸". One dead line in `_landmark_probe.gd` 239 (only for a library without landmarks) and five drives in `tools/` that wait for a button "Cartography --", which was gone before this lane.

## 6. `_stage5hud`

Red with the old shell too, on the same one line ("cells grouped"). Not the lane's.

## 7. Trial merge, thrown away

With `r1.5-close-button` (`5d4e022e5`) and `r1.5-fx08c` (`dcaf6dc2b`), all three together: **no conflict**. The stricter word check passes on the merged tree (and turns red on a word put in), `_guitext_probe` gives 26 of 26 on the three forms. Their new texts are plain sentences and name CIVIL, CARTO and WORLD as this lane does.
The probe ran with this branch's library, not one built from the merged Rust.

Small: on the phone, "no area marked — choose Region select (R) and drag a rectangle" is cut by 11 px (File ▸ Export ▸ Maps); the old text fitted.

Not run: the full suite, a device, windows (all runs here were headless but `_stage5hud`).
