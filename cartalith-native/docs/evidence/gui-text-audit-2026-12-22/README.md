# GUI texts that describe a missing or different function (2026-12-22)

Owner: *"find gui texts where function is described but missing"*. Read-only audit of branch `gui-text-audit` at `4277df83a` (from `r1.5-fx08b-fix`, the newest shell). No code changed, nothing built, Godot not started.

**Result: 94 findings with both ends checked** (A 38, B 25, C 8, D 9, E 14), 276 developer texts by pattern plus 33 layer tips and 10 setting labels (F), a short list G, and 37 rows that `OUTSTANDING_WORK.md` does not have yet.

Two things that are **good**: every engine call the shell names exists (935 `#[func]` names against every `world_gen.*` call and `_has("…")` guard in `engine_bridge.gd`; the one absent name, `erode_defaults`, has a fallback), so no menu row or button calls into nothing. And of the about 60 openly admitted "not built" cases, most are still true: they are clutter, not lies. The lies are in B, D and E.

Kinds: **A** the function does not exist · **B** it does something else than the text says · **C** not reachable on that form · **D** names something removed or renamed · **E** says "not built" while it is built · **F** written for a developer · **G** control without any explanation. Size: S up to an hour, M a day, L more. Line numbers are of `4277df83a`; a text's line is where its literal starts. Each table is ordered by how much it misleads.

## The ten worst, in plain words

1. **"Rivers are not named"** stands in the river panel while the river's name is on the map (E1).
2. **"Clear caches (all worlds)"** clears only this world (B2).
3. **"Nothing is written to the save file"** under Run diffusion: the result is saved (B1).
4. **"Bake ALL levels & finalize"** and about ten controls around it make files the map never uses; the only effect is a locked world (A1).
5. **"Clear all icons / labels: not undoable"**: one Undo brings them back (B4).
6. **"Pins cannot be placed yet"** on the CIVIL bar: they can (E2).
7. **"Regenerating would replace them"**: regenerating keeps your settlements, labels and icons (B5).
8. **Search offers 41 settings** and then says "This parameter has no control in the dock"; 35 have none anywhere (C1).
9. **"Turn on Generation rules > City-states"**: that switch does not exist (B6).
10. **"Commit does not re-run hydrology or climate"** in the right dock; it does, and the left dock says so (B3).

## Owner decisions

- **A1** baked tiles: build the part that uses them, or remove the whole group.
- **A8** (with A6, A7) the dead choices in Export ▸ Maps: remove, or keep greyed out. The pane also waits for your approval of its pictures (`BUILD_ANSWERS.md` §3).
- **A18, A19, A20** diplomacy, hand-written history, emblem: one short "not in Cartalith" line, or no word at all. No ruling was found.
- **C1** the 35 switches without a control: give them a place, or take them out of Search.
- **C8** Help ▸ Documentation: hide it in installed copies, or have a short manual made.
- **F** how far the rewrite goes. Proposal: every text in F, no word about "the reference", "this port", "canvas", dates or function names. Ruling LE (the HTML path goes) makes most of these comparisons pointless anyway.
- Already decided, so no question: the timeline toggles stay (A3, Ruling IK), rivers are always on (D1), the DM-only warning stays (A38).

Everything else is a text correction that needs no decision: about 48 texts, together roughly one lane.

## B. The function does something else than the text says (25)

| # | Text (verbatim part) | Where the user sees it | What really happens | Text at | Row or ruling | Proposal | Size |
|---|---|---|---|---|---|---|---|
| B1 | "Nothing is written to the save file." | CIVIL ▸ Religion, tips of Run diffusion (two buttons) and Factions ▸ Relations ▸ Faith ▸ Run belief model; all forms | A run **is** saved: `project_bridge.rs` `SLOT_BELIEF` (`entities/belief.json`, `belief_doc`), Ruling EA item 1. The empty state beside the button says "saved with the world once run". | `civilization_workspace.gd:4169`, `civilization_workspace.gd:4211`, `civilization_workspace.gd:4226`, `faction_roster_window.gd:1555` | Ruling EA item 1 decided the opposite of the text | Correct: "The result is saved with the world." | S |
| B2 | "Clear caches (all worlds)…" | Preferences ▸ MEMORY; the tips of Atlas cache ▸ Clear and the Finalize foot repeat the name | Clears **this world only**: `lib.rs:20804 atlas_clear` calls `store.clear_world(&wk)`. The confirm dialog says "for this world". Nothing clears the other worlds. | `menus.gd:5122` | label chosen by IA-3 (D-27) in error; no ruling | Rename to "Clear this world's baked tiles…"; a real all-worlds clear is row R1 | S |
| B3 | "Commit bakes the whole stamp stack into the heightfield and marks the tiles it touched stale -- it does not re-run erosion, hydrology or climate" | Right dock ▸ Stamp stack, Sculpt armed; all forms | Commit **does** re-run river flow and climate: `lib.rs:17170 sculpt_commit` ends in `mark_and_recompute` ("Then re-runs hydrology and climate"). The left dock says so correctly for the same button. | `right_dock.gd:7807` | none | Correct: use the left dock's sentence | S |
| B4 | "Removes all %d placed %s. Not undoable." | CARTO ▸ Icons ▸ Clear all icons; CARTO ▸ Labels ▸ Clear all labels | Both are **one undo step**: `lib.rs:17686 icon_clear_all` and `:21665 label_clear_all` run inside `anno_scope`. The user is warned off a safe action. | `cartography_workspace.gd:1936` | none | Correct: "Edit ▸ Undo brings them back." | S |
| B5 | "regenerating would replace them with a new world's rather than restore what is missing" | Status line of "Info here" on the map card, CIVIL, over empty ground; also far too long for a status line | Regenerating **keeps** settlements, labels and icons since FX-08a/b (`engine_bridge.gd:169 REGENERATE_KEEPS_NOTE`, `regen_keep.rs`). | `civilization_workspace.gd:1450` | FX-08b | Correct: one short sentence plus `REGENERATE_KEEPS_NOTE` | S |
| B6 | "Turn on Generation rules > City-states with spheres of influence to read them" | CIVIL ▸ Factions ▸ City-states, older saves | No such switch: the Generation rules window holds town layout rules only, and `civ.city_states` has no control on any form (grep: only read, `civilization_workspace.gd:2446`). The Rust refusal names yet another absent place, "Preferences > Generation rules". The offer "Update to the new rules" turns it on. | `civilization_workspace.gd:2447`, `city_state_bridge.rs:303` | see also C1; no row; row R2 below | Correct to "Update to the new rules (offered when the project opens)"; a real switch is row R2 | S (text), M (switch) |
| B7 | "writes coastlines, rivers, settlements, ways and territory as one FeatureCollection" | WORLD ▸ World data ▸ Export GeoJSON…, tip | No coastline is written: `cartalith-engine/src/geojson.rs` emits only settlement, poi, way, river, territory and province. Provinces are written and not named. | `world_workspace.gd:1367` | no row; row R3 below | Correct the list | S |
| B8 | "Click the map again to move point A or B." | Measure ▸ Cross-section, tip on the options row (desktop, tablet) | A third click **starts a new section**: `global_tools.gd:769 _measure_click` clears the chain at `max_points` 2. The hint beside it says this correctly. (The suspected case: confirmed.) | `tool_bar.gd:1521` | none | Correct: "A third click starts a new section." | S |
| B9 | "Leaves a sheet, then this screen, then the overlay — never the app." | Phone, MENU ▸ Help ▸ Gesture reference ▸ Back | Back **does** leave the app when nothing is open: `dcc_shell.gd:13068` calls `_back_exhausted`, and `app.gd:7215` quits, or asks "Exit the app?" with a world open. | `phone_menu.gd:1994` | none | Correct: "With nothing left to close it leaves the app; it asks first when a world is open." | S |
| B10 | "live in the WORLD dock ▸ Generate ▸ 03 World structure" | New world, Archetype tip | The dials are in the category **Planet**, not Generate (`world_workspace.gd` `CATEGORIES`, Planet = stages 0 to 2). | `new_world_dialog.gd:912` | none | "WORLD dock ▸ Planet ▸ 03 World structure" | S |
| B11 | "edit them in World ▸ World data (02 Extent & scale)" | New world ▸ MORE OPTIONS ▸ Generation, note | Sea level is under **Planet**; World data holds only readouts and the GeoJSON export. | `new_world_dialog.gd:936` | none | "WORLD dock ▸ Planet (02 Extent & scale)" | S |
| B12 | "A generation setting takes effect on Generate and has its own control, so a button would only duplicate it." | Edit ▸ Search… and Quick bar ▸ Customise; all forms | 41 offered settings have no control in the WORLD dock and 35 have none anywhere (list under C1). | `command_index.gd:313` | see C1 | Say it only when `_param_control(key)` exists | S |
| B13 | "Settlement placement is not a separate pass:" | CIVIL ▸ Populate, first note, directly above the button Auto-populate world | `lib.rs:11259 civ_populate` is exactly that separate pass. The note also sends village seeding and the recovery phase to "File ▸ New world ▸ Generation"; both now sit under "Settlements & people", and "urban layouts" has no control there at all. | `civilization_workspace.gd:2325` | none | Replace by one sentence: "Generate places settlements; Auto-populate places them again on the same land." | S |
| B14 | "No sculpt editor for this world -- a loaded save has no draft session, only a freshly generated world does." | WORLD ▸ Terrain and WORLD ▸ Biomes | A reopened project gets both editors (`project_bridge.rs:5227-5282`). Only a legacy .zip or a project saved before 2026-09-24 has none; the tool bar and right dock say this correctly. | `world_workspace.gd:3203`, `world_workspace.gd:4608` | none | Use the tool bar's sentence | S |
| B15 | "a world opened from a project file has no rivers to select at all" | WORLD ▸ Hydrology ▸ River entities (a 1 100-character note), and Inspect ▸ River when empty | A project keeps its channels (`substrate.rs` stores `channel_receiver.i32` and `channel_mask.u8`) and `lib.rs:15986 rivers_now` reads them. Only legacy saves lack rivers. | `infrastructure_workspace.gd:1447`, `right_dock.gd:5073` | none | Remove the note; in the right dock say "a legacy .zip save" | S |
| B16 | "A world opened from a file -- a .zip save or a reopened project -- carries none of the tectonic fields these are derived from" | File ▸ Export ▸ World Data ▸ Channel atlas | Shown when there is **no world at all** (`gen := has_world`), so it explains the wrong case; and a reopened project does work (`export_raster.rs:2074` needs `WorldSource::Generated`, which it is). | `data_manager_window.gd:2794` | none | "Generate or open a world first." | S |
| B17 | "Both exports produce one stored (uncompressed) .zip." | File ▸ Export ▸ Maps ▸ OUTPUT ▸ Packaging | The lit choice beside this tip is labelled **".ctl"** (`data_manager_window.gd:3405`), the project extension, but the file written is a .zip (`_pick_destination`, filter "zip"). A reader expects a project. | `data_manager_window.gd:482` | none | Label the segment ".zip" | S |
| B18 | "with a visibility switch each and no slot in it to order" | CARTO ▸ Layers, "Not built" note | Labels and icons have **no** switch: `LIVE_LAYERS` (`cartography_workspace.gd:91`) and `viewport_host.gd:4114 set_layer_visible` have neither id. | `cartography_workspace.gd:907` | no row; row R4 below | Correct the text; the two switches are row R4 | S (text), S (switches) |
| B19 | "Not available at a single cell -- travel cost only has meaning for an actual journey" | Right dock ▸ Sample ▸ Route cost | The engine has a cost per cell and draws it: Layers ▸ Travel cost (`sample_bridge.rs`, `build_travel_cost`); "Why here" prints it for settlements. | `right_dock.gd:3632` | none | Remove the row, or point to the Travel cost layer | S |
| B20 | "Hotkeys 1-8 select the first eight available views." | CARTO ▸ Layers ▸ Data overlays… tip | Only while the Layers popover is open (`layers_popover.gd:907 _input` returns when hidden). | `cartography_workspace.gd:734` | none | Add "while the popover is open" | S |
| B21 | "pushed by Sculpt ▸ Commit to map and by Carve fjords, and is cleared by every Generate" | Edit ▸ Undo, tip with an empty stack; the desktop Undo square repeats it in part | Undo also covers Erode, rock paint, assistant edits, labels, icons, pins, landmark names, deleted ways, city-state promotion, looks and settings (`erode_bridge.rs:274`, `lib.rs:18987`, `annotation_bridge.rs`, `undo_group.gd`). | `menus.gd:2137`, `dcc_shell.gd:2960` | none | "Nothing to undo yet." | S |
| B22 | "Right-click the destination ▸ Journey to here" | CIVIL map card and status line, also on tablet and phone | Touch has no right click; the card opens by holding. | `civilization_workspace.gd:1177`, `civilization_workspace.gd:1235`, `civilization_workspace.gd:1127` | none | On touch: "Hold the destination" | S |
| B23 | "Open the world data tables: settlements, factions, ways and more, sortable." | Assistant, action card and what the model is told | The window has Settlements, Provinces and Economy and no sortable headers (`world_data_window.gd:226-228`, `:105`). | `actions.rs:612` | OUTSTANDING "Action catalogue: review the `unreviewed` rows" | Correct the text | S |
| B24 | "Open the table of places: settlements and landmarks." | Assistant, action "Places…" | Opens the CIVIL dock's Settlements category, which lists no landmark (`menus.gd` `ID_PLACES`). | `actions.rs:591` | same row | Correct the text | S |
| B25 | "Those icons are drawn here too, but only while an asset pack is loaded" | CARTO ▸ Style ▸ Look, note under the presets | Automatic placement draws procedural glyphs without a pack; `cartography_workspace.gd:4243` says so. | `render_workspace.gd:1616` | none | Remove the sentence | S |

## E. The text says "not built", but it is built (14)

| # | Text (verbatim part) | Where the user sees it | What really happens | Text at | Row or ruling | Proposal | Size |
|---|---|---|---|---|---|---|---|
| E1 | "Rivers are not named: a name made up here would appear nowhere else in the world." | Right dock ▸ River ▸ Name, always "—"; all forms | Rivers **are** named and the name is drawn on the map. `lib.rs:15963 river_at` even returns `name` in the very record this panel shows; the panel prints a fixed "—". On for new worlds (`params.rs:304 name_unnamed_kinds`). The cross-section list says the same and the context card title leaves the name out. | `right_dock.gd:5092`, `right_dock.gd:6586`, `infrastructure_workspace.gd:1447` | Rulings FZ item 5, JW, IT | Show `_river["name"]`; "—" only when the key is absent | S |
| E2 | "Pins cannot be placed yet." | CIVIL · INSPECT row of the tool options bar, after switching to CIVIL; all forms | Pins are built: CARTO ▸ Pins (P), `poi_bridge.rs:125 poi_add`. | `app.gd:3962` | none | Remove the sentence | S |
| E3 | "Only raise, lower and smooth in this release; painting colours comes later." | Preferences ▸ Assistant, "Edit actions" | Ridge, cliff, canyon, mesa, volcano **and** paint are offered and applied (`edit_actions.rs:1042-1047`; `llm_edit.gd` paint branch). | `llm_settings_window.gd:112` | OUTSTANDING "Region edits" does not say so | Correct text and label | S |
| E4 | "there is no way to open it already showing this specific route." | CIVIL ▸ Travel, tip of every route row; the same excuse on Open Journey Planner | `app.gd:8606 open_journey_planner_with_route` exists and four other places use it. The row calls the plain opener. | `infrastructure_workspace.gd:1599`, `infrastructure_workspace.gd:2027` | none | Call it with the row's index and shorten the tip | S |
| E5 | "(Cave reads the karst model, which is off in this app)" | CIVIL ▸ Landmarks, limit word "no terrain" and its funnel | Karst is on for new worlds (`params.rs:388 geology_karst = true`, Ruling IU item 1); older worlds have it off. | `civilization_workspace.gd:5639` | Ruling IU item 1 | "which older worlds do not have" | S |
| E6 | "No erosion process reads it yet." | Right dock ▸ Sample ▸ Rock (surface) | River carving width and karst read the rock (`params.rs:388-389 geology_karst`, `geology_carve` on). The other landform processes do not (`geology_processes = false`). | `right_dock.gd:326` | Ruling IU item 1; GF rows | Remove the sentence | S |
| E7 | "no asset-pack sprite reaches a Godot draw call yet" | Place editor ▸ Overview ▸ Traits | Pack art is drawn since 2026-09-22 (`viewport_host.gd:3996 set_trait_art_resolver`). | `place_editor_window.gd:2517` | owner ruling 2026-09-22 | Remove the note | S |
| E8 | "free timeline events (a founding, a coronation) have no store yet" | CIVIL map card ▸ Add event to timeline here, tip | A founding year can be set (right dock ▸ Edit; Place editor), and dated events are written in the place's note (Place editor ▸ Political history ▸ Add event) and drawn on the strip. | `civilization_workspace.gd:1123` | Ruling AM; Ruling GD | "For other events use Place editor ▸ Political history ▸ Add event." | S |
| E9 | "it has no summary of who held each place over time" | CIVIL ▸ Territories, section "Not built" | Place editor ▸ Political history and Factions ▸ History are that summary. | `civilization_workspace.gd:2550` | none | Remove the section, add a link to Factions ▸ History | S |
| E10 | "the 3D view draws terrain since 3D-2 but has no picking or measuring in it until 3D-5" | Measure bar, tip on "measurements answer how far" (desktop, tablet) | 3D-5 is built: Measure works in 3D (`viewport_host.gd:2326`; `global_tools.gd:918` blocks other tools, not Measure). | `tool_bar.gd:1488` | STATUS "3D-5: picking and the read-only tools" | Remove the tip | S |
| E11 | "not imported -- this build has no hand-placed point-of-interest record" | Opening a legacy .zip, import notes | Pins are that record (`poi_bridge.rs`). | `legacy.rs:412` | no row; row R5 below | Correct the text; importing them is row R5 | S (text), M (import) |
| E12 | "the inline town-layout thumbnail -- no layout renders at icon size yet" | Place editor, footer on **every** tab | The right dock's City layout draws the small plan. On the same page the City Viewer tip claims "The small thumbnail already shown in this panel", which this editor does not have: two texts that contradict each other. | `place_editor_window.gd:2762`, `place_editor_window.gd:2730` | Ruling on S-04 approves the dock's thumbnail | Remove both sentences | S |
| E13 | "Not built yet: each workspace keeps its own selection" | Edit ▸ Previous / Next selection | **Never shown.** The host has every method and registers all ten modules (`app.gd:1213`, `:1356`; `context_modules.gd` `SPECS`), so the `_todo` branches cannot run. Two name rows that are gone. | `menus.gd:1614` | MENU_FUNCTION_AUDIT X-15 (confirmed there) | Delete constants and branches | S |
| E14 | "Not built yet: the right dock shows one thing at a time and has no tabs." | Window ▸ Context panel ▸ Inspect, Note, Ask, Pin, Follow, Reset and the ten modules (seven texts and `CTX_MODULE_TODAY`) | **Never shown.** The host has every method and registers all ten modules (`app.gd:1213`, `:1356`; `context_modules.gd` `SPECS`), so the `_todo` branches cannot run. Two name rows that are gone. | `menus.gd:8185` | MENU_FUNCTION_AUDIT X-15 (confirmed there) | Delete constants and branches | S |

## D. Names something removed or renamed (9)

| # | Text (verbatim part) | Where the user sees it | What really happens | Text at | Row or ruling | Proposal | Size |
|---|---|---|---|---|---|---|---|
| D1 | "are one switch here: the Rivers row under Layers" | CARTO ▸ Layers, "Not built" note | There is **no Rivers row**; it was removed on purpose (`cartography_workspace.gd:91 LIVE_LAYERS`). | `cartography_workspace.gd:923` | owner 2026-12-15: "Rivers cant be off" | Remove the note | S |
| D2 | "Line width, colour, casing and dashes per way class are Cartography ▸ Roads & routes" | CIVIL ▸ Routes & ways ▸ Where the style lives | The place is CARTO ▸ Feature style ▸ Ways, and only width and opacity for all ways together can be set. Colour, casing and dashes cannot. | `infrastructure_workspace.gd:1049` | R13 | Correct to "Width and opacity: CARTO ▸ Feature style ▸ Ways" | S |
| D3 | "Political display" | Layers popover, foot note and row tips; CIVIL ▸ Territories ▸ Generate provinces | The section is CARTO ▸ Layers ▸ Political layers. | `layers_popover.gd:453`, `layers_popover.gd:603`, `civilization_workspace.gd:2508` | Ruling L renamed it | Rename in three texts | S |
| D4 | "Raise it in Cartography - Terrain appearance - Colour relief" | Right dock ▸ Layers (CARTO), note and row tip | The category is gone; the slider is CARTO ▸ Colours ▸ Colour relief. | `right_dock.gd:3336`, `right_dock.gd:3378` | Ruling L | Correct the path | S |
| D5 | "undo it with Data > Name styles > Undo rename all" | History and status line after Rename all | The menu is Records. | `name_style_bridge.rs:532` | Ruling IK | Correct the path | S |
| D6 | "then hands the .zip to another app" | File ▸ Share project…, and seven texts that say "the project .zip" or "the world .zip" | Projects are .ctl files (`app.gd:6405`; `open_project_dialog.gd:1516`). | `menus.gd:1234`, `menus.gd:6526`, `menus.gd:6709`, `menus.gd:7498`, `render_workspace.gd:3238`, `render_workspace.gd:3550`, `data_manager_window.gd:723`, `llm_settings_window.gd:110` | none | Say "project file" | S |
| D7 | "See docs/research/collapse-timeline-dynamics.md." | CIVIL ▸ Timeline ▸ Simulate, tip | That file is not in the app; in the repository it is archived. | `civilization_workspace.gd:8412` | none | Remove the sentence | S |
| D8 | "set in Faction roster ▸ Tariffs" | CIVIL ▸ Economy, section "Not built"; "Faction Roster" also in three CIVIL texts | The window is called Factions; tariffs are on its Economy tab. | `infrastructure_workspace.gd:1109` | none | "Factions ▸ Economy ▸ Tariffs" | S |
| D9 | "Every one of the 219 packages in Cargo.lock was enumerated and checked (of which 16 are this project" | Help ▸ Credits | `Cargo.lock` holds 262 packages, 20 of them ours. The licence claim is older than the dependency list. | `credits.gd:84` | no row; row R6 below | Redo the licence count, or drop the numbers | S |

## C. There, but not reachable on that form (8)

| # | Text (verbatim part) | Where the user sees it | What really happens | Text at | Row or ruling | Proposal | Size |
|---|---|---|---|---|---|---|---|
| C1 | "This parameter has no control in the dock." | Edit ▸ Search… and the MENU search: pick one of 41 listed generation settings; all forms | Search offers the setting, then only says this. 35 have no control on any screen: `rough_routing`, `basin_routing`, 13 `urban_*`, `name_unnamed_kinds`, `geology_model`, `geology_processes`, `relief_model`, and 16 `civ.*` such as City-states, Borders follow terrain, Sea lanes, Founding year. Six have a home elsewhere that is not named (GPU; four New world switches; the garrison dial). Cause: `command_index.gd` `_add_parameters` lists every `offered` key, while the dock builds only `STAGES` (`world_workspace.gd:121-186`). | `world_workspace.gd:2354` | no row: R33 | **Owner:** a "Generation switches" section for them, or leave them out of Search. For the six: open their real home | M, or S |
| C2 | "⌫ drops the last, Esc clears the chain" | Measure on **tablet and phone** (also the lasso: "⌫ drop last, Esc clear") | No key on glass and no button for it; only Clear (`_measure_drop_last` and `_lasso_drop_last` are reached only by the Backspace handler). | `global_tools.gd:52`, `civilization_workspace.gd:2244`, `tool_bar.gd:1532`, `right_dock.gd:6005` | MENU_FUNCTION_AUDIT G-2; no row: R34 | An "Undo point" chip on both tools; on touch leave the keys out | S |
| C3 | "Right-click the row to reset to the engine's default" | WORLD dock, every setting; **tablet and phone** | `world_workspace.gd:2647 _wire_row_reset` tests only the right mouse button. | `world_workspace.gd:2442` | no row: R35 | Hold to reset on touch | S |
| C4 | "Creation-time only · your look is kept. (Hover for why.)" | New world on the **tablet** | There is no hover on a tablet, so the reason cannot be read. | `new_world_dialog.gd:969` | none | On touch show the two sentences | S |
| C5 | "Ctrl-click adds to the selection, Shift-click takes the range." | Edit ▸ Cut and Copy when greyed; **tablet and phone** | No such keys on glass; more than one label or icon cannot be selected there. | `menus.gd:2596` | none | On touch: "Tap an icon or a label first." | S |
| C6 | "⇧ drag spine to trim · ⌥ click isolates a stage" | Journey planner, options row; **tablet and phone** | Both need a keyboard. "Isolate stage" has a button in the inspector; trimming has no other way. | `journey_planner_view.gd:4102`, `journey_planner_view.gd:2779` | no row: R36 | Hide on touch, or add a Trim button | S |
| C7 | "⇧-click ranges · Ctrl-click adds" | Asset library, **tablet** (left out on the phone on purpose) | As above. | `asset_library_window.gd:2734` | none | Leave out on every touch form | S |
| C8 | "There is no in-app manual. The documents live in the project folder" | Help ▸ Documentation, disabled in an installed copy and always on Android | By design (`menus.gd` `_docs_dir`). For a user the row promises documentation that he can never open. | `menus.gd:8602` | MENU_FUNCTION_AUDIT X-10; no row: R37 | **Owner:** leave the row out where it cannot work, or ship a short manual | S, or L |

## A. The function does not exist (38)

| # | Text (verbatim part) | Where the user sees it | What really happens | Text at | Row or ruling | Proposal | Size |
|---|---|---|---|---|---|---|---|
| A1 | "It does NOT speed up panning: nothing reads the atlas at draw time yet, so the deep-zoom layer still synthesises every tile it draws." | WORLD ▸ Generate ▸ Finalize: Bake depth, Bake ALL levels & finalize, Clear this world's atlas; Preferences ▸ Tiles & LOD ▸ Atlas cache (Refine detail, Export, Import, Clear, Size cap), Tile size, LOD levels | True, and that is the problem: about ten controls and a UI-blocking bake for files no screen ever reads (`lib.rs:21035` doc of `atlas_tile_png`: "the bake is write-only"). The only effect is that the world is locked. Exported pyramids are synthesised too. | `world_workspace.gd:1509`, `menus.gd:8763` | no row: R7 | **Owner:** build the reader, or remove the group. Until then one sentence: "Baked tiles are not used by the map yet." | L (reader), M (remove) |
| A2 | "The engine does not read tilt yet, so this changes nothing visible until it does." | Preferences ▸ Stylus ▸ Tilt shapes the brush (touch forms) | True: `paint_bridge.rs` and `sculpt_bridge.rs` take `tilt: None` outside tests; only the setting is stored (`dcc_settings.gd:998`). | `menus.gd:4421` | OUTSTANDING, Held: "SH-5's Rust half" | Remove the switch until SH-5's Rust half is built | S |
| A3 | "they record which layer you want; no layer renders yet" | Timeline strip ▸ More ▸ LAYERS: Climate, Population, Economy, Politics, Infrastructure, Warfare; all forms | True: `tl_layers` is only stored (`dcc_shell.gd:7318-7337`), no draw path reads it. The collapsed strip's tip still advertises "the six simulation layers". | `dcc_shell.gd:6834`, `app.gd:4171` | Ruling IK: "the timeline layer toggles stay"; no row: R8 | Keep, as ruled. Take the six layers out of the two tips; plain note: "Saved, but not drawn yet." | S (text), L (build) |
| A4 | "Inert in this build: geological age scales only the landform processes that read the rock column" | WORLD ▸ Hydrology ▸ 06 Erosion ▸ Geological age: a greyed dial with a paragraph of engine text | True: `geology_processes` is off (`params.rs:373`). | `erode_bridge.rs:412` | OUTSTANDING, Blocked: GF-8 "still off" | Hide the row while the processes are off | S |
| A5 | "No effect on journeys yet: vehicles are saved and checked, but the journey planner does not use them." | Story ▸ Travel library… ▸ Vehicles, a whole tab | True: `travel_bridge.rs` feeds animals and vessels to the planner; its `vehicles` set is only stored and validated. | `travel_library_window.gd:917` | no row: R9 | Keep the text; build the vehicle resolver | M |
| A6 | "MARKDOWN VAULT" | File ▸ Export ▸ Maps, vault block: three dead check boxes "Two-way sync (write place notes back)", "Link labels to notes in GeoJSON", "Include front-matter as properties" | All three have an empty handler (`:3530-3533`). | `data_manager_window.gd:3478`, `data_manager_window.gd:474` | no row: R10 | Remove the three boxes and `VAULT_NOTE`; keep Re-scan, Change folder and Unlink | S |
| A7 | "Tiles carry elevation (RG16) and, with visual tiles on, a hillshade computed from the tile's own heights -- nothing else." | Same pane, LAYERS INCLUDED: "Political tint", "Labels & icons", "Rivers & coastlines" | Empty handlers (`:3377-3379`). | `data_manager_window.gd:445` | no row: R11 | Remove the three boxes; one line: "Tiles show terrain only." | S |
| A8 | "No export-preset store exists" | Same pane, chip "Save as preset"; also "Emit style.json + attribution", "Write world file (.wld + .prj)", "Skip all-ocean tiles" (twice), Packaging "folder" and "MBTiles", CRS "EPSG:3857" and "EPSG:4326" | All dead (`func(): pass`, `:3280`, `:3329`, `:3344`, `:3362`, `:3408`, `:3418`, `:3628`). The heightmap and GIS panes add dead TIFF, JSON and CSV chips (`:1819`, `:1826`). | `data_manager_window.gd:454`, `data_manager_window.gd:413`, `data_manager_window.gd:420`, `data_manager_window.gd:482` | OUTSTANDING row on `BUILD_ANSWERS.md` §3 (owner to approve the pane's pictures); no row: R12 | **Owner:** remove them all, or keep greyed out with one short sentence each | S |
| A9 | "Per-class colour, casing, dash pattern and route glow" | CARTO ▸ Feature style, section "Not built" (also border line width and style) | True. | `cartography_workspace.gd:877`, `cartography_workspace.gd:866` | no row: R13 | Remove both notes; keep the Contested borders button above them | S |
| A10 | "Declutter budget  ·  still not built" | CARTO ▸ Layers, sections "Not built" and "Partly built" (six long notes) | The gaps are true (no per-layer zoom range, no annotation budget, no population-density layer); the prose is a development log. Two of the notes are wrong as well: D1, B18. | `cartography_workspace.gd:955`, `cartography_workspace.gd:946`, `cartography_workspace.gd:974` | no row: R14 | Remove both sections | S |
| A11 | "Of the ramp editor: stop duplicate, an absolute elevation domain, and Auto Fit / Auto Breakpoints." | CARTO ▸ Colours, section "Still owed" (four notes) and the "Not bound" note under Rendering - advanced | True as gaps. "Rename and delete a saved look" is a real lack a user meets: a saved look can never be removed in the app. | `render_workspace.gd:3953`, `render_workspace.gd:3971`, `render_workspace.gd:3959`, `render_workspace.gd:2695` | no row: R15 | Remove the section; build rename and delete of looks | S (text), S (looks) |
| A12 | "Brush shape (8 shape chips, Import brush, a hand-drawn falloff curve), Stroke & grid" | WORLD ▸ Terrain (Sculpt), section "Not built" | True: no such mode in `sculpt_bridge.rs`. | `world_workspace.gd:3672` | no row: R16 | Remove the section | S |
| A13 | "Would let you move the river's course by hand." | Right dock ▸ River ▸ Actions, dead buttons **Edit geometry** and **Analyse catchment** | Empty handlers (`right_dock.gd:5194`). "Show catchment" and "Trace downstream" do exist on the map card (`world_workspace.gd` `_catchment_river_ctx`). | `right_dock.gd:5183`, `right_dock.gd:5189` | no row: R17 | Remove Edit geometry; turn Analyse catchment into "Show catchment" | S |
| A14 | "Would hold the previous ramp for an A/B toggle. Not available yet." | Right dock ▸ Ramp ▸ Actions ▸ Compare | Dead button (`:8310`). | `right_dock.gd:8312` | MENU_FUNCTION_AUDIT X-6; no row: R18 | Remove the button; undo already flips between two ramps | S |
| A15 | "— 3 canvas options unbuilt" | Measure ▸ Distance and Bearing, words in the options row (desktop, tablet) | A label about a drawing the user never saw. | `tool_bar.gd:1545` | MENU_FUNCTION_AUDIT X-8; no row wanted: nothing is lost | Remove | S |
| A16 | "Wrap long names onto two lines (later)" | Records ▸ Label manager… ▸ Style ▸ Placement; tip "LM-7, a later milestone: not built yet." | Dead check box (`:1356`). | `label_manager_window.gd:1356`, `label_manager_window.gd:1359` | Ruling JK; OUTSTANDING "LM-7 (wrapping) later" | Remove the box until LM-7 | S |
| A17 | "No weight field on LabelTypography or MapLabel" | CARTO ▸ Labels ▸ Role defaults ▸ Weight, a dead row | True. | `cartography_workspace.gd:3550` | OUTSTANDING "the dock's Weight row is still a dead row" | Remove the row | S |
| A18 | "Diplomacy: not built." | Factions ▸ Relations; CIVIL ▸ Relationships ▸ "Not built"; CIVIL ▸ Timeline ▸ "Not built" (three texts for one gap) | True: standing is derived, no treaty, alliance, vassalage or war store. | `faction_roster_window.gd:1237`, `civilization_workspace.gd:7928`, `civilization_workspace.gd:8372` | no ruling found; no row: R19 | **Owner:** keep one short sentence on Relations, or none; remove the other two | S |
| A19 | "Not built: hand-written political entries." | Factions ▸ History; Place editor ▸ Political history ("Manual political entries") | True. | `faction_roster_window.gd:2019`, `place_editor_window.gd:1033` | no ruling found; no row: R20 | Remove both | S |
| A20 | "Not built: a faction emblem." | Factions ▸ Identity | True: the banner is a fixed drawing. | `faction_roster_window.gd:1207` | no row: R21 | Remove | S |
| A21 | "Not shown in this window: the Power breakdown's four remaining axes" | Factions, section "Not built"; the same in CIVIL ▸ Economy ▸ By faction | True, and cheap to end: the numbers exist (`cartalith-civ/src/lib.rs:3549 tax_income`, `:3482` five-axis power). | `faction_roster_window.gd:4113`, `civilization_workspace.gd:3653` | no row: R22 | Build the rows and drop the texts | S |
| A22 | "Province totals are not shown yet: the map knows which province each settlement lies in, but nothing adds them up." | CIVIL ▸ Settlements ▸ Totals | True. | `civilization_workspace.gd:3509` | no row: R23 | Build the sum | S |
| A23 | "Not available here, each for a stated reason: Category (settlement ↔ pin)" | Place editor, footer on **all six** tabs; names a function of the old app "Connect to road network" | True for four of five items, see E12 for the fifth. | `place_editor_window.gd:2762` | MENU_FUNCTION_AUDIT X-14; no row: R24 | Remove the footer | S |
| A24 | "Not available, each for a stated reason: two-way sync and an Obsidian plugin" | Markdown vault window, footer | The first sentence names two gaps; the other five are the history of the note itself. | `vault_window.gd:6170` | left out by design | Remove the footer | S |
| A25 | "Never available: velocity erosion does run" | Layers popover: three greyed views (Velocity, Pop density, Site profile) | True (`sample_bridge.rs:769`, `:831`, `:841`). | `layers_popover.gd:79`, `layers_popover.gd:97`, `layers_popover.gd:106` | Pop density: R14; Velocity and Site profile: no row: R25 | Remove the three rows | S |
| A26 | "Not available -- drawing an elevation profile across the row would need" | Right dock ▸ Sample ▸ E–W profile, a row that never has a value | True; Measure ▸ Cross-section gives the profile. | `right_dock.gd:3640` | none wanted | Remove the row | S |
| A27 | "Not available -- this region's data does not include an elevation range." | Right dock ▸ Ecoregion: Elevation band, Mean temp, a second climate row, Soil · drainage: four rows that never have a value | True. | `right_dock.gd:7608`, `right_dock.gd:7612`, `right_dock.gd:7622` | no row: R26 | Remove the four rows | S |
| A28 | "Not scored -- this world's settlement-siting model has no separate defensibility measure." | Right dock ▸ Settlement ▸ Defensibility, always "—" | CIVIL ▸ Military does show "defence n%" for the same place (`civilization_workspace.gd:7352`). | `right_dock.gd:3823` | none | Show that figure here | S |
| A29 | "Placement reads suitability and faction, not types -- this needs a generation-side hook that does not exist." | Settlement types: dead rows "Placement rules" and "Name pool" | True. | `settlement_types_window.gd:313`, `settlement_types_window.gd:305` | no row: R27 | Remove both rows | S |
| A30 | "No shared or remote project concept exists in this port" | File ▸ Open project… ▸ chip Shared (desktop, tablet) | Dead chip (`:660`). | `open_project_dialog.gd:670` | none wanted | Remove the chip | S |
| A31 | "Tags are added in batch; removing one is not available yet." | Asset library ▸ Tags | True: `lib.rs:27384 as_batch_tag` only adds. | `asset_library_window.gd:3949` | no row: R28 | Build removing a tag; until then keep this sentence | S |
| A32 | "Dropping a file from outside the app onto a slot does not work yet" | Asset library, hint under the grid | True. The Name styles and Open project windows do take dropped files. | `asset_library_window.gd:2723` | no row: R29 | Build it, or drop the sentence | S |
| A33 | "there is no switch yet to apply it during generation" | WORLD ▸ Planet, note; the Layers tips of Geoid and Tides say "carries no geoid knobs yet", "no moon roster yet" | True. | `world_workspace.gd:142`, `sample_bridge.rs:743`, `sample_bridge.rs:748` | no row: R30 | Short: "The geoid is a preview only." | S |
| A34 | "Not available yet: *flora* distribution as a species-level counterpart" | WORLD ▸ Ecology ▸ Not parameterised; right dock ▸ Ecoregion says it too | True. | `world_workspace.gd:1350`, `right_dock.gd:7636` | no row: R31 | Remove both notes | S |
| A35 | "Reprojection  ·  needs a decision" | WORLD ▸ World data ▸ Coordinate system | A design question put to the user. | `world_workspace.gd:1439` | covered by "Cartalith does not reproject" | Remove | S |
| A36 | "Neither is settable anywhere" | WORLD ▸ Hydrology ▸ 07 and WORLD ▸ Ecology, Resources ("Not parameterised") | Texts about dials that do not exist, one of them correcting its own earlier version. | `world_workspace.gd:175`, `world_workspace.gd:183`, `world_workspace.gd:187` | none wanted | Remove the three notes | S |
| A37 | "Not built: trade that changes over time." | CIVIL ▸ Economy, section "Not built" | True. | `infrastructure_workspace.gd:1109` | no row: R32 | Remove the section (its first half is help: move it to the Tariffs block) | S |
| A38 | "nothing can be marked DM-only one place or label at a time yet" | File ▸ Export ▸ Player map… tip and dialog | True, useful, and it warns of a real leak. | `menus.gd:3600`, `export_dialog.gd:156` | LARGE_ITEM_RULINGS "a per-item DM-only mark" (Story menus §8, held by Ruling EA item 7) | **Keep** the text; drop "yet" | S |

## F. Written for a developer

The five earlier copy passes (`cartalith-native/docs/evidence/ui-copy-2026-10-26/COPY_CHANGES.md`) removed ruling and document names from many surfaces; these are left. The worst, then the full list by line.

| # | Text (verbatim part) | Where | Text at | Proposal |
|---|---|---|---|---|
| F1 | "Synchronous: an 8K export is seconds of work and the window will not repaint while it runs." | File ▸ Export ▸ World Data, tip of the Export button; starts with "export_raster_png -> render::bake_rect, written with std::fs." | `data_manager_window.gd:2847` | "A large map takes a while; the window waits." |
| F2 | "Rivers cross as ENTITIES. WorldGen.get_rivers(min_order) returns one record per traced channel run" | WORLD ▸ Hydrology, 1 100 characters | `infrastructure_workspace.gd:1447` | remove (B15) |
| F3 | "A rooftop was a whole parcel until 2026-09-02; it is now buildBuildings' own footprint" | City viewer ▸ Stages, note | `city_viewer_window.gd:1464` | remove |
| F4 | "Named snapshots of the five region toggles in REGIONS above" | Window ▸ Layouts, tip ("restored for real since 2026-09-01") | `menus.gd:7478` | "Saved arrangements of docks and panels." |
| F5 | "Live since 2026-08-25, and this is its first consumer in either codebase" | Factions ▸ Identity ▸ Government, tip | `faction_roster_window.gd:2338` | "Sets how much of its surplus the state can use. Drives the armies." |
| F6 | "Live since 2026-08-25: farmersPerUrbanite" | Factions ▸ Identity ▸ Ag. technology, tip | `faction_roster_window.gd:3135` | one sentence |
| F7 | "Font now renders (since 2026-09-21)" | CARTO ▸ Labels, under the label form | `cartography_workspace.gd:4695` | remove |
| F8 | "Not the reference's Wetness slider, which this row was mislabelled as until 2026-09-03" | CARTO ▸ Relief & light, one of 48 help texts in `APPEARANCE_HELP` | `render_workspace.gd:1247` | rewrite the whole table, one or two sentences each |
| F9 | "The canvas's own principle: Information is passive and always running" | Measure bar, tip | `tool_bar.gd:1488` | remove (E10) |
| F10 | "The canvas gates this pair on 3D relief and disables it in 2D." | Right dock ▸ Measure ▸ Δ vertical, note | `right_dock.gd:6528` | remove |
| F11 | "A claim dab is an ungated circle -- civ_tools_bridge::CivTools::paint_at pushes no coastline mask" | Right dock ▸ Territory, note | `right_dock.gd:8869` | "The brush also claims open water." |
| F12 | "SS2.1 offers off / 1 / 5 / 15 min and names 5 as the default" | File ▸ Autosave interval, tip | `menus.gd:1265` | remove the sentence |
| F13 | "The spec asks for 75 percent of the smallest active device" | Preferences ▸ Performance ▸ VRAM budget ▸ No cap | `menus.gd:5784` | "No limit." |
| F14 | "before today Walls and Age reached nothing at all" | CIVIL ▸ Military ▸ Fortifications, note | `civilization_workspace.gd:7331` | remove |
| F15 | "The owner's 2026-08-18 amendment" | Markdown vault ▸ Cartalith feedback, tip | `vault_window.gd:5178` | remove the first clause |
| F16 | "which is the reading the first build of this model used" | CIVIL ▸ Military ▸ Manpower (seven tips of 300 to 700 characters) | `civilization_workspace.gd:7771` | shorten all; "owner ruling, 2026-08-25" out |
| F17 | "see SEED_MAX's own comment" | New world ▸ Seed, tip | `new_world_dialog.gd:743` | "A whole number; the same seed gives the same world." |
| F18 | "see this file's STYLE_PRESETS" | CARTO ▸ Style ▸ Look, note | `render_workspace.gd:1616` | remove the sentence |
| F19 | "GRID HEIGHT IS A CALL ARGUMENT, NOT A PARAMETER" | WORLD ▸ Planet ▸ 02, note | `world_workspace.gd:146` | "Set in File ▸ New world." |
| F20 | "Scoria cones sized for the grid (Ruling CX)" | WORLD ▸ Geology ▸ 05: ten switch **labels** carry a code: (VA-5), (VA-6) five times, (Ruling CX) twice, (Ruling DB), (v2.57 blur) | `params.rs:1173` | remove the codes from the ten labels |
| F21 | "build_wind_throw_field(): prevailing wind speed x closed-canopy density x slope exposure" | Layers popover: 33 of the views' tips open with a function name | `sample_bridge.rs:851` | one plain sentence each |
| F22 | "Confirmed in this build." | Phone ▸ Gesture reference, under each of ten gestures | `phone_menu.gd:1959`, `phone_menu.gd:1964`, `phone_menu.gd:1968`, `phone_menu.gd:1971`, `phone_menu.gd:1975`, `phone_menu.gd:1980`, `phone_menu.gd:1984`, `phone_menu.gd:1988`, `phone_menu.gd:1992`, `phone_menu.gd:1996` | remove the line |
| F23 | "This build of the app is missing the redo feature -- almost always because the native library is older than this shell. Rebuild it." | Redo square, only with an old library | `dcc_shell.gd:2972` | "Redo is not available." |

**Full list by pattern, 276 texts** (a date, "the reference", an HTML id, "this port", "canvas", "v3", "milestone", "this build", or a code name in a text over 25 characters; the diagnostic report, credits and shaders left out). A pattern, not a verdict: a few are harmless. Size of the rewrite: M.

- `render_workspace.gd` 37: 78, 1223, 1227, 1234, 1236, 1237, 1238, 1244, 1246, 1247, 1267, 1268, 1269, 1272, 1273, 1274, 1275, 1276, 1277, 1278, 1284, 1467, 1551, 1554, 1616, 2695, 3550, 3722, 3737, 3862, 3887, 3899, 3907, 3912, 3953, 3959, 3971
- `right_dock.gd` 32: 307, 309, 340, 346, 352, 2691, 3569, 3653, 3817, 4425, 4462, 4464, 4468, 4488, 4841, 5243, 6025, 6047, 6082, 6180, 6371, 6388, 6395, 6398, 6528, 6567, 7772, 8025, 8098, 8869, 8910, 8924
- `data_manager_window.gd` 24: 405, 490, 493, 517, 673, 719, 721, 1721, 1866, 2072, 2744, 2747, 2791, 2847, 3272, 3281, 3330, 3352, 3390, 3412, 3415, 3624, 3625, 3923
- `civilization_workspace.gd` 24: 1434, 1450, 2325, 2379, 2499, 2598, 2612, 3074, 3129, 3160, 3202, 3644, 3814, 4143, 4409, 5059, 5826, 6592, 7293, 7331, 7498, 7511, 7817, 7928
- `world_workspace.gd` 23: 146, 152, 175, 247, 962, 985, 1200, 1231, 1237, 1367, 1414, 1908, 1922, 1924, 1926, 1928, 1930, 1954, 2027, 3059, 3800, 4676, 4713
- `menus.gd` 15: 292, 862, 863, 865, 866, 868, 872, 2532, 2534, 5320, 6038, 6234, 6994, 7478, 7998
- `new_world_dialog.gd` 15: 118, 778, 840, 864, 874, 910, 930, 933, 992, 996, 1020, 2312, 2351, 2426, 2459
- `cartography_workspace.gd` 15: 734, 765, 769, 812, 820, 829, 866, 877, 923, 936, 946, 955, 1700, 3805, 4695
- `place_editor_window.gd` 14: 1033, 1915, 2019, 2043, 2076, 2284, 2367, 2517, 2543, 2548, 2565, 2582, 2693, 2733
- `infrastructure_workspace.gd` 12: 1049, 1080, 1136, 1212, 1312, 1321, 1402, 1447, 1745, 1773, 1825, 1841
- `city_viewer_window.gd` 9: 1338, 1340, 1353, 1362, 1365, 1449, 1464, 1563, 1643
- `journey_planner_view.gd` 8: 1672, 1705, 1785, 1789, 5034, 5404, 5443, 5470
- `dcc_shell.gd` 6: 2972, 6620, 6672, 10780, 10783, 11279
- `faction_roster_window.gd` 6: 2338, 2511, 2909, 3022, 3135, 3488
- `engine_bridge.gd` 5: 626, 1349, 3583, 3586, 10170
- `tool_bar.gd` 4: 376, 386, 479, 1488
- `asset_library_window.gd` 3: 3619, 5337, 5342
- `vault_window.gd` 3: 5178, 5901, 5907
- `export_dialog.gd` 2: 89, 339
- `generation_rules_window.gd` 2: 279, 365
- `settlement_types_window.gd` 2: 300, 305
- `command_index.gd` 1: 901
- `dcc_widgets.gd` 1: 4817
- `label_manager_window.gd` 1: 1359
- `layers_popover.gd` 1: 430
- `llm_edit.gd` 1: 161
- `llm_facts.gd` 1: 49
- `llm_knowledge.gd` 1: 27
- `llm_place_facts.gd` 1: 103
- `open_project_dialog.gd` 1: 670
- `phone_menu.gd` 1: 1974
- `quick_bar_window.gd` 1: 1181
- `undo_group.gd` 1: 138
- `vault_saf_android.gd` 1: 123
- `view3d.gd` 1: 1429
- `view3d_gate.gd` 1: 310
- `sample_bridge.rs` 33 (layer tips): 703, 710, 714, 716, 720, 725, 734, 738, 743, 748, 753, 774, 776, 782, 783, 784, 788, 794, 796, 800, 805, 810, 815, 825, 827, 831, 836, 846, 851, 853, 857, 862, 867

**Known already:** the assistant's "Generate is locked ... under WORLD â–¸ Generate world" (`llm_assistant_window.gd:3073`) shows broken characters. A search for that kind of damage over the shell and all Rust sources finds only this one.

## G. Controls without any explanation (short list)

- `dcc_widgets.gd:5274` the ✕ that closes a confirm card (text only, no tooltip).
- `asset_library_window.gd:3489` the ☆ star is built without a tooltip; `_refresh_star` sets one only once a slot is chosen.
- `right_dock.gd` ramp: "+ add" and "reverse", no tooltip.
- `layers_popover.gd:114` search field: the hint is a tooltip only, so nothing explains it on touch.
- `cartography_workspace.gd` `LIVE_LAYERS`: the ten layer switches have no tooltip; "Landmark rejects (diagnostic)" needs one.
- `new_world_dialog.gd` preview: the switch PLATES / HEIGHT / LAND VS OCEAN is explained only by the picture.
- General: on tablet and phone **no** tooltip can be read (no hover), so for a finger every icon-only control is unexplained; see "Not certain" 1.

## Rows for `OUTSTANDING_WORK.md`

A search of `OUTSTANDING_WORK.md` for each subject found none of these. They are written here so that no text is removed before its row exists; this lane did not edit that file, because other lanes hold it. Section "After the refactor", none scheduled.

| Row | What is left | Size | Symbol |
|---|---|---|---|
| R1 | Clear the baked tiles of **all** worlds | S | `bake_bridge.rs` store; `menus.gd::_clear_caches`. Only if wanted; B2 corrects the label |
| R2 | A user switch for City-states (part of R33) | S | `civ.city_states` |
| R3 | Coastline as a GeoJSON layer | S | `geojson.rs`; the drawn coast exists (Ruling HV) |
| R4 | Visibility switches for Labels and Icons in CARTO ▸ Layers | S | `LIVE_LAYERS`, `viewport_host.gd::set_layer_visible`; the export dialog already has both |
| R5 | Import the points of interest of a legacy .zip as pins | M | `legacy.rs` `state.places`, `poi_bridge.rs` |
| R6 | Recount the dependency licences in Credits (262 packages, 20 own) | S | `credits.gd`, `Cargo.lock`, `PROVENANCE.md` |
| R7 | Baked atlas: draw from it, or remove bake, refine, atlas cache, tile size and size cap | L / M | `lib.rs::atlas_tile_png`, `viewport_host.gd::_build_lod_tile`. Only archived rows name it |
| R8 | Timeline: draw the six simulation layers | L | `dcc_shell.gd::TL_LAYERS`; Ruling IK keeps the toggles |
| R9 | Travel library vehicles drive the planner | M | `travel_bridge.rs` `vehicles`, a resolver like the vessels' |
| R10 | Vault export: note links in GeoJSON and tiles, front matter as properties | M | `data_manager_window.gd::_build_vault_block`. Two-way sync stays out by design |
| R11 | Exported tiles with political tint, labels, icons, rivers | M | `slippy_export_tiles`, `region_export_tiles`; the map-image export already draws overlays |
| R12 | Tile export extras: presets, MBTiles, folder, style.json, world file, skip ocean tiles; CSV and JSON tables | M | `data_manager_window.gd`; one row, taken apart when the owner asks |
| R13 | Way styles per class; border line width and style | M | `map_overlay.gd` `WAY_STYLE`; Feature style |
| R14 | Per-layer zoom range, annotation budget, population-density layer, trade-influence layer | M | `layers_popover.gd::GAP_LAYERS`; `estimate_regional_density_km2` already builds the density field |
| R15 | Saved looks: rename, delete, thumbnail. Ramp: duplicate a stop, absolute heights, auto fit. Grade: exposure per material | S / M | `render_workspace.gd::_build_look_presets`, `_build_ramp` |
| R16 | Sculpt: brush shapes, imported brush, drawn falloff curve, stroke editing, flip and rotate, flatten | L | `sculpt_bridge.rs` `FreehandMode` |
| R17 | River: edit the course by hand; sub-basins of a catchment | L | `right_dock.gd::_build_river` |
| R18 | Ramp: compare with the previous ramp | S | `right_dock.gd::_build_stops`; only if wanted |
| R19 | Diplomacy: treaties, vassalage, wars, change over time | L | `relations.rs`; needs a design first (who acts, on what clock, what it does to the map) |
| R20 | Hand-written political periods and their rule against derived ones | M | `faction_roster_window.gd::_build_history_manual_note`; needs a decision |
| R21 | Faction emblem from a picture or the asset library | M | `faction_roster_window.gd::_build_identity_paint_notes` |
| R22 | Show the four other power axes, tax, trade income, craft share | S | `cartalith-civ/src/lib.rs:3482, :3549` |
| R23 | Population per province | S | `civilization_workspace.gd::_fill_population` |
| R24 | Place editor: connect to road network; turn a settlement into a pin; economic importance; trade volume | M | `place_editor_window.gd::_build_footer` |
| R25 | Layers: water velocity, site buildability | M | `sample_bridge.rs:769, :841` |
| R26 | Ecoregion averages: height range, temperature, rain, soil | S | `right_dock.gd::_build_wildlife`; `wildlife.rs` |
| R27 | Settlement types that steer placement; a name pool per type | M | `settlement_types_window.gd` |
| R28 | Asset library: remove a tag | S | `lib.rs::as_batch_tag` |
| R29 | Asset library: drop files from outside onto a slot | S | `asset_library_window.gd`; `files_dropped` is used elsewhere |
| R30 | Geoid sea level during generation; moons as settings | M | `PlanetParams`; generation change, needs a ruling |
| R31 | Flora species lists | M | `wildlife.rs`; no source table exists |
| R32 | Trade that changes over the years | L | `trade.rs`; belongs with the timeline |
| R33 | 35 generation switches without a control | M | `command_index.gd::_add_parameters`, `world_workspace.gd::STAGES`, `params::NOT_OFFERED` |
| R34 | Undo-point button for Measure and Lasso on touch | S | `global_tools.gd::_measure_drop_last`, `civilization_workspace.gd::_lasso_drop_last` |
| R35 | Hold a WORLD setting to reset it (touch) | S | `world_workspace.gd::_wire_row_reset` |
| R36 | Trim a journey by touch | S | `journey_planner_view.gd` `_trim` |
| R37 | A short manual inside the app | L | `menus.gd::_help` |

Rows that exist already: LM-7 wrapping and the dead Weight row (Label manager row); tilt (Held, SH-5); Geological age (Blocked, GF-8); the data manager's approval (`BUILD_ANSWERS` row); the assistant's unreviewed actions; VTT, Split tiles, Alternate frames, Reduce working res, anti-aliasing (row "Unbuilt features that IA-3 (Q5) took out of the menus"; none shows in a menu any more).

## Not certain

1. **Tooltips on tablet and phone.** Most explanations here are tooltips. I found no code that shows one on touch, but did not run it. Settle: hold a control on the tablet form for two seconds.
2. **"0 m · bare rock" in every cell** (`right_dock.gd` `SAMPLE_FIELDS`, Regolith). Karst and carving are on now and both call `account_regolith`. Settle: sample a few cells of a new world.
3. **"Regenerate this world to get them back"** (right dock ▸ Why here, Water access). Recompute civilisation says it rebuilds the same explanations and is much cheaper. Settle: open a project, recompute, look at the panel.
4. **"generating a new world clears it"** (Journey planner ▸ save journey, tip). Regenerating the same world now keeps journeys (`regen_bridge.rs` `regen_lay_journeys`); whether the route list survives was not traced to the end.
5. **"Not undoable" on Clear territory, Auto-populate, Clear places, Clear ways.** No undo record was found at these calls, so probably true; the grouped undo was not run.
6. **Times in texts** ("about 1.0 s at 512², 1.6 s at 1024² and 4.2 s at 2048²", twice in CIVIL). Older than several world changes. Settle: measure again, or drop the numbers.
7. **The 156 setting help texts** (`param_catalogue.rs`, "Raise: … Lower: …"). Read, and compared with the switches they name; the direction of each effect was not tested.
8. **Pen texts** (tilt, double tap, slide, palm). They need the pen.

## What was covered, and how

- **Shell:** all 158 tracked scripts of the app (probes, `tools/` and add-ons left out). `extract_gui_texts.py` beside this file strips comments and joins split strings: 59 103 string literals, of which 12 718 can be seen by a user (about 591 000 characters). These were **read from first to last**, except the 480 joke lines in `loading_messages.gd` (searched for menu paths only) and the drawing data in `dcc_icons.gd`.
- **Scene:** `app.tscn` is the only app scene and holds no text.
- **Rust:** 28 374 literals in 398 files, 5 512 with words. Read: all setting labels and help, all layer names and tips, the assistant's action descriptions, and every sentence of 48 characters or more from the bridge, save, vault, asset, assistant and settlement code. **Not read:** shorter fragments of those crates, and the internal messages of terrain, climate, GPU and noise code. The Kotlin pen plugin holds no text of its own.
- **Tracing:** for every doubtful text the handler and the engine function were opened. Calls by name were covered through the list of all `#[func]`, `_has`, `has_method` and `_host_has` names; dead buttons through every `func(): pass`; signals through a connect and emit count (no user-visible action hangs on an unconnected signal).
- **Compared with** `MENU_FUNCTION_AUDIT.md`, `OUTSTANDING_WORK.md`, `STATUS.md` and `LARGE_ITEM_RULINGS.md` by searching for each subject. Where a table says "none" or "no ruling found", that is a search, not a proof.
- **Not done:** nothing was run. "Never shown" and "always disabled" come from the code.

**Prose in documents that this audit found false:** `MENU_FUNCTION_AUDIT.md` T-8 calls the row "Clear caches" correct because its path is; its later name "(all worlds)" is not. The comment at `right_dock.gd` `_build_river` ("a missing name generator") and at `context_broker.gd` `river_title` ("rivers are unnamed in this engine") are out of date with E1.
