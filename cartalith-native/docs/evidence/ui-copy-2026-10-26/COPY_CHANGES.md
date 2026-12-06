# UI copy pass, 2026-10-26

Before/after of the user-facing strings changed in this pass. Classification: SHORTEN (same meaning, fewer words), REMOVE (developer note deleted), REWORD (plain language). Detail that a user needs to make a safe choice was kept; long technical explanation lives in `LLM_ASSISTANT_SCOPE.md` s.6 and the code comments.

Rust (`cartalith-llm/src/error.rs`, `Display` of `LlmError`, shown in the panel): transport error -> "Could not reach the server"; provider error (HTTP n) -> "The server returned an error (code n)"; invalid API key/request/base URL -> "The API key / request / server address is not valid"; length cap -> "The reply was cut short by the reply length limit". The key is still scrubbed before display (unchanged `Scrubbed` type; tests `error_body_echoing_the_key_is_scrubbed` etc. pass).

| Surface | Before | After |
|---|---|---|
| Assistant settings | note": "The master switch. Off means nothing is sent. | note": "Off means nothing is ever sent. |
| Assistant settings | note": "Prose for a place, its story, or a Vault note, from Story ▸ Notes ▸ Assistant panel. Notes are written only on your click. | note": "Draft text for a place, its story or a note. Nothing is saved until you click. |
| Assistant settings | note": "Generation-setting proposals and view or layer commands (LLM-6): the model proposes, you review the card and press Apply; one Apply is one undo step and never regenerates. Also carries questions about the world and your notes. | note": "The assistant suggests settings, view and layer changes. You review each one and press Apply; one undo step reverses it. |
| Assistant settings | unavailable": "Not available in this build yet: edit actions (LLM-7) are not built. Grouped undo, which they need, exists. | unavailable": "Coming later. |
| Assistant settings | note": "This computer and your local network.", | note": "Models on this computer or your network.", |
| Assistant settings | note_phone": "This phone and your local network, such as a model server on your computer. | note_phone": "Models on this phone or your network. |
| Assistant settings | note": "Hosted endpoints on the internet. | note": "Models run by a company on the internet. |
| Assistant settings | note": "Needed for setting proposals and for questions: the model is shown the current value of each setting it asks about, and can read whole-world figures (sea level, land fraction, elevation percentiles, mean rainfall and temperature, productivity) and up to 8 single map cells. Reading changes nothing. | note": "Lets the assistant see your current settings and world-wide figures such as sea level and rainfall. It only reads. |
| Assistant settings | note": "Excerpts of the notes that match your request, never a whole note unasked and never a note you marked private (dm or private in its properties, the tag dm-only or secret, or a DM, Private or Secrets folder). | note": "Short excerpts of notes that match your request. Notes marked private, dm-only or secret, or kept in a DM, Private or Secrets folder, are never sent. |
| Assistant settings | note": "The facts the app holds about this world that match your request: names, populations, who owns what, trade partners, faiths, history. World data has no private marker: everything in it is sent as found. | note": "World facts that match your request (names, populations, trade, faiths, history). World data has no private marker, so everything found is sent. |
| Assistant settings | Search before asking (automatic: on for a local model) | Search first (automatic for local models) |
| Assistant settings | Search before asking (always) | Search first (always) |
| Assistant settings | Do not search before asking | Do not search first |
| Assistant settings | Optional. Everything here is off until you turn it on, and with it off nothing is sent anywhere. " + 		"A world generates the same with or without a model. | Optional. Everything is off until you turn it on. Worlds generate the same with or without an assistant. |
| Assistant settings | Nothing is sent unless ticked, per source. Whole notes, the whole Vault, the save file, file paths and the machine name are never sent unasked. | Only ticked sources are sent. Whole notes, your whole Vault, save files, file paths and your computer name are never sent unasked. |
| Assistant settings | Search is used only when a box above is ticked. The app can search your request first and hand the model the best five excerpts (needed by models that never call a tool), and/or let the model search and read sources itself. | Used only when a search box above is ticked. Cartalith can search for you first, or let the assistant search itself. |
| Assistant settings | Automatic searches your request before the model sees it when the model is on this computer or your network, and not for a hosted model unless you allow it below. | Automatic searches first for models on this computer or network, and for hosted models only if you allow it below. |
| Assistant settings | note": "Offers the model three read-only tools (search, read one source, list what is connected to it). At most 12 lookups per question; each result is at most 12 000 bytes. | note": "The assistant can look things up itself, read-only, up to 12 times per question. |
| Assistant settings | A hosted model is run by a third party. Excerpts of your notes and your world's data are sent to it only if you allow it here, per endpoint. | Hosted models are run by a third party. Excerpts of your notes and world are sent only if you allow it, per service. |
| Assistant settings | A provider only fills in defaults. Your address, model and key always win; the model is free text. | A provider fills in defaults. Your own address, model and key always win. |
| Assistant settings | Where requests go. http:// is allowed only for this computer or your network; a remote address must be https://. | Where requests go. Use http:// only for this computer or your network; other addresses need https://. |
| Assistant settings | The models this server offers, asked when this window opens and when the address, key or a switch changes. Pick \"Type a name…\" to enter one by hand. | The models this server offers. Pick \"Type a name…\" to enter one yourself. |
| Assistant settings | Type a model id exactly as your provider expects it. Always available, whatever the list says. | Type the model name exactly as your provider spells it. |
| Assistant settings | Where the key is read from. Cartalith never writes a key to a file. | Where the key comes from. Cartalith never saves a key to a file. |
| Assistant settings | The NAME of an environment variable that holds the key. Set it before starting Cartalith. | The name of the environment variable that holds the key. Set it before starting Cartalith. |
| Assistant settings | Stored in the OS credential store, never in a file, under this profile's own entry. It is cleared from this field when you press Save and is never shown again. | Kept in your system credential store, never in a file. The field clears when you press Save and the key is never shown again. |
| Assistant settings | Automatic switches only when the model is on this computer. Always switches whatever the address says (for Docker, WSL, a tunnel). Never leaves your GPU choice alone. | Automatic switches only for models on this computer. Always switches for any address (Docker, WSL, tunnels). Never leaves your GPU alone. |
| Assistant settings | Shows how many tokens a session has used. It is a readout, not a limit. | How many tokens this session has used. Not a limit. |
| Assistant settings | Optional. When the tokens servers have reported this session reach this number, Send is refused until you raise it, set it to 0, or reset the counter. 0 means no cap, which is the default. | Optional. Send stops when this session reaches this many tokens. 0 means no cap. |
| Assistant settings | No spend limit is enforced unless you set a cap above. A cap counts only what servers report, so a server that reports nothing is not counted. A hosted provider bills you directly. | No spend limit is enforced unless you set a cap above. A cap counts only what the server reports. A hosted provider bills you directly. |
| Assistant settings | A profile is a whole set-up: provider, address, model, thinking, what is sent, reply cap, retries and (for a local model) the GPU choice. Switching applies all of it at once. The master switch, Commands, Edit and the Local / Remote provider switches belong to no profile and never change. A key is never part of a profile; each profile keeps its own in the OS credential store. | A profile is a saved set-up: provider, address, model and what is sent. Switching applies all of it. The master switch, Commands and the Local / Remote switches are not part of a profile. Each profile keeps its own key in the credential store. |
| Assistant settings | 1 to 40 characters. A new profile starts empty with nothing sent; pick a provider and a model, then save a key for it if it needs one. | 1 to 40 characters. A new profile starts empty: pick a provider and a model, then save a key if it needs one. |
| Assistant settings | Off asks a reasoning model not to think first, on every request, using the field the provider is known to take (LM Studio and Ollama reasoning_effort none; llama.cpp and vLLM the template switch). A provider with no known field is sent nothing. | Off asks a reasoning model not to think first. Providers that cannot do this are left alone. |
| Assistant settings | Pins the longest reply this profile asks for. 0 uses each task's own cap (about a page of prose; longer for a place entry). From 16 to 8192. | The longest reply to ask for, 16 to 8192. 0 lets each task choose. |
| Assistant settings | After a transient failure (a busy server, a dropped connection before any text) the app can try once more. Never more than once. | After a brief failure, such as a busy server, try once more. Never more than once. |
| Assistant settings | Not needed: this endpoint is on this computer or your network. | Not needed: this model is on this computer or your network. |
| Assistant settings | This build has no assistant support. Update the Cartalith library to use it. | The assistant is not available in this version of Cartalith. |
| Assistant panel / quick bar / pop-out | Commands proposes generation-setting changes and view changes (layers, style preset, landmark types, centring and zooming, opening a window) for you to review, and answers questions from read-only lookups (and from your notes and world data when ticked in Settings); nothing changes until you press Apply. It never generates, saves, closes, exports or deletes. Edit actions arrive in a later release. | Suggests setting and view changes and answers questions about your world. Nothing changes until you press Apply. It never generates, saves, exports or deletes. |
| Assistant panel / quick bar / pop-out | The model's proposal could not be used (%s). It was told why and asked once more. | The suggestion could not be used (%s). Asking the assistant to try again. |
| Assistant panel / quick bar / pop-out | The model asked for setting groups that do not exist; it was told the valid ones. | The assistant asked for settings that do not exist; asking again. |
| Assistant panel / quick bar / pop-out |  If the model could not pick setting groups, press Choose groups, tick up to %d and send again. |  If it could not find the right settings, press Choose groups, tick up to %d and send again. |
| Assistant panel / quick bar / pop-out | Tick \"Send: generation parameters and summary statistics\" in Settings first (a proposal or a question shows the model the current settings and figures), or tick \"Send: Vault notes found by search\" or \"Send: world data found by search\" to ask about your notes and world. | In Settings, tick \"Send: generation parameters and summary statistics\" to use this, or tick a search source (Vault notes or world data) to ask about your notes and world. |
| Assistant panel / quick bar / pop-out | Ask for a settings change (a drier climate), a view change (hide the roads, centre on a cell, switch the style) or a question about the settings or the world… | Ask for a settings change (a drier climate), a view change (hide the roads) or a question about the world… |
| Assistant settings |  Needs the master switch. |  Turn on Assistant enabled first. |
| Assistant settings | The master switch, Commands and the Local / Remote switches are not part of a profile. | Assistant enabled, Commands and the Local / Remote switches are not part of a profile. |
| Assistant profile switch | Switch the whole assistant set-up at once: provider, address, model, thinking, what is sent, reply cap and retries. The master switch, Commands and Edit are not part of a profile and never change. | Switch the whole assistant set-up at once: provider, address, model and what is sent. Assistant enabled and Commands are not part of a profile. |
| Quick bar window / pop-out button | The chip appears under the cartwheel and at the start of the bar once the assistant is enabled and a provider is set. This switch hides it; it is not one of your pins. | Shows the Assistant button once the assistant is ready. Turn off to hide it. |
| Quick bar window / pop-out button | The Assistant chip is hidden: it needs the assistant switched on in Preferences, a provider and a model, and this switch on. | The Assistant chip is hidden: turn on the assistant in Settings, choose a provider and model, and turn this on. |
| Quick bar window / pop-out button | Moves this panel into its own operating-system window, for a second monitor. Press again to dock it back. Your place in it (tab, selection, scroll) is kept. | Opens this panel in its own window, for a second monitor. Press again to dock it back. |
| Quick bar window / pop-out button | Up to %d chips under the cartwheel, beside its eight slots (never replacing one). A quick flick never selects them. | Up to %d buttons under the cartwheel, beside its eight slots. |
| Quick bar window / pop-out button | Pins go after a diagonal's built-in items (a sub-ring places at most %d). Single-tool diagonals cannot share. | Pins go after a diagonal's own items (at most %d). Single-tool diagonals cannot take pins. |
| Consent card | for a view proposal: which map layers are on, the style preset names, the landmark types this world has, the grid size and zoom range, and the names of the windows it may open (a fixed list of read-only ones); a proposal changes nothing until you press Apply | for a view suggestion: which map layers are on, the style names, the landmark types, the grid size and zoom range, and the names of a few windows it may open; nothing changes until you press Apply |
| Consent card | for a lookup in %s: the words searched and the excerpts found, which may include names and notes you typed. Before the model answers, the app may send the best %d (up to %d characters in all); the model may ask for up to %d more lookups of at most %d bytes each. Every answer lists the sources sent. | for a lookup in %s: the words searched and the excerpts found, which may include names and notes you typed. Up to %d excerpts (%d characters) may go first, and the assistant may look up to %d more times (%d bytes each). Every answer lists the sources sent. |
| Consent card | for a question: any setting's value and default, whole-world summary figures (sea level, land fraction, elevation percentiles, mean rainfall and temperature, productivity) and up to 8 single map cells (elevation, slope, climate, biome); never a map image | for a question: setting values, world-wide figures (sea level, land fraction, rainfall, temperature) and up to 8 map cells (elevation, slope, climate, biome); never a map image |
| Asset library, line art, export, world/civilization workspaces, command index | Each writes a new variant and leaves the original as it was (Ruling CQ Q7). | Each writes a new variant and leaves the original as it was. |
| Asset library, line art, export, world/civilization workspaces, command index |  (Ruling CQ Q4). No paper colour | . No paper colour |
| Asset library, line art, export, world/civilization workspaces, command index |  (Ruling CR Q-L1). 1 px keeps | . 1 px keeps |
| Asset library, line art, export, world/civilization workspaces, command index |  Only scans need it (Ruling CR). |  Only scans need it. |
| Asset library, line art, export, world/civilization workspaces, command index | Planned journey routes. Not in Ruling AZ's v1 list; off by default. | Planned journey routes. Off by default. |
| Asset library, line art, export, world/civilization workspaces, command index |  (Ruling AZ: towns by default). |  (towns by default). |
| Asset library, line art, export, world/civilization workspaces, command index | Painting biome and terrain classes by hand, over the classified fields. Ruling L decision 2: this is the brush's one home, and Biome paint (B) in the tool palette is the way to arm it. | Paint biome and terrain classes by hand. Use Biome paint (B) in the tool palette to start. |
| Asset library, line art, export, world/civilization workspaces, command index | Unit movement and battles that resolve themselves: Ruling AW did not ask for them, and nothing here moves a force or decides a fight. | Units do not move and battles are not simulated; nothing here decides a fight. |
| Asset library, line art, export, world/civilization workspaces, command index | (RELIGION_DIFFUSION_SCOPE.md milestone 1).  |  |
| Asset library, line art, export, world/civilization workspaces, command index | No registered handler yet: an EXTRAS row is a search answer, not a callable command (CUSTOM_QUICK_BAR_SCOPE.md s.3.3; CQ-0 measured it). | This is a search result, not a command, so it cannot be pinned. |
| Asset library, line art, export, world/civilization workspaces, command index |  (CQ-8). | . |

Also: `This build has no assistant support[. Update the Cartalith library]` -> `The assistant is not available in this version of Cartalith.` (13 places in llm_assistant_window, llm_models, llm_profiles, llm_run, engine_bridge). Phone Gestures page: the `Confirmed in this build.` suffix and the `Each row above names the symbol...` developer note removed; `Not in this build` heading -> `Not available`.

## Counts

- Assistant settings: 39
- Assistant panel / quick bar / pop-out: 6
- Assistant profile switch: 1
- Quick bar window / pop-out button: 5
- Consent card: 3
- Asset library, line art, export, world/civilization workspaces, command index: 11

## Left for the owner / next pass

- `Not in this build` on pinned quick-bar commands (4 files, many probes) and the `... on this binary` engine-bridge errors (about 60) are still developer wording; they are probe-pinned or non-visible in normal use.
- Long place-facts, knowledge and view-preview texts in `llm_assistant_window.gd` (the `This will send:` preview) are safety text and were left whole.
- Strings LLM-7 was adding were not touched.
- Screenshots: see this folder if present.

## Verification state

- cargo test -p cartalith-llm: all green (two literals in `llm1_bars.rs` updated to the new exact text).
- Windowed probes green: `_llmset_probe` (272 ok, 0 fail), `_llmpanel_probe` (93), `_quickbar_assistant_probe` (107). Probe literals changed only for `Coming later.` and `Turn on Assistant enabled first.` (exact-match assertions).
- NOT run (budget): `_quickbar_window_probe`, `_llmview_probe`, `_llmknow_probe`, `_llmmodels_probe`, `_llmprofiles_probe`, `_quickbar_*_probe`, `_popout_roster_probe`, `_phoneui_probe`, `_alignment_probe`, the phone 393x852 clipping check, and the before/after screenshots. Strings changed outside the Assistant surfaces (asset library, line art, export, workspaces, command index, popout tooltip, phone gestures page) are unverified by probes.


---

# Second pass, 2026-11-12

Same rules (plain, short, user-facing, no internal jargon, no build or binary talk). Deferred this pass because other agents were editing them: `llm_*.gd` and the assistant window, the command index and its search UI, `new_world_dialog.gd`, `auto_populate.gd`, `workspaces/world_workspace.gd`, the phone quick drawer, `quick_bar*.gd`, `phone_menu.gd`, the vault editor files (`markdown_editor.gd`, `vault_*`), and the river context card. That deferral covers the quick bar's `Not in this build` wording (`quick_bar.gd`, `quick_bar_phone.gd`, `quick_bar_ring.gd` and their pinned probes) and `phone_menu.gd`'s copy of the gesture-help tip, which still reads "The touch vocabulary this build has".

Also changed, not in the table: 39 engine-bridge errors of the form `<function> not available on this binary` (all in `engine_bridge.gd`) became `This action is not available in this version of Cartalith.`, and the asset library's `Not available on this binary.` became `Not available in this version of Cartalith.`. `_gsw_probe.gd` pinned four of the bridge strings and was re-pointed to the new text; `_presetgal_probe.gd` pinned `not in this build` (now `not available`); `_lanedfoodshed_probe.gd` pinned the symbol and milestone names in the place editor's dash text and now pins `returned nothing` and `older version of Cartalith`, which still tells the held-pass branch from the absent-pass branch.

Left as they were on purpose: `Diplomacy: not built` and the faction emblem `Not built` lines (several probes pin them and the words are plain), the `Not built yet:` heads of the Context panel rows (plain; only the milestone and document references were removed), the menu `_todo` vocabulary, and long safety text.

| Surface | Before | After |
|---|---|---|
| Engine bridge errors | "this build has no adjustment stacks" | "Adjustments are not available in this version of Cartalith." |
| Engine bridge errors | "this build has no bake_all()" | "Baking is not available in this version of Cartalith." |
| Engine bridge errors | "this build has no bake_visible()" | "Baking is not available in this version of Cartalith." |
| Engine bridge errors | "this build of the engine has no heightmap export" | "Heightmap export is not available in this version of Cartalith." |
| Engine bridge errors | "this build of the engine has no raster export" | "Image export is not available in this version of Cartalith." |
| Engine bridge errors | "this build of the engine cannot embed a %s profile -- rebuild cartalith-godot" % color_space | "This version of Cartalith cannot embed a %s colour profile." % color_space |
| Engine bridge errors | "this build of the engine has no %s -- rebuild cartalith-godot" % method | "This version of Cartalith does not offer %s." % method |
| Engine bridge errors | "this build has no atlas_import_zip()" | "Atlas import is not available in this version of Cartalith." |
| Engine bridge errors | "journey_set_plan is not exposed by this build's GDExtension binary -- rebuild cartalith-godot." | "The journey planner is not available in this version of Cartalith." |
| Engine bridge errors | "this build's GDExtension predates apply_geojson_document -- rebuild cartalith-godot" | "GeoJSON import is not available in this version of Cartalith." |
| App status lines | "this build's engine has no heightmap import" | "heightmap import is not available in this version of Cartalith" |
| App status lines | "%d travel-library field(s) in this archive are not recognised by this build" | "%d travel-library field(s) in this archive are not recognised by this version of Cartalith" |
| App status lines | or in a shape this build could not read, and were left as they are in the file" | or in a shape this version of Cartalith could not read, and were left as they are in the file" |
| App status lines | "Labels & overlays adjustments were not saved: this build of the engine has no slot for them in the project file." | "Labels & overlays adjustments were not saved: this version of Cartalith cannot store them in the project file." |
| App status lines | "The map style variant was not saved: this build of the engine has no slot for it in the project file." | "The map style variant was not saved: this version of Cartalith cannot store it in the project file." |
| App status lines | "this build has no region resample binding" | "region resampling is not available in this version of Cartalith" |
| App status lines | "this build of the app can't read the world's seed" | "the world's seed is not available in this version of Cartalith" |
| App status lines | "this build cannot open a pack in the library" | "opening a pack in the library is not available in this version of Cartalith" |
| Asset library | "this build of the app can't read collection membership" | "collection membership is not available in this version of Cartalith" |
| Asset library | "this build of the app can't read the item total" | "the item total is not available in this version of Cartalith" |
| Asset library | "this build of the app can't read the collection count" | "the collection count is not available in this version of Cartalith" |
| Asset library | Nine families: the reference engine's eight, frozen, plus this port's own Sea marks -- not the design mockup's 24. The mockup subdivides more finely (splitting, for example, \"Feature icons\" into \"Trees & cover\" / \"Rock & scree\"); nothing in this build dr | Nine families, including Sea marks. Capacity and fill counts shown here are both real. |
| Asset library | Real: drag one or more selected tiles onto a Collections-rail row. Dropping a file from outside the app straight onto a slot is not wired up yet -- that needs the drop point matched against the grid, a real but unscheduled piece of work, not an impossibility.  | Drag one or more selected tiles onto a Collections row. Dropping a file from outside the app onto a slot does not work yet; use Import image… instead. |
| Asset library | Crops each cell to its content. Note: the reference slicer has no trim -- this is a port-side addition (DCC_SHELL_SPEC.md §8), using the reference's own alpha>8 threshold so it agrees with Skip empty cells about what content is. | Crops each cell to its content, using the same transparency threshold as Skip empty cells. |
| Asset library | Where the cells land. The first four are the reference's own targets; \"a family, slot by slot\" is DCC_SHELL_SPEC.md §8's instead. | Where the cells land. The last option fills a family slot by slot. |
| Data manager | No source registry exists anywhere in the workspace. §9 designs no pane for this route either -- GUI_GAP_REGISTER.md DM-06 is classed (C), needing a design before it can need code. | There is no source registry yet, so this route has nothing to show. |
| Data manager | Same -- no source registry exists. The canvas's `1` badge on this row is mockup data, not a count this build could produce, so no badge is drawn. | There is no source registry yet, so no count is shown. |
| Data manager | No CRS handling exists anywhere in the workspace -- reprojection was the substance of the Conversion group the owner deleted on 2026-08-20 (GUI_GAP_REGISTER.md §7.4), and no import or export path has carried a projection since. | Cartalith does not reproject: no import or export carries a coordinate system. |
| Data manager | Not built yet is the export half -- obsidian:// links in exported tiles and note links in exported GeoJSON -- plus two-way sync, which is deliberately left out of this first version. The three checkboxes below are those three items. | Not available yet: obsidian:// links in exported tiles, note links in exported GeoJSON and two-way sync. The three checkboxes below are those three items. |
| Data manager | Not built. cartalith-vault deliberately generates no obsidian:// URLs (its own module doc: \"no obsidian:// scheme here, no wikilink generation\"), cartalith-engine::geojson writes no note property, and two-way sync is MARKDOWN_VAULT_INTEGRATION.md §33's expli | Not available yet. Linking an entity to a note works today, in Data ▸ Markdown vault. |
| Data manager | This route writes loose files, not one project .zip. The save writer (cartalith_io::write_save, FI-01) and these two rasters are both real now; assembling exportZip's full archive -- params.json, the f32 layer blobs, map.png, the atlas and features.json in one | This route writes loose files, not one project .zip. Use File ▸ Save for the full project archive. |
| Data manager | Four areas, not §9's five. The Conversion group (Coordinate Systems / Format Conversion / Data Transformation) was deleted on the owner's 2026-08-20 decision -- GUI_GAP_REGISTER.md §7.4 found no serious GIS application carries a top-level Conversion route, bec | Four areas: Import, Export, Sources and Vault. Reprojection belongs to the import or export step that reads the file. |
| Data manager | binding missing in this build | not available in this version of Cartalith |
| Data manager | export failed — no world is loaded, or this build's GDExtension predates export_geojson | export failed — no world is loaded, or GeoJSON export is not available in this version of Cartalith |
| Data manager | This window cannot tell which absence that is: a loaded .zip save retains no channel topology at all (SAVEFILE_COMPAT.md), a generation may still be in flight, and a generated world can simply have no river reaching the exported order. The exported file carrie | There are no rivers to export. A loaded .zip save keeps no river channels, a generation may still be running, or the world has no river of that order. The exported file carries no river either way. |
| Data manager | "Connect any folder of .md files -- Obsidian is one such folder, and nothing requires it -- and settlements | "Connect any folder of Markdown (.md) notes -- Obsidian is one such folder, and nothing requires it -- and settlements |
| Other windows (adjust_panel.gd) | These adjustments last for this session only: this build's project file has no place to store them yet, so saving does not keep them. | These adjustments last for this session only; saving does not keep them. |
| Other windows (context_modules.gd) | A landmark has no dated history in this build: its note's dated entries are not indexed (the chronos index reads settlement and faction notes only), and the engine records no event for a landmark. | A landmark has no dated history: dated entries in its note are not on the timeline, which reads settlement and faction notes only. |
| Other windows (dcc_shell.gd) | Placed landmarks are named now (Ruling EI: type plus nearest place, as the vault links them) but are not in this index yet. Link to one from a note with [[ instead. | Placed landmarks are named by type and nearest place, but are not in this index yet. Link to one from a note with [[ instead. |
| Other windows (layers_popover.gd) | No field views: this build's engine has no debug_layers() binding. | No field views are available in this version of Cartalith. |
| Other windows (cartography_workspace.gd) | No field views: this build's engine has no debug_layers() binding. | No field views are available in this version of Cartalith. |
| Other windows (right_dock.gd) | No colour-ramp editor: this build's engine has no set_color_ramp() binding. | No colour-ramp editor is available in this version of Cartalith. |
| Other windows (tool_bar.gd) | The canvas's draggable A/B handles are not built -- re-clicking is the same two clicks and needs no on-canvas hit test of its own. | Click the map again to move point A or B. |
| Other windows (rock_paint_ui.gd) | const SAVE_SHORT_OLD := "not saved with the project by this build of the engine" | const SAVE_SHORT_OLD := "not saved with the project by this version of Cartalith" |
| Travel library | No live effect yet: this is not one of the four built-in party-form species (donkey/mule/camel/horse), and its Substitutes for field reaches none of them. It is real, validated, inspectable data, but the party form's JpParty shape has no slot for a new species | No effect on journeys yet: this is not one of the four built-in party species (donkey, mule, camel, horse), and its Substitutes for field names none of them. Set Substitutes for to one of the four, or duplicate one of them, and it will affect computed journeys |
| Travel library | No live effect yet: vehicles are real, validated, inspectable data, but no resolver hook exists for jp_capacity's vehicle constants -- there is no vehicle_overrides() beside vessel_overrides(), so nothing a vehicle carries reaches a computed journey (TRAVEL_LI | No effect on journeys yet: vehicles are saved and checked, but the journey planner does not use them. |
| Faction roster | This faction's stored government is not one this build knows; it is kept as saved. Pick a form to replace it. | This faction's government is not one this version of Cartalith knows; it is kept as saved. Pick a form to replace it. |
| Faction roster | No profile for the culture \"%s\": this build's engine has no get_cultures() row for it. | No profile for the culture \"%s\". |
| Faction roster | Not built: a faction emblem (GUI_GAP_REGISTER.md CV-21). The banner is procedural -- a  | Not built: a faction emblem. The banner is drawn from the faction's id and colour -- a  |
| Faction roster | + "port of _civFactionBannerCanvas' own composition, driven by the faction id and its " | + "fixed composition, driven by the faction id and its " |
| Faction roster | + "colour -- and there is no image slot, no charge vocabulary and no asset-library " | + "colour -- and there is no way to attach an image or an asset-library " |
| Faction roster | + "binding for an authored one.").name = "EmblemNotBuilt" | + "piece as an authored emblem.").name = "EmblemNotBuilt" |
| Menus and Help | It arrives with the one shared selection (PC_SHELL_PROPOSAL.md §3.1, milestone PC-1). | This comes later, with one shared selection. |
| Menus and Help | No virtual-tabletop format exists in this build: no grid calibration, wall or light data is computed or written. | There is no virtual-tabletop export: no grid calibration, wall or light data is written. |
| Menus and Help | text += " — not in this build" | text += " — not available" |
| Menus and Help | tip = "This build of the engine has no conflict_campaigns binding." | tip = "Conflict campaigns are not available in this version of Cartalith." |
| Menus and Help | v3's frontmatter mapping and sync direction | the frontmatter mapping and sync direction |
| Menus and Help | "(GUI_GAP_REGISTER.md VA-01) and an Attach-or-create-a-note picker onto any " | "and an Attach-or-create-a-note picker onto any " |
| Menus and Help | templates -- Cartalith ships none of its own (GUI_GAP_REGISTER.md VA-02). | templates -- Cartalith ships none of its own. |
| Menus and Help | so the palm does not cover the card (MAP_CONTEXT_SCOPE.md §7.1). No effect | so the palm does not cover the card. No effect |
| Menus and Help | Ruling EM: what a pen's pressure does on this tool. | What a pen's pressure does on this tool. |
| Menus and Help | until the phone layout reflows below 412 dp (MOBILE_SHELL_PROPOSAL.md MS-2 to MS-6). | until the phone layout reflows below 412 dp. |
| Menus and Help | "Same -- this build predates the multi-GPU API." | "Not available in this version of Cartalith." |
| Menus and Help | The app's own default, 3.4x -- what this build renders with when nothing is stored here. It is not one of the three rungs on purpose -- rounding the shipped default onto the nearest one would change every untouched install's render the moment this preference e | The app's own default, 3.4x, used when nothing is stored here. It is not one of the three choices on purpose, so existing installs render as before. |
| Menus and Help | "No atlas in this build" | "No atlas available" |
| Menus and Help | No recommendation is available for this machine on this build. | No recommendation is available for this machine. |
| Menus and Help | which is not a rail node this build has. | which is not a place the rail can show. |
| Menus and Help | Not built yet: the right dock shows one thing at a time and has no tabs. Inspect, Note and Ask arrive when it becomes the Context panel (PC_SHELL_PROPOSAL.md §3.3, milestone PC-4). | Not built yet: the right dock shows one thing at a time and has no tabs. Inspect, Note and Ask come later, with the Context panel. |
| Menus and Help | Not built yet: the Note tab arrives with milestone PC-5 (PC_SHELL_PROPOSAL.md §3.4). Meanwhile | Not built yet: the Note tab comes later. Meanwhile |
| Menus and Help | Not built yet: the Ask tab arrives with milestone PC-6 (PC_SHELL_PROPOSAL.md §3.5). Meanwhile | Not built yet: the Ask tab comes later. Meanwhile |
| Menus and Help | Pinning arrives with the Context panel (PC_SHELL_PROPOSAL.md §3.3, milestone PC-4). | Pinning comes later, with the Context panel. |
| Menus and Help | It arrives with the Context panel (PC_SHELL_PROPOSAL.md §3.3, milestone PC-4). | This comes later, with the Context panel. |
| Menus and Help | arrives as a tab of the Context panel (PC_SHELL_PROPOSAL.md §3.3, Ruling DY; milestone PC-10). %s | comes later, as a tab of the Context panel. %s |
| Menus and Help | it arrives with one selection (milestone PC-1), and bookmarks are new. | it comes later, with one shared selection, and bookmarks are new. |
| Menus and Help | It arrives with the Context panel (PC_SHELL_PROPOSAL.md §3.3, Ruling DY; milestone PC-4). | This comes later, with the Context panel. |
| Menus and Help | The touch vocabulary this build has: every gesture the map and the sheets answer to, each checked against the code that answers it. | Every touch gesture the map and the sheets answer to. |
| Menus and Help | No in-app documentation exists, and SS2.7 names no URL to open instead. The reference is the repository's own documents (README.md, DECISIONS.md, ARCHITECTURE.md and the scope documents), which are not present beside this build -- an exported build ships res:/ | There is no in-app manual. The documents live in the project folder, which an installed copy does not carry; this row works when Cartalith runs from the project folder. |
| Menus and Help | Opens the repository's documents in the OS file manager: %s. There is no in-app manual, and SS2.7 names no URL -- this is the reference CLAUDE.md itself calls the reading entry point. | Opens the project's documents in your file manager: %s. There is no in-app manual. |
| Menus and Help | Shows you generation info, missing bindings, the project format version, GPU state, the last error this session saw and the tail of the log — each with the symbol it was read from — and writes the ones you keep to a text file. | Shows generation info, the project format version, GPU state, the last error this session saw and the end of the log, and writes the ones you keep to a text file. |
| Menus and Help | this build has no as_set_pack_info() | pack info cannot be saved in this version of Cartalith |
| Menus and Help | _host.set_status("hint", "this build has no visible_grid_rect() — refine needs it", "text_dim") | _host.set_status("hint", "refine is not available in this version of Cartalith", "text_dim") |
| Render workspace | return "%s -- not in this build" % look | return "%s -- not available" % look |
| Render workspace | is not in this build's picker. | is not available in the picker. |
| Civilization workspace | — wall rung not in this build's diagnostics | — wall rung not available |
| Civilization workspace | Harbour — scale not in this build's diagnostics | Harbour — scale not available |
| Diagnostic report | unavailable -- this build predates the multi-GPU API (WorldGen.gpu_enumerate_devices/gpu_set_multi_mode missing). | unavailable -- multi-GPU is not supported in this version of Cartalith. |
| Diagnostic report | unavailable -- this build predates gpu_last_backend(). | unavailable -- the GPU backend of the last run is not reported in this version of Cartalith. |
| Journey planner | jp_options / jp_default_plan / jp_compute / route_count / route_get are not exposed by this build's GDExtension binary -- rebuild cartalith-godot. | The journey planner is not available in this version of Cartalith. |
| Journey planner | jp_options / jp_default_plan / jp_compute / route_count / route_get are not exposed by this build. | The journey planner is not available in this version of Cartalith. |
| Journey planner | jp_reroute is not exposed by this build's GDExtension binary -- rebuild cartalith-godot. | Rerouting is not available in this version of Cartalith. |
| Journey planner | Auto ran but reported no outcome this build understands | Auto ran but reported no outcome Cartalith understands |
| Journey planner | Writes the current party form into a new Travel Library party set-up (TRAVEL_LIBRARY_SPEC.md §3.4). | Writes the current party form into a new Travel Library party set-up. |
| Place editor | ported concept (GUI_GAP_REGISTER.md CV-01);  | ported concept;  |
| Other windows (right_dock.gd) | Authored, in your words. Nothing here decides who wins (STORY_PLANNING_SCOPE.md §5). | Authored, in your words. Nothing here decides who wins. |
| Other windows (right_dock.gd) | so every cell reads bare rock in this build. | so every cell reads bare rock for now. |
| Other windows (colour_paint_tool.gd) | This build's engine has no colour-paint binding (colour_paint_info), so the tool cannot paint. | Colour paint is not available in this version of Cartalith, so the tool cannot paint. |
| Other windows (colour_paint_tool.gd) | Colour paint: no binding. | Colour paint: not available in this version of Cartalith. |
| Data manager | Same -- rebuild cartalith-godot for WorldGen::export_channel_atlas. | Not available in this version of Cartalith. |
| Data manager | Throws the backlink index away and reads the folder again (vault_rebuild_backlinks, then vault_refresh_backlinks). | Throws the backlink index away and reads the folder again. |
| Data manager | Drops this device's binding (vault_disconnect). The links themselves survive | Disconnects this device from the vault folder. The links themselves survive |
| Faction roster | v3's own split: which colour a faction *is* belongs here, how heavily the wash is laid on belongs to CARTO. | Which colour a faction is belongs here; how heavily the wash is laid on belongs to CARTO. |
| Faction roster | Centre the map on it and open its editor -- the reference's own sublist row action. | Centre the map on it and open its editor. |
| Faction roster | This build's engine has no custom-religion binding. Rebuild the native library before treating it as a missing feature. | Custom religions are not available in this version of Cartalith. |
| Engine bridge errors | This build's engine has no custom-religion binding. | Custom religions are not available in this version of Cartalith. |
| Journey planner | This build's GDExtension binary returns no trace -- rebuild cartalith-godot. | No route trace is available in this version of Cartalith. |
| Other windows (open_project_dialog.gd) | Shared projects are not a concept in this port | Shared projects are not available |
| Place editor | "Food shed: — no row for this settlement. civ_food_shed() " | "Food shed: — no row for this settlement. " |
| Place editor | + "returned nothing, which is what an engine build older than ECONOMY_SCOPE.md " | + "The engine returned nothing for it, as an older version of " |
| Place editor | + "milestone 2 does.") | + "Cartalith would.") |
| Place editor | "Smelting: — no row for this settlement. civ_place_smelting() " | "Smelting: — no row for this settlement. " |
| Place editor | "Salt: — no row for this settlement. civ_salt_access() " | "Salt: — no row for this settlement. " |
| Place editor | + "returned nothing, the same defensive case civ_food_shed()'s own reader states " | + "The engine returned nothing for it, as an older version of " |
| Place editor | + "above for an engine build without the binding.") | + "Cartalith would.") |
| Place editor | No trait vocabulary -- the engine build is older than civ_trait_vocabulary(). | No trait list is available in this version of Cartalith. |
| Other windows (settlement_types_window.gd) | No trait vocabulary -- the engine build is older than civ_trait_vocabulary(). | No trait list is available in this version of Cartalith. |
| Other windows (settlement_types_window.gd) | No specialisation vocabulary -- the engine build is older than civ_specialisation_vocabulary(). | No specialisation list is available in this version of Cartalith. |
| Asset library | Tags are added in batch; removing one has no binding yet. | Tags are added in batch; removing one is not available yet. |

## Counts (second pass)

- 117 edit entries across 25 shell files (some replace more than one identical occurrence), plus 39 bridge errors and 1 asset-library line, so 160 or so user-visible strings. By surface: engine bridge 11 entries plus the 39, menus and Help 29, data manager 14, faction roster 9, place editor 9, asset library 8, app status lines 8, journey planner 6, other windows 20.


## Verification, second pass (2026-11-12)

- `--check-only` on every touched `.gd` and on `shell/app.gd`: clean. `cargo test` not run: no Rust string changed. The engine DLL was built from the same tree (`cargo build -p cartalith-godot`).
- Windowed, under `C:/cw/.win_lock`: `_gsw_probe` 339 checks, 0 failed; `_colourpaint_probe` 47, 0; `_llmview_probe` 382, 0 (desktop); `_phoneui_probe` at 393x852 25 checks, 1 failed; `_alignment_probe` at 393x852 74 checks, 1 failed. Both phone failures are identical on a pristine `origin/main` worktree (before: same 25/1 and 74/1: "a command row is present and is not disabled on the phone" and "phone chip 'LOAD HEIGHTMAP…' text: nothing was drawn to measure"), so neither comes from this pass.
- Headless (logic only; these probes also need a window for real clicks and frames, so their failures are headless artefacts), after versus a pristine `origin/main` worktree, identical failure counts: `_quickbar` 4 failed of 200, `_quickbar_assistant` 17 of 107, `_quickbar_ring` 40 of 164, `_quickbar_window` 43 of 105, `_llmmodels` 3, `_llmprofiles` 13, `_popout_roster` 25 of 111, `_factionhub` 2 of 575, `_dm10` 6. `_lanedfoodshed_probe` (headless as its header says) 3 failures before it was re-pointed, PASS after.
- NOT run windowed, because another agent's mutation loop held the window lock for hours: `_llmknow`, `_quickbar_window`/`_quickbar`/`_quickbar_ring`/`_quickbar_store`/`_quickbar_assistant`/`_quickbar_phone` (windowed), `_llmmodels`, `_llmprofiles`, `_popout_roster`, `_presetgal`, `_alignment` desktop, `_factionhub`, `_datapane`, `_exportpanes`, `_geojsonimport`, `_faithfaction`, `_claimsabsent`, `_rearmscan`. An earlier windowed run of the quick-bar probes failed on "the user dir was wiped" preconditions because concurrent agents share `cartalith_settings.cfg`; a probe using `config/use_custom_user_dir` (set in an unstaged `project.godot`) is the way to run them next time.
- Screenshots: `docs/evidence/ui-copy-2026-11-12/before` and `after` (the phone Assistant settings page, the phone MORE and search sheets and the phone GENERATE sheet, all 393x852). The settings page is pixel-identical before and after: the second pass changed no text visible there. The Assistant settings page shows no clipping at 393x852. Seen in `al_phone_full.png`, identical before and after and not caused by this pass: the phone app bar's INSPECT chip overlaps the CARTALITH title.


---

# Third pass, 2026-11-12

Same rules as the second pass (plain, short, user-facing; no ruling, milestone, document or symbol names; no build or binary talk). This pass took the surfaces the second pass deferred while other agents held them: the `llm_*.gd` files and the Assistant window, the command index and its Customise and search reasons, `new_world_dialog.gd`, `workspaces/world_workspace.gd`, the quick bar (`quick_bar*.gd`), `phone_menu.gd`, the vault window, and the river context card (`_build_river` in `right_dock.gd`, which the earlier lists called "the river context card"). Before each change the shell, the probes and the Rust were grepped for the string; the only probe pins were the `Not in this build` family and a handful of reason prefixes, all re-pointed below (no probe was weakened: each still asserts the new literal).

Not changed on purpose: `auto_populate.gd`, `quick_drawer.gd`, `markdown_editor.gd` and `vault_side_panel.gd` (no developer wording left in a user-visible string; the `.md` file extension in the vault is plain), the `MODEL PROPOSAL` card chips (plain), `_deadwire_teeth.gd`'s fixture tooltip (a test double, never shown), the unread third field of the phone `GESTURES` rows (not drawn), and the landmark context card's `§` references (another lane's surface).

Probes re-pointed to the new text: `_penlink_probe.gd`, `_quickbar_probe.gd`, `_quickbar_phone_probe.gd`, `_quickbar_ring_probe.gd`, `_quickbar_window_probe.gd` (all the `Not in this build` assertions, now `No longer available`), `_cmdindex_probe.gd` (the reason categoriser's prefixes), `_cq8_probe.gd` (an unregistered radio row's reason) and `_pc9menus_probe.gd` (its negative check for the Story-menu message).

| Surface | Before | After |
|---|---|---|
| Assistant | "%s is not a setting this build has" | "%s is not a setting Cartalith has" |
| Assistant | "%s is not a view change this build can run" | "%s is not a view change Cartalith can run" |
| Assistant | "%s is not a selection this build can run" | "%s is not a selection Cartalith can run" |
| Assistant | "this build of the library has no landmark getter" | "landmarks are not available in this version of Cartalith" |
| Assistant | "the engine returned no trade network for this world" | "this world has no trade network" |
| Assistant | "the engine returned its 4000-row cap, so this place's flows may be incomplete" | "the list stopped at its 4000-row limit, so this place's flows may be incomplete" |
| Assistant | "Not available in this build: edit actions need the grouped undo, which is missing." | "Not available in this version of Cartalith." |
| Assistant | "Not available in this build: the shell has no region editing." | "Not available in this version of Cartalith." |
| Assistant | "Not available: the Cartalith library is older than the shell and cannot edit a region. Update it." | "Not available in this version of Cartalith." |
| Assistant | "Applying a settings proposal also rebuilds the world with the new settings (asking first if you have hand edits that a rebuild would discard). Turn off to only change the settings and press Generate yourself." | "Applying a settings suggestion also regenerates the world (asking first if you have hand edits). Turn off to change only the settings and press Generate yourself." |
| Assistant | "This build has no assistant support." | "The assistant is not available in this version of Cartalith." |
| Assistant | "The map is not built yet." | "There is no map yet." |
| Assistant | String(r.get("reason", "the engine refused")) | String(r.get("reason", "the edit was refused")) |
| Assistant | "The engine refused the edit." | "The edit was refused." |
| Command index and search |  The same command under one label (Ruling DX). |  The same command under one label. |
| Command index and search | The menu called World is Records now (Ruling DY):  | The menu called World is Records now:  |
| Command index and search | Moved into Assets ▸ Landmark types… (Ruling EH): its foot button opens the Asset library | Moved into Assets ▸ Landmark types…: its foot button opens the Asset library |
| Command index and search | Moved into Assets ▸ Landmark types… (Ruling EH): its foot button opens Cartography | Moved into Assets ▸ Landmark types…: its foot button opens Cartography |
| Command index and search | "Not an app menu: an embedded control's own popup (a ColorPicker's presets)." | "This belongs to a control, not a menu, so it cannot be pinned." |
| Command index and search | "A check or radio row mirrors state a chip cannot read without opening the menu, and no live state source is registered for this one." | "This is an on/off or choice row whose state a button cannot show, so it cannot be pinned." |
| Command index and search | "A generated row (a ladder or list); its meaning changes with the data." | "This row is generated from your data and changes with it, so it cannot be pinned." |
| Command index and search | "Its menu runs " + String(h) + " when opened (it evicts or enumerates); a chip cannot repeat that safely." | "Opening its menu does work that a button cannot repeat safely, so it cannot be pinned." |
| Command index and search | "A generation parameter applies on a Generate and has its own dock control; a chip would only duplicate it." | "A generation setting takes effect on Generate and has its own control, so a button would only duplicate it." |
| Command index and search | "The same command as %s ▸ %s (same id, same title)." | "The same command as %s ▸ %s." |
| New World | "this engine build has no preview (WorldGen.preview_land_mask is missing; rebuild the engine)" | "no preview: the land preview is not available in this version of Cartalith" |
| New World | "no preview: this engine build publishes no parameter table" | "no preview: the settings table is not available in this version of Cartalith" |
| New World | "no preview: the engine refused these settings (the reason is in the console)" | "no preview: these settings were refused (details are in the console)" |
| New World | "from archetype: this build publishes no fragmentation dial" | "from archetype: not available in this version of Cartalith" |
| New World | are live engine parameters, not dialog state -- edit them | are live settings, not part of this dialog -- edit them |
| New World | "§ PREVIEW · LAND VS OCEAN | "PREVIEW · LAND VS OCEAN |
| Quick bar | "Not in this build: \"%s\". The pin is kept; right-click to remove it." | "No longer available: \"%s\". The pin is kept; right-click to remove it." |
| Quick bar | return "Not in this build." | return "No longer available." |
| Quick bar | "Not in this build. The pin is kept; remove it in Customise." | "No longer available. The pin is kept; remove it in Customise." |
| Quick bar | "Not in this build" | "No longer available" |
| Quick bar | "%s  --  not in this build" | "%s  --  no longer available" |
| Phone menu | "the touch vocabulary this build has" | "the gestures Cartalith understands" |
| Phone menu | "The Story menu is not on this build's menu bar." | "The Story menu is not available here." |
| Phone menu | "The Story menu has no %s band in this build." | "The Story menu has no %s section." |
| World workspace | with no dials of its own in cartalith-engine."} | with no settings of its own."} |
| World workspace | "Not parameterised. No dials exist in cartalith-engine for soil, ore or fertility generation." | "Not parameterised. Soil, ore and fertility have no settings." |
| World workspace | "and lithology fields with no dials of their own in cartalith-engine, " + "and neither has productivity: the Miami model's only tunable is " + "state.climate.maxRainMm, which this port pins at the reference's own " + "3000 default. Everything above is derived, not set.") | "and lithology fields with no dials of their own, " + "and neither has productivity: the only tunable is the rainfall ceiling, " + "which stays at its original 3000 mm default. Everything above is derived, not set.") |
| World workspace | "Still missing (GUI_GAP_REGISTER.md WW-14): *flora* distribution as a " + "species-level counterpart to the fauna rosters. The wildlife tables are " + "animals only -- there is no plant-species vocabulary anywhere in " + "cartalith-civ or in the reference, and biome class is as fine as the " + "vegetation answer gets.") | "Not available yet: *flora* distribution as a " + "species-level counterpart to the fauna rosters. The wildlife tables are " + "animals only -- there is no plant-species list in Cartalith or in the " + "original, and biome class is as fine as the vegetation answer gets.") |
| World workspace | authoring decision, not a defect " + "(GUI_GAP_REGISTER.md WW-15).\n" | authoring decision, not a defect.\n" |
| World workspace | return ("Ported. This port runs it as a generation-time toggle rather than a button " + "(DECISIONS.md §7d) -- its passes.* switch and dials are in Hydrology ▸ 06 Erosion · " + "water & ice ▸ Stream-power carve, off by default. There is no separate run button " + "because the pass is part of generate().") | return ("This runs as a switch when the world is generated, not as a button: its switch and dials are in " + "Hydrology ▸ 06 Erosion · water & ice ▸ Stream-power carve, off by default. There is no " + "separate run button because the pass is part of generating the world.") |
| World workspace | "This build of the app is missing the droplet-erosion binding -- rebuild it to enable this button." | "Droplet erosion is not available in this version of Cartalith." |
| World workspace | "This build of the app is missing the painted-lake binding -- rebuild it to enable this button." | "Painted lakes are not available in this version of Cartalith." |
| World workspace | ("Back to the built-in defaults -- read from the engine's own " + "parameter table.") | "Back to the built-in defaults." |
| World workspace | ("Back to the built-in defaults, which are this panel's own copy " + "of the original defaults (reference HTML line 2268), not read from the engine -- " + "droplet erosion is an operation on the finished field, not a generation stage, " + "so these are transcribed rather than looked up.") | ("Back to the built-in defaults, which are copied from the original version " + "of Cartalith. Droplet erosion works on the finished terrain, not as a generation stage.") |
| World workspace | "Unavailable: this engine build has no geological clock." | "Not available in this version of Cartalith." |
| World workspace | "Sea level: the engine could not take a live move right now (a generation is running, or this build lacks it)." | "Sea level could not be moved live right now (a generation is running, or this version of Cartalith cannot do it)." |
| World workspace | "no engine feature behind this build" | "not available in this version of Cartalith" |
| World workspace | "no engine freehand modes behind this build" | "not available in this version of Cartalith" |
| World workspace | "no paint layers in this build" | "no paint layers available" |
| World workspace | "(Add point / Duplicate / Rotate / Scale / Tilt / Push / Pull / Align control-point " + "editing) and Actions (Flip X/Y, Rot Left/Right, Flatten) have no engine behind them. " + "Falloff's four named presets (Smooth/Linear/Sharp/Constant) are not on this list -- " + "they are built and live as their own dropdown in Brush & noise · global above; only a " + "hand-drawn curve beyond those four remains unbuilt. " + "The design's own prototype mocks the rest too (04-left-dock.md §5.5-§5.6: every one of " + "its 13 Stroke & grid chips just toasts \"edits the stamp control points, not the " + "heightfield (mock)\") -- new, unscoped design work, not a port gap.") | "(Add point / Duplicate / Rotate / Scale / Tilt / Push / Pull / Align control-point " + "editing) and Actions (Flip X/Y, Rot Left/Right, Flatten) are not available yet. " + "Falloff's four named presets (Smooth/Linear/Sharp/Constant) are not on this list -- " + "they work as their own dropdown in Brush & noise · global above; only a " + "hand-drawn curve beyond those four is missing.") |
| World workspace | "§4.5.2's PAINT · BIOME tool options row, hosted in this dock -- this port's real " + "tool options bar (app.gd) is outside this file's own task boundary.") | "Brush options for painting biomes, shown in this panel.") |
| World workspace | from the engine's rock table (GEOLOGY_FIRST_SCOPE.md §2.3). Lower | from the rock table. Lower |
| Vault | "§15's one write-back path: replaces only this section | "The only way a note is written back: replaces only this section |
| Vault | §22's own proposal is .cartalith/maps | the suggested folder is .cartalith/maps |
| Vault |  and links it (the existing VA-02 flow). |  and links it. |
| Vault | "Not built. Building it reads every note | "No index yet. Building it reads every note |
| Vault | "Not built here, each for a stated reason: two-way sync and an Obsidian plugin — an " + "explicit V1 non-goal and a deferred wish. The map snapshot (§21) is built, in an " | "Not available, each for a stated reason: two-way sync and an Obsidian plugin — left out of " + "this first version, and a deferred wish. The map snapshot is available, in an " |
| Vault | Compare-with-source (§14) is built now | Compare-with-source is available now |
| River context card | "No river selected. Arm Inspect and click a river on the map -- the " + "pick tests every traced channel run, headwater trickles included, " + "inside a 44 px-wide target centred on the pointer. A river the map does not draw " + "cannot be picked: a world opened from a project archive carries no " + "channel topology at all (SAVEFILE_COMPAT.md stores none), so its " + "rivers are in the baked raster and nowhere else.") | "No river selected. Arm Inspect and click a river on the map. " + "A river the map does not draw cannot be picked: a world opened from a project " + "file keeps no river channels, so its rivers exist only in the map image.") |
| River context card | "Rivers are not named in this build -- inventing one here would put a " + "name on the map that nothing else in the world knows about." | "Rivers are not named: a name made up here would appear " + "nowhere else in the world." |
| River context card | "Rivers are described by Strahler order, not by name. The entity does cross the boundary now " + "(get_rivers(), and this dock's own River context), but nothing in the engine NAMES a river: " + "naming::FeatureKind covers continents, provinces, bays, mountain ranges and lakes, and no river form. " + "So there is still no toponym to print here.") | "Rivers are described by Strahler order, not by name: nothing in Cartalith names a river, " + "so there is no name to print here.") |

## Third pass: counts, verification, screenshots, leftovers

Counts of changed strings by surface: Assistant 18, Command index and search 10, New World 6, Quick bar 5, Phone menu 3, World workspace 18, Vault 6, River context card 3 (65 table rows; the New World, quick bar and command-index rows also appear in probes re-pointed above).

Verification:
- `--check-only` on every touched `.gd` (24 shell and probe files): clean.
- Windowed probes, one at a time under the shared lock, wiped user dir: `_quickbar` 200 checks pass; `_quickbar_phone` 119 pass; `_quickbar_ring` 164 pass; `_penlink` pass; `_cq8` 55 pass; `_pc9menus` 86 pass; `_llmset` pass; `_llmpanel` pass; `_cmdindex` runs and its reason categories still bucket (the five prefixes were re-pointed); `_ve5` 90 checks pass (one earlier run under load failed "tapping a list item removes it", and passed 90/90 on re-run; the edited files do not touch the vault side panel).
- Failures that are NOT caused by this pass, each reproduced on the unedited baseline (origin/main at `eef64483`) with the same DLL: `_quickbar_assistant` 3 failed of 107 (real click on the live chip opens the panel; both runs), `_phoneui` 1 failed of 25 (a command row is present and enabled on the phone; both runs), `_quickbar_window` 2 failed of 110 (colour-picker rows counted as 0; both runs). The 6 further right-click-menu failures that appeared in some `_quickbar_window` runs (8 failed) are the real cursor not landing on a menu row; the unedited baseline gave 2 failed in one run and the same 8 failed in a second run, so they are the environment, not this pass.
- Not run: `cargo test` (no Rust file changed), `_llmview_probe`, `_llmknow_probe`, `_llmmodels_probe`, `_llmprofiles_probe`, `_popout_roster_probe`, `_alignment_probe`.

Screenshots (`docs/evidence/ui-copy-2026-11-12/before` and `after`, files `third_*`): Assistant sheet, Assistant settings, New World, search at 393x852; vault Properties at 1080x2340 touch (about 384x832 dp; the vault side panel text was already plain, so before and after are byte-identical, as are the search shots, which have no changed string). The quick drawer's before/after are `cq6_393x852_03_drawer_open.png` from `_quickbar_phone_probe` (`qbp_drawer_open.png` and `qbp_customise_pinned.png`, before and after). The Assistant settings page shows no clipping at 393x852 after the change.

Left: `_deadwire_teeth.gd`'s fixture tooltip still says `Not in this build.` (a test double, never shown); the landmark context card's section-sign references (another lane's surface); the unread third field of the phone gesture rows; the long safety previews in the Assistant window, left whole on purpose; ordinary developer-facing code comments are unchanged.

---

# Fourth pass, 2026-12-01

Same rules as the third pass (plain, short, user-facing; no ruling, milestone, document, section-sign or symbol names; no
build or binary talk; a feature the running app cannot offer says "not available in this version of Cartalith"). This pass
took the surfaces the third pass left, found by scanning every string literal in `shell/**/*.gd` (comments excluded) for
section signs, ruling and backlog ids, document names, `cartalith-*` / `cartalith_*` crate names, "this build", "binding",
"rebuild" and `foo()` call syntax: the landmark context card's section references in `right_dock.gd`, the Data manager's
route notes, the Journey planner and Travel library tips, the CIVIL, CARTO and WORLD workspace notes, the New World and
Place editor tooltips, the menu tips and the "this build's engine has no X" family outside `engine_bridge.gd`.

**Method, so it can be repeated.** Every edit is a literal-for-literal replacement in a script that (1) asserts the old text
occurs exactly once in its file, (2) strips every string literal from the old and the new file with a GDScript-aware
tokenizer and requires the remainder to be identical, so a changed `.gd` equals `HEAD` outside string literals (24 of 24
files), and (3) greps the probes, tools and `.py` files for the old text. Nothing was pinned except
`_newworld_rules_probe.gd`, which asserts `made by this build's generation rules` twice; its two literals were re-pointed
with the same script. Every touched `.gd` parses clean under `godot --headless --check-only` (4.7.2; the class cache and the
debug DLL were copied into the worktree).

Not changed on purpose, and not touched because another lane holds them: `engine_bridge.gd` and `viewport_host.gd`;
`diagnostic_report.gd` (a developer report, its symbol names are its content); the `view3d_*` and `undo_group.gd` reason
strings (developer-facing, probe-read); `menus.gd`'s `PHONE_ABSENT` table (a reader's table, not on-screen text); the
unread third field of the phone gesture rows; the long safety previews in the Assistant window; the Data manager's long
"gap" reason on the validation row and `world_workspace.gd`'s long Koppen gap note (whole paragraphs, to be rewritten with
their rows rather than trimmed); and ordinary developer-facing code comments. Probes were not run for this pass: only
strings changed, no logic, and no probe pins any of them but the one re-pointed above.

| Surface | Before | After |
|---|---|---|
| Shell status | made by this build's generation rules (%s%s differed | made with the current generation rules (%s%s differed |
| Shell status | String(r.get("message", "this build has no city-states.")) | String(r.get("message", "city-states are not available in this version of Cartalith.")) |
| Shell status | "this build cannot open the share sheet; the project is saved at %s" | "sharing is not available here; the project is saved at %s" |
| Shell status | return "this build cannot open the share sheet" | return "sharing is not available here" |
| Shell status | "Defaults derive from OS.get_user_data_dir() -- §2.1's own \"~/Cartalith/...\" paths are macOS-flavored prose that does not hold on every platform this shell runs on." | "Defaults follow this device's own user-data folder, so the paths differ by platform." |
| Asset library | (the Custom set Pins, Ruling FP). Capacity and fill counts shown here are both real. | (the Custom set Pins). Capacity and fill counts shown here are live. |
| Asset library | Variants are chosen by weight at render time (AS-14) -- there is no \"active\" one. | Variants are chosen by weight when the map is drawn -- there is no \"active\" one. |
| Asset library | "AS-14: the renderer picks a variant by weight, so this strip | "The map picks a variant by weight, so this strip |
| Asset library | %d variants stored; the renderer picks one by weight (AS-14). The preview | %d variants stored; the map picks one by weight. The preview |
| Command index | why = "Not available in this build." | why = "Not available in this version of Cartalith." |
| Quick bar file | The file was made by a newer build (layout version %d); this build reads up to %d. | The file was made by a newer version of Cartalith (layout version %d); this version reads up to %d. |
| Data manager | "This build's engine predates the export colour-space option: rebuild cartalith-godot to embed a Display P3 profile."  ## Shown when the engine build lacks the colour-space export option. | "A Display P3 profile cannot be embedded: that option is not available in this version of Cartalith."  ## Shown when the engine build lacks the colour-space export option. |
| Data manager | "This build's GDExtension predates the heightmap-import binding (WorldGen::import_heightmap). Rebuild cartalith-godot to enable it." | "Heightmap import is not available in this version of Cartalith." |
| Data manager | "This build's GDExtension predates the validator bindings (WorldGen::tl_list and WorldGen::as_validate). Nothing is reported below -- deliberately, rather than an all-clear, which a build that cannot ask would be unable to tell apart from a healthy library." | "Validators are not available in this version of Cartalith. Nothing is reported below, on purpose: an all-clear could not be told apart from a healthy library." |
| Data manager | "This build's engine does not include the checks needed to run validators." | "Validators are not available in this version of Cartalith." |
| Data manager | "This build's GDExtension predates the export-raster binding (WorldGen::export_raster_png). Rebuild cartalith-godot to enable it." | "Raster export is not available in this version of Cartalith." |
| Data manager | "This build's GDExtension predates the layer-preview binding (WorldGen::export_layer_previews). Rebuild cartalith-godot to enable it." | "Layer previews are not available in this version of Cartalith." |
| Data manager | -- routed here per §9, not reimplemented." | -- a shortcut to the same dialog." |
| Data manager | Routes to Assets ▸ Import asset pack .zip… -- §2.4's own table calls this item a shortcut, not a second implementation." | A shortcut to Assets ▸ Import asset pack .zip…." |
| Data manager | Routes to the Asset library window's own Export pack .zip… (Assets ▸ ⧉ Asset library, §8's window bar) -- real (as_export_pack_bytes -> archive::write_pack)." | A shortcut to the Asset library window's Export pack .zip… (Assets ▸ ⧉ Asset library)." |
| Data manager | Nothing persists a run history (DM-12), so this starts empty at every launch rather than showing a remembered figure." | Run history is not kept, so this starts empty at every launch rather than showing a remembered figure." |
| Data manager | Nothing persists a run history (DM-12), so this list starts empty every launch rather than showing the canvas's invented 14:02 · 62 MB." | Run history is not kept, so this list starts empty every launch rather than showing an invented figure." |
| Data manager | Both names, and tiles/index.json, come from cartalith_engine::region_export." | The tile list is tiles/index.json." |
| Data manager | "cartalith_terrain::amplify's `ridged` flag, the same detail pass the deep-zoom LOD tiles use. Off is the binding's own default." | "Adds ridged detail, the same pass the deep-zoom tiles use. Off by default." |
| Data manager | at that address (cartalith_engine::slippy_export). tiles.json | at that address. tiles.json |
| Data manager | "The live Region-select marquee (WorldGen::region_get). §4.5.1: the marquee and this route's bounds are two views of one rect, not two states." | "The live Region-select marquee. The marquee and this route's bounds are two views of one rectangle." |
| Data manager | exported GeoJSON carries no note property (DM-14)." | exported GeoJSON carries no note property." |
| Data manager | const LAYER_NOTE := "region_export_tiles bakes elevation (RG16) and, with visual tiles on, a hillshade computed from the tile's own heights (render_height_tile_rgba) -- nothing else. The political tint is lib.rs's territory_texture() on its own layer, labels, icons and rivers are map_overlay.gd Control draws; none of them is a raster stage the tile writer could switch on. Compositing them into a tile means rasterising overlay geometry, which is CA-04's separable-layer work and not a switch here." | const LAYER_NOTE := "Tiles carry elevation (RG16) and, with visual tiles on, a hillshade computed from the tile's own heights -- nothing else. The political tint, labels, icons and rivers are drawn by the map view, and none of them is a raster stage a tile could switch on. Adding them to a tile means rasterising that geometry, which is separate work and not a switch here." |
| Data manager | const GIS_FORMAT_NOTE := "GeoJSON is the only entity document this engine writes: cartalith_engine::geojson is the whole of it, and it emits a FeatureCollection or nothing. Nothing in the workspace writes settlements, ways or factions as a plain JSON document or as CSV -- the only CSV anywhere is cartalith-assets' pack.csv manifest reader (parse_pack_csv), which is an asset-pack input rather than an export. Either format would be a new writer, not a switch on this row." | const GIS_FORMAT_NOTE := "GeoJSON is the only entity document Cartalith writes, and it emits a FeatureCollection or nothing. Settlements, ways and factions are not written as plain JSON or as CSV -- the only CSV the app handles is an asset pack's pack.csv manifest, which is an import rather than an export. Either format would be a new writer, not a switch on this row." |
| Data manager | index.json (cartalith_io::build_tile_manifest) instead of one file. | index.json instead of one file. |
| Data manager | unlike the reference, which re-renders per tile because a browser canvas has a hard area cap no native build has." | unlike the original, which re-renders per tile because a browser canvas has a hard area cap that the desktop and Android apps do not have." |
| Data manager | the DM-10 register row moved there, so it no longer reads (C) here.)"} | that check moved there.)"} |
| Faction roster | "This build's engine has no belief-model binding, so there is no per-faith readout. " | "Faith readouts are not available in this version of Cartalith. " |
| Faction roster | "Rebuild the native library before treating it as a missing feature.") | "Update Cartalith to see them.") |
| Faction roster | cartalith-urban resolves two named profiles, \"medieval\" and \"venus\", chosen per generation call and stored on no faction or settlement. | Cartalith has two named profiles, \"medieval\" and \"venus\", chosen each time a town is generated and stored on no faction or settlement. |
| Generation info | "(get_params() unavailable -- built against an older binary.)" | "(settings not available in this version of Cartalith.)" |
| Journey planner | "This build's engine has no journey planner bindings." | "The journey planner is not available in this version of Cartalith." |
| Journey planner | JpParty has four fixed species slots (donkey/mule/camel/horse) and no generic animal-count map, so a wholly new species has nowhere to sit. | A party has four fixed species slots (donkey, mule, camel, horse), so a wholly new species has nowhere to sit. |
| Journey planner | TRAVEL_LIBRARY_SPEC.md §3.1 carries no fields for either. | the Travel library has no fields for either. |
| Journey planner | (§3.1 'usable as a mount'). | (those marked usable as a mount). |
| Journey planner | One limit worth knowing: §3.3 has no per-water-type blacklist field | One limit worth knowing: the Travel library has no per-water-type blacklist field |
| Journey planner | (§3.4: party-form values only | (party-form values only |
| Menus | "This build of the engine has no save writer." | "Saving is not available in this version of Cartalith." |
| Menus | "domain (§2.2), and WORLD's selectable set | "domain, and WORLD's selectable set |
| Menus | Scoped to the active domain (§2.2) -- in WORLD it takes | Scoped to the active domain -- in WORLD it takes |
| Menus | Scoped to the active domain (§2.2) -- in CARTO it takes | Scoped to the active domain -- in CARTO it takes |
| Menus | "This build's engine has no undo bindings." | "Undo is not available in this version of Cartalith." |
| Name styles | "This build of the engine has no name styles." | "Name styles are not available in this version of Cartalith." |
| Name styles | "No sample: this build of the engine does not know that style." | "No sample: this version of Cartalith does not know that style." |
| New World | A new world is made by this build's generation rules. Opening a world made by an older build, or saved | A new world is made by the current generation rules. Opening a world made by an older version, or saved |
| New World | and Create puts them back to this build's. A rule you set | and Create puts them back to the current ones. A rule you set |
| New World | The reference's own CIV_FACTIONS carries six. | The original carries six. |
| New World | the city-state spheres cover them (Ruling HK). | the city-state spheres cover them. |
| New World | "Create uses this build's generation rules, not the open world's: %s." | "Create uses the current generation rules, not the open world's: %s." |
| Place editor | "Not built here, each for a stated reason: Category | "Not available here, each for a stated reason: Category |
| Place editor | the inline town-layout thumbnail (UM-03) " | the inline town-layout thumbnail " |
| Place editor | "Polity changed; borders not moved -- this engine build predates the polity move." | "Polity changed; borders not moved -- moving borders is not available in this version of Cartalith." |
| Place editor | -- no civ_connect_place_to_network binding; | -- not available in this version of Cartalith; |
| Right dock | "tip": "The LEGACY label: buildLithology() evaluated at this one cell, from the finished (eroded) terrain and present rainfall. The civilisation layer still reads it until the geology build's final milestone. It is not the rock model -- see Rock (surface) below. Strictly per-cell, so it is called on one-element slices rather than restating any of its golden-tested branches here."} | "tip": "The older rock label, worked out at this one cell from the finished (eroded) terrain and present rainfall. The civilisation layer still reads it. It is not the rock model -- see Rock (surface) below."} |
| Right dock | which this build cannot do " + | which cannot be done " + |
| Right dock | format does not store them (SAVEFILE_COMPAT.md §16.2), so an opened " | format does not store them, so an opened " |
| Right dock | "This build's engine is older than this shell and cannot report religion " + | "This version of Cartalith cannot report religion " + |
| Right dock | "yet. That is a build state, not a world with no faiths in it -- rebuild " + | "yet. That does not mean the world has no faiths -- update " + |
| Right dock | "and re-export the native library.") | "Cartalith to see them.") |
| Right dock | it is not an unbuilt milestone. (An engine older than this shell exports no " | it is not a missing feature. (An older version of Cartalith exports no " |
| Right dock | (SAVEFILE_COMPAT.md section 16.2). They are omitted rather than " | They are omitted rather than " |
| Right dock | year %d's reading (§5.6): the defenders at the start. The siege ring does not scale with it -- nothing in the scope relates a siege line's length to the number inside." | year %d's reading: the defenders at the start. The siege ring does not scale with it -- a siege line's length is not related to the number inside." |
| Right dock | "LANDMARK_GENERATION_RESEARCH.md §23's hierarchy. On the map | "The landmark class hierarchy. On the map |
| Right dock | "§24's emergent importance, 0..1 | "Emergent importance, 0..1 |
| Right dock | "§17's suitability score, 0..1 | "Suitability score, 0..1 |
| Right dock | "Research §25's lifecycle as the world stands | "The lifecycle as the world stands |
| Right dock | "cartalith_civ::relations::stance_for() and are not restated here -- this " | "the relations code and are not restated here -- this " |
| Right dock | "No flora roster: cartalith-civ's wildlife model assigns | "No flora roster: Cartalith's wildlife model assigns |
| Right dock | "Would hold the previous ramp for an A/B toggle -- §1.9's own \"(mock)\" caption in the design file. No such store exists here." | "Would hold the previous ramp for an A/B toggle. Not available yet." |
| Right dock | "A ramp needs at least two stops (§1.9's own refusal toast)." | "A ramp needs at least two stops." |
| Rock paint | "Paint rock into the geology column (GF-8). Commit | "Paint rock into the geology column. Commit |
| Tool bar | "The canvas's Water is not a paintable layer -- it has no override array for a dab to write into -- and Mask has no engine channel. These three are `PaintTarget`'s own list, read live; Rock (GF-8) bakes | "Water is not a paintable layer -- there is nothing for a dab to write into -- and Mask has no channel. These three are the paint targets the app actually offers; Rock bakes |
| Tool bar | "This build's engine has no measure_section/area/radius/vertical binding." | "Measuring is not available in this version of Cartalith." |
| Tool bar | "This build of the app is missing the cross-section feature -- rebuild it to enable this." | "Cross-sections are not available in this version of Cartalith." |
| Travel library | jp_compute resolves a vessel by NAME through vessel_overrides -> vessel_resolver_fn, so speed, hold, crew and water rating drive the water legs. | The planner looks a vessel up by name, so its speed, hold, crew and water rating drive the water legs. |
| Travel library | One limit worth knowing: §3.3 has no per-water-type blacklist field | One limit worth knowing: the Travel library has no per-water-type blacklist field |
| CARTO workspace | "usage tiers (cartalith_civ::WayType) plus hand-drawn ancient routes. " | "usage tiers plus hand-drawn ancient routes. " |
| CARTO workspace | "CIV_LOD_ROAD, the reference's own per-type zoom ladder (GUI_GAP_REGISTER.md CA-18): tracks and ancient routes | "The original's per-type zoom ladder: tracks and ancient routes |
| CARTO workspace | "Border line width and style (GUI_GAP_REGISTER.md CA-17). The faction " | "Border line width and style. The faction " |
| CARTO workspace | "(GUI_GAP_REGISTER.md CA-16). Width and opacity under Ways | "Width and opacity under Ways |
| CARTO workspace | five per-type styles under them are ported literals (§36), and making " | five per-type styles under them are fixed, and making " |
| CARTO workspace | "Per-layer opacity, blend mode and order (GUI_GAP_REGISTER.md CA-04) are " | "Per-layer opacity, blend mode and order are " |
| CARTO workspace | lists have none at all (GUI_GAP_REGISTER.md CA-18) -- a per-layer " | lists have none at all -- a per-layer " |
| CARTO workspace | overlay passes are not. CA-04 landed for the terrain raster's three " | overlay passes are not. Per-layer ordering exists for the terrain raster's three " |
| CARTO workspace | "other by cartalith-civ's labels.rs label_cull_rect, the labelling pass " | "other, and the labelling pass " |
| CARTO workspace | "which is the half of CA-04 the 2026-09-03 raster stack did not do.\n" | "which the raster stack does not do.\n" |
| CARTO workspace | "no icon families in this build" | "no icon families available" |
| CARTO workspace | "no style presets in this build" | "no style presets available" |
| CARTO workspace | "This build's engine cannot say which role a placed label is in, so there is nothing to apply to." | "This version of Cartalith cannot say which role a placed label is in, so there is nothing to apply to." |
| CARTO workspace | "This build's engine has no generated placement pass " | "Generated icon placement is not available in this version of Cartalith, " |
| CARTO workspace | + "(icon_placement_families is absent), so the controls below are " | + "so the controls below are " |
| CARTO workspace | "Real, bundled faces this build can render a label in. | "The bundled faces a label can be drawn in. |
| CIVIL workspace | "This build of the engine has no conflict store (conflict_add)." | "Recording conflicts is not available in this version of Cartalith." |
| CIVIL workspace | "The reference's province generator. Same one call: | "The original's province generator. Same one call: |
| CIVIL workspace | else "This build's engine has no civ_regional_population binding -- the " | else "Regional population is not available in this version of Cartalith. " |
| CIVIL workspace | + "native library is older than this shell.") | + "Update Cartalith to use it.") |
| CIVIL workspace | "This build's engine has no settlement_diagnostics binding -- the native " | "Settlement diagnostics are not available in this version of Cartalith. " |
| CIVIL workspace | + "library is older than this shell.") | + "Update Cartalith to use them.") |
| CIVIL workspace | "(GUI_GAP_REGISTER.md VA-01). Build the index once | "Build the index once |
| CIVIL workspace | "This build's engine has no get_cultures() binding -- the native library " | "Cultures are not available in this version of Cartalith. " |
| CIVIL workspace | + "is older than this shell. Rebuild and re-export before treating the " | + "Update Cartalith before treating the " |
| CIVIL workspace | "This build's engine has no civ_belief_run() binding -- the native library is " | "Faith runs are not available in this version of Cartalith. " |
| CIVIL workspace | + "older than this shell. Rebuild and re-export before treating the missing " | + "Update Cartalith before treating the missing " |
| CIVIL workspace | "RELIGION_DIFFUSION_SCOPE.md section 4 -- so neither is called the wrong one.") | "so neither is called the wrong one.") |
| CIVIL workspace | not this) and RELIGION_DIFFUSION_SCOPE.md section 4 is where the choice " | not this), and this is not where the choice " |
| CIVIL workspace | "This build's engine gave \"%s\" as the limiting reason and this " | "The engine gave \"%s\" as the limiting reason and this " |
| CIVIL workspace | ("No pass ran: this build's EngineBridge has no " | ("No pass ran: landmark runs are not available in this version of Cartalith. " |
| CIVIL workspace | + "landmark_run(). Nothing was changed.") | + "Nothing was changed.") |
| CIVIL workspace | run's total are not reported by this build's bridge, so this line " | run's total are not reported by this version of Cartalith, so this line " |
| CIVIL workspace | before they were kept with it (MILITARY_MANPOWER_SCOPE.md §5.7). ") | before they were kept with it. ") |
| CIVIL workspace | "Reading: unknown (this build's engine has no year-aware military summary)." | "Reading: unknown (a year-aware military summary is not available in this version of Cartalith)." |
| CIVIL workspace | "No garrison figure: no world yet, or this build's engine has no civ_settlement_garrison()." | "No garrison figure: no world yet, or garrisons are not available in this version of Cartalith." |
| CIVIL workspace | + "(Ruling GI). Where it is quartered, not a deployment.") % when} | + "Where it is quartered, not a deployment.") % when} |
| CIVIL workspace | + "MILITARY_MANPOWER_SCOPE.md §5.6. Where the army is quartered, not a deployment.") % [ | + "Where the army is quartered, not a deployment.") % [ |
| CIVIL workspace | "and what a treaty does to the map (GUI_GAP_REGISTER.md CV-26, narrowed " | "and what a treaty does to the map. " |
| CIVIL workspace | + "to exactly these). Vassalage | + "Vassalage |
| CIVIL workspace | "Vassalage, alliances and rivalries over time (GUI_GAP_REGISTER.md " | "Vassalage, alliances and rivalries over time. " |
| CIVIL workspace | + "CV-26). The standing | + "The standing |
| CIVIL workspace | "cartalith-civ's relations.rs builds exactly that edge, and " | "the relations code builds exactly that edge, and " |
| CIVIL workspace (rivers) | "has no NAME -- cartalith-civ's naming::FeatureKind offers Continent, Province, " | "has no NAME -- Cartalith names Continents, Provinces, " |
| CIVIL workspace (rivers) | "Bay, MountainRange and Lake and no river form -- and a world opened from a " | "Bays, Mountain ranges and Lakes but not rivers -- and a world opened from a " |
| CIVIL workspace (rivers) | "project archive has no rivers to select at all, because SAVEFILE_COMPAT.md " | "project file has no rivers to select at all, because the file " |
| CIVIL workspace (rivers) | "stores no channel topology, so its rivers exist only in the baked raster.") | "keeps no river channels, so its rivers exist only in the map image.") |
| CARTO workspace (render) | "This build's engine has no biome colour binding (set_biome_color), " | "Changing biome colours is not available in this version of Cartalith, " |
| CARTO workspace (render) | "the map style named in this file (%s) is not one this build has, so its variant was not shown" | "the map style named in this file (%s) is not one this version of Cartalith has, so its variant was not shown" |
| CARTO workspace (render) | "Of the ramp editor (CA-02, now live above): stop duplicate | "Of the ramp editor: stop duplicate |
| CARTO workspace (render) | "Of saving a look (CA-08, now live above): rename and delete | "Of saving a look: rename and delete |
| CARTO workspace (render) | whatever the map's resolution (GUI_GAP_REGISTER.md CA-11 -- it used to fade out as the grid got finer, and at 2048 wide it moved nothing at all).", | whatever the map's resolution.", |
| WORLD workspace | "(cartalith-engine/src/progress.rs STAGE_NAMES/STAGE_COUNT). Every row " | "(the stage list). Every row " |
| Context note | "A culture has no note binding on this screen yet." | "A culture cannot have a note on this screen yet." |
| Context note | "This kind of subject has no note binding." | "This kind of subject cannot have a note." |
| Data manager | settlements() carries no adherents dictionary until civ_belief_run does (Civilisation ▸ Religion), and 0 faiths is a different answer from 'not run' -- the same distinction civilization_workspace.gd's own faith count makes." | No faith figures exist until it does (Civilisation ▸ Religion), and 0 faiths is a different answer from 'not run' -- the same distinction the Civilisation faith count makes." |
| Data manager | "Distinct adherents keys with a non-zero count, the unaffiliated slot excluded -- civilization_workspace.gd::_religion_head_refresh()'s own measure." | "Faiths with at least one adherent, the unaffiliated group excluded -- the same measure as the Civilisation faith count." |
| Data manager | the travel library is stock-seeded from init() and the asset library is a session. All five validators are pure -- they read, and nothing here writes." | the travel library starts with its stock entries and the asset library belongs to the session. All five validators only read; nothing here writes." |
| Data manager | and the asset library's own AssetValidator.run() — 0 warnings." | and the asset library's own check — 0 warnings." |
| Data manager | 23 B/px, measured at 21.7. Reported by the binding, not modelled here -- at 16K and 32K | 23 B/px, measured at 21.7. Reported by the engine, not modelled here -- at 16K and 32K |
| Data manager | "region_export_tiles' own `visual` option -- the shaded colour raster render.rs draws, baked per tile | "The shaded colour raster the map draws, baked per tile |
| Generation info | "unknown (binding absent)" | "unknown (not available in this version of Cartalith)" |
| Generation rules | "reads (cartalith_urban::apply_wildness/apply_plot_chaos, called through the " | "reads (through the town generator, " |
| Generation rules | "Active rules %s DEFAULT_RULES -- urban_layouts() reads this set for every settlement on World rules." | "Active rules %s the defaults -- every settlement on World rules is laid out with this set." |
| Journey planner | "route_get()'s own points/km/mode. \"save journey\" in | "The route's own points, distance and mode. \"save journey\" in |
| Place editor | open water, which urban_layouts() skips rather than errors on (_umModelFor's " | open water, which the town generator skips rather than errors on (its " |
| Place editor | "Both overrides reach the drawn town. um_wall_spec branches on " | "Both overrides reach the drawn town. The wall rules check " |
| Place editor | + "walls_override and age_override before anything else, the adapter's " | + "the walls and age overrides before anything else, the wall " |
| Place editor | + "WallPlace reads them off a PlaceOverrides struct, and urban_bridge.rs " | + "placement reads them from this settlement's overrides, which " |
| Place editor | + "builds that struct from this settlement's own stored fields and hands " | + "come from its own stored fields and are handed " |
| Place editor | + "it to settlement_layout_with() -- so marking a settlement Fortified " | + "to the town layout -- so marking a settlement Fortified " |
| Right dock | "urban_layouts() at all, and reads the same way here.)") | "town layouts at all, and reads the same way here.)") |
| Right dock | "(paint_bridge.rs's own PaintEditor::commit_all).") | "(one Commit for all layers).") |
| Right dock | "stages that marks stale depends on the layer (paint_bridge.rs's own reason string per target); the " + | "stages that marks stale depends on the layer; the " + |
| CARTO workspace | "Every land way type get_roads() can emit: the generated network's four " | "Every land way type the map can draw: the generated network's four " |
| CARTO workspace | "wash has no outline at all -- build_territory_texture() is a per-cell " | "wash has no outline at all -- it is a per-cell " |
| CARTO workspace | + "still has no backing field on MapLabel (label_bridge.rs's own \"Not " | + "is still not stored on a label (it is listed as \"Not " |
| CARTO workspace | + "modelled\" note) and is not exposed here.") | + "modelled\") and is not exposed here.") |
| CIVIL workspace | "Settlement placement is not a separate pass in this port: " | "Settlement placement is not a separate pass: " |
| CIVIL workspace | "compute_civilisation runs inside generate(), reading the finished " | "civilisation is worked out while the world generates, reading the finished " |
| CIVIL workspace | + "(relations.rs), which is what puts a culture in Relationships above.") | + "(the relations code), which is what puts a culture in Relationships above.") |
| CIVIL workspace | + "civ_belief_run() reports the run it just made and a Timeline snapshot restores " | + "a faith run reports only the run it just made and a Timeline snapshot restores " |
| CIVIL workspace | + "an empty vocabulary, not an empty world: landmark_kinds() is the " | + "an empty vocabulary, not an empty world: the landmark type list is the " |
| CIVIL workspace | + "one means the engine side is not finished rather than that there is " | + "one means landmarks are not available in this version of Cartalith rather than that there is " |
| CIVIL workspace | "The panel is built; the engine binding is not. EngineBridge carries no " | "The panel is built; landmarks are not available in this version of Cartalith. There is no " |
| CIVIL workspace | + "landmark_kinds(), so there is no type vocabulary to draw rows from, " | + "landmark type list, so there is no vocabulary to draw rows from, " |
| CIVIL workspace | + "position in the last pass. landmark_rejects() lists the score, " | + "position in the last pass. The rejection list covers the score, " |
| CIVIL workspace | + "carries is a snapshot of it: civ_year_diff() records which settlements " | + "carries is a snapshot of it: the year record keeps which settlements " |
| CIVIL workspace (rivers) | + "and mouth elevation, drop, and drawn channel width -- and river_at() picks one " | + "and mouth elevation, drop, and drawn channel width -- and a map click picks one " |
| CIVIL workspace (rivers) | + "navigability is not: the only navigability test in the engine is landmark.rs's " | + "navigability is not: the only navigability test in the engine is the landmark " |
| CIVIL workspace (rivers) | are coastal (get_settlements()'s own field) -- the " | are coastal -- the " |
| WORLD workspace | which params.rs no longer defines. " | which no longer exists. " |
| WORLD workspace | only a freshly generated world does (sculpt_bridge.rs's own field doc)." | only a freshly generated world does." |

# Fifth pass, 2026-12-06

Two rows the fourth pass left (`OUTSTANDING_WORK.md`, "UI copy pass, what the fourth pass left"): the user-visible developer
wording in `engine_bridge.gd` and `viewport_host.gd`, and the two whole-paragraph gap notes. Same rules as the fourth pass.
It found the `engine_bridge.gd` strings by scanning every string literal in the two files (comments excluded) for section
signs, ruling and backlog ids, document and crate names, "this build", "binding", "rebuild", `foo()` call syntax and
"see console" (an exported build has nowhere to look, `app.gd`'s FI-04 note says the same). `viewport_host.gd` held one
(the stack-adjust refusal; `adjust_panel.gd` carried the same text and was changed with it). **Method:** every edit is a
literal-for-literal replacement in a script that asserts the old text occurs once in its file; a GDScript-aware tokenizer
strips every string literal from `HEAD` and the working file and requires the rest to be identical (6 of 6 files:
`engine_bridge.gd`, `viewport_host.gd`, `adjust_panel.gd`, `data_manager_window.gd`, `world_workspace.gd`, `_gsw_probe.gd`).
Pinned and re-pointed: `_gsw_probe.gd` pins the template-source refusal while a world generates (the old text said the
engine "predates Ruling BF" for a world that was only generating, which was untrue; it now says so). Not changed on purpose:
the `push_warning` and `gen_log` lines (a developer console, not a screen), the LOD debug overlay's `LOD z col,row` /
`in atlas` labels (a developer overlay, off by default) and the zoom readout's `equirect` (the design's own readout text).

| Surface | Before | After |
|---|---|---|
| Adjust panel | "no map overlay to hold the stack | "The map is not ready to take these adjustments. |
| Data manager | const CHECKS_GEOMETRY_NOTE := "No geometry-validity entry point exists over map layers, and that is a finding rather than a to-do. The one self-intersection check that exists in the engine ... (whole paragraph) | const CHECKS_GEOMETRY_NOTE := "Cartalith has no check for the validity of map geometry, and that is deliberate rather than a to-do. The only self-intersection check it has covers city blocks, not territory, coastline or province outlines, and cannot be run from here. An unclosed outline is normal output for the traced rings ... Ring direction is not checked either ... (whole paragraph) |
| Engine bridge | "generate failed -- see console | "the world could not be generated |
| Engine bridge | "heightmap import failed -- see console | "the heightmap could not be imported |
| Engine bridge | "the engine's flat reader refused it too | "the file could not be read as a flat save either |
| Engine bridge | "This build of the engine has no centring pass | "Centring is not available in this version of Cartalith |
| Engine bridge | "This build of the engine has no fjord pass | "Fjord carving is not available in this version of Cartalith |
| Engine bridge | "This build has no generated placement pass | "Generated icon placement is not available in this version of Cartalith |
| Engine bridge | "This build's extension has no recompute_civilisation | "Recomputing the civilisation is not available in this version of Cartalith |
| Engine bridge | "This build's extension has no civ_populate | "Populating the civilisation is not available in this version of Cartalith |
| Engine bridge | "This build's extension has no civ_seed_villages_now | "Seeding villages is not available in this version of Cartalith |
| Engine bridge | "This build's extension has no civ_seed_villages_undo | "Undoing seeded villages is not available in this version of Cartalith |
| Engine bridge | "This build's extension has no civ_auto_routes | "Automatic routes are not available in this version of Cartalith |
| Engine bridge | "This build has no conflict_add binding | "Adding a conflict is not available in this version of Cartalith |
| Engine bridge | "This build has no conflict_update binding | "Editing a conflict is not available in this version of Cartalith |
| Engine bridge | "This build of the engine has no Rock paint (GF-8) | "Rock paint is not available in this version of Cartalith |
| Engine bridge | "This build of the engine did not say whether Rock paint is saved; a build from before 2026-10-18 | "This version of Cartalith did not say whether Rock paint is saved; an older one |
| Engine bridge | "This build has no region reading. Update the Cartalith library | "Reading a region is not available in this version of Cartalith. Update Cartalith |
| Engine bridge | "This build cannot preview edits. Update the Cartalith library | "Previewing edits is not available in this version of Cartalith. Update Cartalith |
| Engine bridge | "This build cannot apply edits. Update the Cartalith library | "Applying edits is not available in this version of Cartalith. Update Cartalith |
| Engine bridge | "This build cannot paint a region. Update the Cartalith library | "Painting a region is not available in this version of Cartalith. Update Cartalith |
| Engine bridge | "This build cannot preview a colour. Update the Cartalith library | "Previewing a colour is not available in this version of Cartalith. Update Cartalith |
| Engine bridge | "New world from selection failed -- see console | "The selection could not be made into a new world. |
| Engine bridge | "this build cannot move items between slots | "Moving items between slots is not available in this version of Cartalith. |
| Engine bridge | "This engine build has no Markdown Vault support — rebuild the GDExtension | "The Markdown Vault is not available in this version of Cartalith |
| Engine bridge | "this engine build predates Ruling BF | "A world is generating; try again when it finishes. |
| Engine bridge | "this engine build predates Ruling BF | "Note templates are not available in this version of Cartalith. |
| Engine bridge | "this engine build has no Insert template | "Inserting a template is not available in this version of Cartalith. |
| Engine bridge | "this engine build has no note creator | "Creating a note is not available in this version of Cartalith. |
| Engine bridge | "this engine build has no link resolver | "Following links is not available in this version of Cartalith. |
| Engine bridge | "this build cannot tick a task | "Ticking a task is not available in this version of Cartalith. |
| Engine bridge | "this build cannot decode a GIF | "GIF notes are not available in this version of Cartalith. |
| Engine bridge | "this build cannot read a chronos block | "Chronos blocks are not available in this version of Cartalith. |
| Engine bridge | "this build predates the backlink index | "The backlink index is not available in this version of Cartalith. |
| Engine bridge | "This build's extension has no landmark_run | "Landmark generation is not available in this version of Cartalith |
| Engine bridge | "This build's extension has no viewshed refine | "Viewshed refinement is not available in this version of Cartalith |
| Engine bridge | "the engine is busy or has no name styles | "Name styles are unavailable: a world is generating, or this version of Cartalith has none. |
| Map viewport | "no map overlay to hold the stack | "The map is not ready to take these adjustments. |
| WORLD workspace | "gap": "Ported, and live -- this row said \"not ported\" until 2026-09-03 and was wrong. Köppen-Geiger is cartalith-climate/src/koppen.rs (compute_seasons, build_koppen, ...) ... (whole paragraph) | "gap": "Köppen-Geiger climate classes are available: pick Layers ▸ Climate ▸ Köppen climate to draw them. Two limits apply. The seasons they need are not worked out in this stage; they are computed when that layer is first picked, which takes two more temperature and weather passes, one for each solstice. And no dial below sets the classifier's rainfall scale, which is fixed at 3000 mm." |
