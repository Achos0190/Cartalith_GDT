# Outstanding work

> **A router, not a status record.** Each line says what is left, who owns it, and the symbol to check.
> **`cartalith-native/docs/STATUS.md` wins on any status**; a line here that disagrees with it is a bug in this file.
> History, evidence, struck rows, count logs and the contradiction log are in `archive/OUTSTANDING_WORK_ARCHIVE_2026-11-22.md`
> (old "`OUTSTANDING_WORK.md` §N" citations resolve there). Re-open a line at its symbol before scheduling it
> (`MISTAKES.md` preflight). When a line is done, delete it here and record it in `STATUS.md`. No "done" column.

Rebuilt from the archive on 2026-11-22 at the owner's request (*"Maybe only keep the things that really need to be
done on the list"*). "(verify)" marks a line that is probably done but not proven at its symbol.

## Next, in order (owner)

2. **River follow-ups, what is left** (built 2026-11-29: the sea reach, the merged-run bind, the probe runs; STATUS "River follow-ups"): (b) RR-T2 in the app has no world with two or more stream towns: 0 of 202 to 230 river towns are stream-ranked on seeds 483920, 912345, 246371, 83744 and 51203 at 384 and 483920 at 2 048 (`_rivertown_probe.gd --seed N --quick`), so quay and port counts and stream frames wait on a world that has them; "not river-front typed" is open by design (the town stays river-kind typed). Also open, pre-existing: the probe's staircase-halved and smoothness bars fail on origin/main (129 -> 95 at 384; median turn 51.8 degrees at 2 048), and its City Viewer frames come out near-empty. Owner `RIVER_REALISM_SCOPE.md` RR-T1, RR-T2.
2a. **Ruling HU's leftovers** (built 2026-11-23; STATUS "Ruling HU", evidence `docs/evidence/town-on-bank-hu-2026-11-23/`): (a) the marker call after a terrain change is **built** (2026-11-29, STATUS "Zoom regression: the terrain-change marker call"): the markers' job and the bank points' job build the drawn water and the setback's fields on their own threads (2048 cells, map first: 369 to 594 ms before, 9 ms after). Open: the **river geometry** (`drawn_river_runs` -> `river_geometry_any`, 30 to 54 ms at 384) is still built on the main thread, by whoever asks first: the map's colour texture (`build_color_texture`, 1.5 s at 2048 and 0.1 s at 384, a sea-level step's own cost) asks first in the app, so the marker call finds it warm; moving it needs `river_draws` over an owned snapshot of `WorldState` (a larger change, and the map would still need it), and the `StrokeIndex` (`bank_ready`, at most 2 ms at 384) stays beside it; the drive's OPEN case (two failing checks, before and after) is **traced to its call, not instrumented**: `get_roads` -> `route_drawn` reads the exact `market_points()` on the main thread (a way is drawn from the exact table), 0.8 s at 384 and 3.6 to 7.7 s at 2048 in `tools/marker_async_drive.gd` (the app's own open path may prewarm it, not checked); (b) 912345 #25 at 384 (no crossing in HN either) has a long chain and still finds no landing pair; (c) "a press at the drawn point finds it" fails for 83744 #3 and #85 at 384 in HQ's build and this one (not traced); (d) 83744's housed p10 against HN 91.0 -> 89.8 (its least housed towns are not ferry towns; not traced). **CS-0 measured 2026-11-23** (`COASTAL_SETBACK_RESEARCH.md` section 7): the research's go/no-go passes (31 % of coastal towns at 2 048 have a reason; heights resolve at 2 048, not at 384). Coast at 2 048: town bodies mostly at the water, but the market point 100-150 m back in most (25 of 36 by the market, 21 of them with houses within 40 m of the sea; 4 whole towns back with no reason); 5-6 at the water despite a reason. Rivers: 77 % on the bank with no reason, 20 % on a flagged floodplain, where section 3.4's walk finds a terrace for 40 of 51 at 2 048 (30 of 253 at 384). Owner to weigh three points (section 7.7) before CS-1.
2b. **Ruling HS's leftovers** (built 2026-11-23; STATUS "Ruling HS" and "Ruling HZ", `COASTAL_SETBACK_RESEARCH.md` §8.3): (a) the guard keeping 483920 #30 back for its crossings is **built** as Ruling HZ (2026-11-24; CS-3's landings stay later); open: (b) B-FK1's badged hamlets with no quay 29-36 m from the drawn sea (CS-3's landing hard not built), (c) boxes under 2 % sea not coastal to the rule; CS-3's Inspect line.
3. **Builds only when the owner asks.** Built 2026-11-30: v.26.11.30-002 from `c9c717ce`, includes Ruling IL (`c46c0348`) and IA-0 to IA-7 -- APK and signed installer in the D: folder (STATUS "Build"), not installed on any device. Device checks due: install it on the 6T and the Pad; vault connect on the Pad and 6T (`908b2fd1`'s four steps; delete the 6T's empty `CartalithScratchVault` after), routes at zoom, the TL-5 arm64 town. 
4. **The small open rows** (each under its area below): Ruling GB's leftover towns (re-measured 2026-11-30; the row under Towns has today's figures).
5a. **Ruling IA: reorganise the tools and context menus** (grouping and placement only; the mockup's graphics are not integrated; **approved at the defaults, Ruling IK**, 2026-11-29; build IA-0 to IA-7 in order): proposal and mockup (2026-11-29, `MENU_REORGANISATION_PROPOSAL.md` section 9; mockup `design/menu-reorg-2026-11-29/index.html`; STATUS "Menu reorganisation proposal"). **IA-0 to IA-7 are built** (STATUS "Menu reorganisation IA-0 and IA-1", "IA-2", "IA-3 and IA-4", "IA-5" and "IA-6 and IA-7"; evidence `cartalith-native/docs/evidence/menu-reorg-ia0/`, `menu-reorg-ia2/`, `menu-reorg-ia3/`, `menu-reorg-ia5/`, `menu-reorg-ia7/`). Left by IA-5: the Journey planner's Shift+J as a row accelerator (D-5, IA-3's note); the icon card's Show settlement / Show landmark rows (2.17); a ☆ on the phone's selection sheet (it has no header to hold one); the province card row stays dropped until the engine answers a cell's province. Left by IA-6: the user-visible Rust strings that still say "point of interest" (`poi_bridge.rs::NOUN`, `pack_report.rs`'s family label, the vault template heading in `template.rs`, which names a folder in users' vaults and needs a migration call). Submenu parent rows and rows that run nothing still have positional ids (`tools/ia3_dump_diff.py` compares them by text). Before the refactor. The audit (`MENU_FUNCTION_AUDIT.md`, verified on Opus) is done.
   Design inputs from the audit still open: no fit or zoom control on the desktop (G-1); no phone home for bookmarks
   (G-13); dock-only actions outside the command index (G-7); five names for the Pins tool (P-12); the selection-scoped
   actions of section 2.17; the stale menu paths (T-1 to T-7, T-9, T-10).
6. **The codebase refactor** (`CODEBASE_REFACTOR_PROPOSAL.md`; inventory `CODEBASE_INVENTORY.md`). It absorbs the
   serial generation floor (Ruling FL item 3, see Performance).
7. **World-scale terrain** (`WORLD_SCALE_TERRAIN_PLAN.md`; parked until the refactor). It absorbs ZR's no-go decision
   and FG's open bars (see Terrain).
   - Ruling FH: the save prompt for refined levels and the disk-cap setting (parked here, since ZR is a no-go).
   - Ruling GV (cut-out modes and provenance; folded into the plan, parked with it): a `region_source` manifest, a generation-rules version and field digest in every save, cell units in ground units, a warning on Generate over a region world, Regenerate region from source (plan §9). Free B (Re-simulate region) dropped by the owner.

After the whole list: the **performance pass across devices**, then the small Cartalith model (Ruling ID: SL-0 go/no-go first; Qwen3.5-4B; local Qwen3.8-27B teacher unless the Anthropic terms allow Claude; review by Claude Opus with Fable as advisor) (owner, 2026-11-08), then the LLM line (priority order:
GUI, then engine, then the LLM interface).

## Open work by area

### Timeline and story

### Towns and urban layout
- **Owner report 2026-11-23, what the road attachment left** (the attachment itself is fixed under `civ.bank_sites`, `STATUS.md` "Roads meet their towns"): (a) **the markers' table is not the laid-out market** for street villages and harbour towns (`bank_site::market_points` reads `um_market_offsets` without laying the town out): the map draws a road end at the plan's market with the town layer on, but the marker itself stands up to several hundred metres from it (4096 #130, 384 #19); (c) **ends left at their own bank**: 40 of 403 road ends on 51203 at 4 096 (45 to 61 of about 370 at 384) stop at the bank across from a town that has no crossing there, by rule; a town crossing for them is the town layout's (`urban_town_bridge_search`), not the road's; (d) **clean-world findings, not fixed** (census, 51203 at 4 096, app defaults, switch on): one walled town with no street near its market and an empty ring (#24), 1 ungated wall run and 3 street edges over the drawn river; and the owner's mixed-switch world (bank sites on, `urban_river_smooth` off) puts 2 191 buildings over the drawn river with the switch on, against 3 576 off: `civ.bank_sites` is built against the drawn river, which only `urban_river_smooth` hands the town (the other lane is finding why a new world got those switches off). The sea half landed separately (`77bfe5e7`, `MapOverlay._attach_route_ends`).
- Ruling GB leftovers, re-measured 2026-11-30 on today's defaults (`docs/evidence/gb-remeasure-2026-11-30/`; the 11-17 indices are other settlements now, so items are re-measured as classes): **under 70 % housed** in the app world (`_towncensus_probe.gd`, bank sites on) at 2 048: 1 town of 38, 483920 #0 (river-mouth capital, 63 %); at 384: 246371 #2 41 % (a 1.6 km river point, 1 616 m ferry); census world 0 at both sizes (min 87 %). **912345 #2 at 2 048: walled ring round the market empty**, houses across the river at the bridge, 73 % (138 % with bank sites off). **Over-housing**: 6 app towns over 150 % at 2 048 (max 173 %), census max 200 % (246371 #27). **Wall/hull max 1.33** (census 2 048, 912345 #15; was 1.25). **Unbuilt patch inside the wall**: census 483920 #20 14.2 ha. **The 1.6 cap** binds on 1 of 38 app towns (483920 #0); raising it to 3.0 moves that town 63 -> 61 % (no gain). The old 246371 #0 thinning and #11 wedge cannot be re-identified. `urban_growth_water_widen`, `urban_town_bridge_search`, `generate::WATER_WIDEN_CAP`, `bank_site`.
- Settlement #6 with `urban_riverbank` on: growth gathers at the box edge (river port far from the town). `grow`'s `d_m`.
- City Viewer: a bay town's smoothed shore has no shallow band of its own. `urban_shore.gd`.
- Ruling EX: `um_site_profile`'s half-cell river distance (golden-pinned; needs a re-baseline ruling); the Map view's suitability layer shows the frontage term off. `sample_bridge.rs`.
- Town pins: the painted icon set has no `temple`; a landmark hidden by Ruling FC still suppresses its generated icon at its cell. `PinMarker.KIND_ICON`.
- Landmark M8: six kinds still `buildable: false` (saddle, river crossing, temple, pilgrimage site, tomb, monument; the four cultural ones need designs). `cartalith-civ/src/landmark.rs` `kinds()`.
- Alignment-audit gaps (D29/H, history in `archive/ALIGNMENT_AUDIT.md`): economy district fills (oreyard, fishery, sawyard, granary, warehouse), generated-but-undrawn urban layers, region export omits `params.json`, `snow_aspect_c` has no control.

### Rivers, water and terrain generation
- Ruling IL remainder (STATUS "Ruling IL"; `hypsometry_il`): the Earth band values are now cited (`docs/evidence/lowland-remap-il-2026-11-29/earth_reference.md`: NCEP/NCAR R1 2 m air temperature, 1991-2020, computed per band, R2 as a second reading) and **do not confirm "within 3 C from 80 N to 50 S"**: against Earth's land below 500 m IL is within 3 C in 11 of 18 bands and beyond at N0 +3.6, N40 +5.3, N50 +4.1, N60 +3.4 (R2 +2.6), S0 +3.6, S60 +9.0, S70 +6.7; the offsets are the climate model's, IL equals the remap-off world within 0.6 C; the planet's sea is 2.6-3.0 C warm (global 14.2 and land 9.3 are near Earth's 14.2-14.7 and 8.5-9.0), so a warm-sea / mid-latitude offset is an owner call on the climate model, not a remap defect; all frozen land is 19-33 % above II's at 800-2 400 km (owner's guide about 15 %; the 3 km band is under II's); median land 0.9-1.1 km. The planet's southern polar bands run 3-24 C warm in every arm but IJ: the climate model is hemispherically symmetric (`compute_temperature`'s `pole_temp` at both poles), not a remap defect; a colder southern pole would be a model input for the owner to call. `IL_KEEP_SHARE`.
- **Ruling IM** (owner, 2026-11-29): river legs' current from discharge and slope (upstream always costs on a flowing river), distances along the drawn river; hidden switch, new journeys only. **Measured and scoped 2026-11-30: `RIVER_LEG_CURRENT_SCOPE.md`** (IM-0 done, STATUS "Ruling IM: river-leg current measured and scoped"); next IM-1 to IM-6 on its defaults (Q1-Q8). A channel stage already reads discharge, not slope (`JpWorld::channel_score`), and saturates at Strong on 81-93 % of navigable km; legs walk the drawn rivers up to a cell to the side (95-100 % of cells within one cell) and measure 2-6 % short of the drawn line. `river_class::condition_from_score`, `jp_calc_water_ex`, `jp_river_candidates`.
- Ruling II remainder (STATUS "Ruling II"; `hypsometry_ii`): lake area is 0.76-0.82 of the switch-off world's at 800-2 400 km (Ruling IH alone: 0.58-0.64); seed 83744 keeps its 20 % loss (its pooled basins are few in every arm, cause not measured), and the belt skirt's 95th-percentile slope did not fall (median did). At 2048 x 1311 (912345, 800 km) Lake Impvalcastra comes back and its dried bed's hard-edged rings are gone; small orange patches stay on its north shore. Whether more is wanted is the owner's call. `docs/evidence/lowland-lakes-ii-2026-11-29/`.
- Ruling EV: basin capture affects 0.05-0.09 % of land (two candidate designs, `DELTA_GEOMETRY_RESEARCH.md` §14.8); small knots where rivers meet.
- River realism RR milestones not yet built (verify against `STATUS.md`). `RIVER_REALISM_SCOPE.md`.
- Lake balance: the owner's 51203 window not re-measured; removed share 93/65/65 % vs harness 74-90 % unexplained; never looked at windowed. `apply_lake_balance`.
- Multi-ridge orogenic belts (v2.36 multi-sheet belt, v2.35 junction fix): scheduled (Ruling AP), not built; scope into batches first. `RC_ENGINE_CHANGES.md` §6b.1-2; `cartalith-terrain` (no multi-sheet field exists). Fit-scale mountain breadth waits on it.
- GF-9 switch-on: re-measure every switch-on bar on today's app worlds, switch on what passes (Ruling EA item 5); GF-8's Rock drafts saved with it. `GEOLOGY_FIRST_SCOPE.md` §5.2, §7; `geology_processes`.
- Landslip and pinnacle landforms (Ruling BG): write the scope first. No scope document exists.
- Volcano gully spacing by type, depth capped by the cone (Ruling CO item 2; measure first). `EDIFICE_GULLY_SPACING_CELLS` (still 4 cells).
- Edifice radius floor at Earth width (Ruling CO item 4; measure first, then options to the owner). `stamp_one_volcano` `rad_cells.max(2.0)`.
- Volcano leftovers: supervolcano caldera lake an exact ellipse at x4; maars rare from site refusals. `VOLCANO_APPEARANCE_RESEARCH.md`.
- Ruling FF leftover: road crossings on low-flow map river cells cost nothing (gate on order instead moves every road; owner call). `civ_river_crossing_cost`.

### Rendering, 3D and export
- 3D-4 to 3D-8 (lit drape, sea and atmosphere first). `3D_VIEWPORT_SCOPE.md`; `shell/view3d*.gd`.
- Render target gap list: the open gaps. `RENDER_TARGET_GAP_ASSESSMENT_2026-10-17.md`.
- Ruling FG bars B1, B4, B5 (x4-x32) need real sub-cell landforms; goes with world-scale terrain.
- Snow aspect term: acceptance measure (LOD-D4 bar 1b) not met and found biased. `TerrainAppearance::snow_aspect_c`.
- Deep-zoom diamond lattice: the owner's re-check on a real world; candidate (c) only if residue remains. `relief_lowpass`.
- Export: an owner look at `EXPORT_URBAN_MIN_BOX_PX` (75 px: no town plan at any width on a 1 200 km world); Android tile/frame measurement. `map_overlay.gd`; `EXPORT_SCOPE.md`.
- ET-C2 and Curves, live stack edit at 2048x1312 (measured 2026-11-23, release DLL, other lanes loading the machine; `docs/evidence/render-rows-2026-11-23/`): a stack edit costs about 0.46 s more than the base colour render (`color_texture()` 880 ms with no stack, 1 342 to 1 393 ms with one) and the shell's whole map refresh is 1.05 to 1.12 s per edit, so a drag runs at about 1 frame a second whatever the kind (Curves, Levels and Hue/Sat/Light cost the same) and no per-kind fix reaches 33 ms. The base render is the larger part, so the design question is a drag preview (cached pre-finish bytes, a lower-resolution pass, or the GPU), not a hot spot. The bank seam holds: under a strong water-only stack the river texture and the base agree to 1 LSB at every river-free pixel more than 16 px inside the border, except one pixel at 2 levels. `render.rs` `finish_rgb`; `adjust.rs`.
- ET-D2/D3: a pen's press point (the first dab) carries no pressure, by construction (a press event has none, `world_workspace.gd::_paint_click`), and a held motion whose pressure reads exactly 1.0 or 0.0 with no tilt is not latched as a pen (`StylusInput.has_pen_signature`). No frame of a real pen stroke was lost in anything measured here; a fix means deferring the press dab by one motion event, which changes taps. Device-only (the OnePlus Pad 3 and Stylo 2). `map_overlay.gd::_emit_stroke_sample`.
- **Zoom regression (priority; its three named causes fixed, 2026-11-24 and 2026-11-29; evidence `docs/evidence/zoom-regression-2026-11-23/`):** what is left is a residual. `_zoomcost_probe` (desktop 1600x900, release DLL, vsync off, 24 notches, frames over 16.7 ms) on 2026-11-29: this tree 44, 26, 33 (median 33; 2-7 cargo/rustc processes running); with `--bank off` 19, 56, 8; the 2026-09-28 tree (`7063f4d7`) gave 22, 21 on 2026-11-23. Not attributed: trace the first settlement chunk and the overlay rebuild frames again (`bank_async_2026-11-29.txt`) before naming a cause.
- Zoom residual (measured 2026-11-24, desktop 1600x900, release DLL, vsync off, 2048x1311 seed 24601, 24 notches, `_zoomcost_probe`; the machine was never quiet, 0 to 36 cargo/rustc processes and other lanes' Godot windows in every run, so the frame counts below are loaded counts): the bar (17 or fewer frames over 16.7 ms per run) is NOT met: see `STATUS.md` for the numbers. Still unattributed: about 50 frames a run at 17-25 ms with no overlay chunk drawn (idle floor 10.9-11.8 ms against 9.4 on the September tree in the same hour; the tile install and `zoom_step` at notch 4, where the pyramid starts, 10-22 ms). `viewport_host.gd`, `map_overlay.gd`; the next measure is `--overlays hidden` on both trees to separate the map's own frame from the overlay's.
- Raisz pictograms, mappa-mundi icons, Ordnance Survey symbology (Ruling BI): each needs a scope first.
- Print sheet (PDF) export: no PDF writer exists (`export_options.rs` `FORMAT_NAMES` is PNG, BigTIFF and JPEG). Was a disabled `File ▸ Export` row until IA-3 took it out of the menu (Ruling IK Q5). `menus.gd::_build_file_export`.
- VTT battle map export (grid and walls): no grid calibration, wall or light data is computed. Was a disabled `File ▸ Export` row until IA-3 (Q5). `menus.gd::_build_file_export`.
- 3D view anti-aliasing and anisotropy settings (MSAA off/2x/4x/8x, anisotropy 1-16, `DCC_SHELL_SPEC.md` §2.5): none built; the 2D map has no use for them. Was a disabled Preferences row until IA-3 (Q5). `view3d.gd`.
- 3D viewport defaults (§2.5: detail, light, flatten oceans; relief exaggeration is Preferences ▸ 3D height): detail and light are not wired. Was a disabled Preferences row until IA-3 (Q5). `view3d.gd`.

### Civilisation, routes, planner and military
- Military: DL Q8, measured 2026-11-30 and nothing built. The owner owes questions Q21-Q23 (below). `manpower.rs` `manpower_with_levy_bonus`; `ECOLOGICAL_ARMY_TERM_SCOPE.md` §10.15-§10.16.

### Desktop, tablet and phone shell
- Ruling IF leftover (`STATUS.md`, "Ruling IF"): the town plan's title follows a settlement name's rename and hide but is not movable or resizable by the Label tool (owner's call whether it should, `urban_layout_look.gd::_draw_map_title`).
- Godot 4.7.2 delivers `parse_input_event` gestures twice (`580900b5`): the map's magnify and pan and the City Viewer's pinch are guarded (`STATUS.md`, "Touch grab and gesture guards"); confirm on a device whether a real Android pinch doubles.
- **Owner report 2026-11-23, landmark and every other pin kind did not scale like settlement pins: built** (`STATUS.md`, "Pin size law"; probe `godot-project/_lmsize_probe.gd`, runner and mutant `tools/lmsize_run.py`, frames `docs/evidence/landmark-size-2026-11-23/`). Not yet device-checked on the Pad or phone. Open from it: placed icons now size by the shared law too (`_icon_radius`, no floor), which changes their on-screen size at every zoom and is for the owner's eye; the engine's icon resize handle (`icon_handles`) still has its own formula.
- **Owner report 2026-11-23, "on the phone its impossible to modify existing labels": built** (`STATUS.md`, "Labels on touch"; drive `godot-project/tools/labels_touch_drive.gd`). Still open from it: the Labels category in CARTO's phone sheet was not reached by a synthetic finger scroll, so confirm on a device that the category row is reachable; the tablet's other dock sliders now fill their 44 px line, so re-measure the tablet shell's slider rows on a device.
- Icon and pin touch drags (`STATUS.md`, "Touch grab and gesture guards"): on touch a selected icon's resize handle lies mostly under the icon's own pick box (phone zoom 347 %: handle r 6.4 cells, the box still hit 5.25 cells out along it), and the box wins there, so a finger can resize an icon only from the rim of the circle (`cartography_workspace.gd::_on_icon_click`); the owner's call whether touch needs another resize route. Not yet device-checked.
- Touch scroll census coverage (`tools/shell_batch_b_census_drive.gd`; the measured fixes are in `STATUS.md`, "Touch scroll in windows"): the census does not drive the Journey planner (the tablet and phone view swap, the desktop window), the native file pickers, the Context tab windows, the City Viewer tabs past the first, or any window that only opens in a world state it never builds. `ramp_bar.gd` owns its drag on purpose and stays out.
- Phone: the Splat/Biomes probes (Ruling EH item 1 follow-up; owner decision pending).
- Phone 2026-10-26 finding, device only: SwiftKey IME duplication when editing the Save-as name with `adb` key events (unverified with a human typist). `dcc_shell.gd`.
- BUILD_ANSWERS §3: Data manager screenshots for the owner's approval. `data_manager_window.gd`.
- BUILD_ANSWERS §4: content descriptions, dynamic type, the 48 dp sweep, screenshots.
- `DCC_SHELL_SPEC.md` §11: the 51 stale citations (as parity rows).
- Map context: F5 ring slot replacement (later). `MAP_CONTEXT_SCOPE.md`.
- Point Godot's remote debugger at the Android build to read the node tree off the device (owner suggestion). `ANDROID_BUILD_SCOPE.md`.
- UI copy pass, remaining surfaces: listed at the end of `cartalith-native/docs/evidence/ui-copy-2026-10-26/COPY_CHANGES.md`.
- Data manager routes with no engine (`DataManagerWindow.ROUTES` kind "gap"), each out of `Records ▸ Sources & validation` since IA-3 (Ruling IK Q5) and still listed, with its reason, inside the Data manager window: External Sources, Connected Sources, Source Registry, Check Data, Repair / Normalize. Also `File ▸ Import ▸ Maps (tiles)`, a gap the move table kept in the menu. `data_manager_window.gd::ROUTES`.
- The Data manager's always-disabled "Locate" button on every validation row (audit X-5; Q5 lists it): left by IA-3, which changed menus only (window internals unchanged, audit §2.18). `data_manager_window.gd::_checks_locate`.

### Vault and save format
- Ruling GZ's device leg (TL-5): **ran 2026-11-23 on the 6T: 33 of 34 unchanged, 1 drawn differently** (seed 483920 world frozen on x86-64; "Dagrhurnridge", index 13, recipe and `site_hash` agreeing; the same file on x86 34 of 34). **Mechanism found off-device and fixed 2026-11-30** (`docs/evidence/vault-rows-2026-11-30/`): one ulp on a town context's road paths, river path, river width or water shares re-lays up to 18 of a world's 36 towns as "changed" while `site_hash`, which rounds those inputs, agrees; the new hidden switch `urban_snap_inputs` (on in the app, off on load without the key; `town_freeze::snap_world_inputs`, rules v12) rounds every such real to the digest's quanta first, and with it on the same one-ulp sweep leaves every town unchanged. **Still open, on a device:** (1) the re-check with the next APK: freeze a seed 483920 and a seed 912345 world (36 towns) on x86 with this build, reopen each on the 6T (Records ▸ Check frozen towns), expect all unchanged; (2) which call rounds differently on arm64 is not pinned (no arm64 emulator on this machine): the per-machine inputs are the drawn river network recomputed on open (`WorldGen::river_draws`, `urban_bridge::drawn_river_runs`) and the bank origin (`bank_site`, std `hypot`/`cos`/`sin`); the 23 November file (switch absent, so off) on the next APK shows `• Dagrhurnridge: ... (differs in <member>[<index>] ...)`, paste the line. `TOWN_LAYOUT_SAVE_SCOPE.md` §8.
- **Android vault connect, device check owed** (owner report 2026-11-23, fixed off-device: STATUS "Connecting a vault on Android"). On the next APK, run the four checks in `cartalith-native/docs/evidence/vault-pad-2026-11-23/README.md` on the Pad, then the 6T (`adb logcat | grep vault-saf`). `vault_saf_android.gd::_query`, `grant_is_held`. **Add, built 2026-11-28 (STATUS "Vault rows"; check on the same two devices):** (a) a refused connect (revoke the folder in Android settings, then Connect) shows its reason inside the vault window and no address, on the 6T and the Pad; (b) a vault connected read-only (`isWritePermission` false) says so at connect and refuses a save in words; (c) `adb logcat | grep vault-saf` after a save on a real provider: the write went through a `.<name>.cartalith-tmp` sibling and left none behind, and `ls` of the vault folder shows no dot-file; (d) edit a note in the Files app, return to Cartalith with the note open: it reloads (clean) or raises the conflict banner (typing); delete it in Files: the deleted-note banner; (e) the folder is named by its leaf (`Vault`), never `content://`, in the vault window and Data.

### Assistant (LLM) — after GUI and engine
- `llm.first_byte` has no probe assertion of its own: it was checked end to end by running `_llmpanel_probe` with `CARTALITH_TRACE=info` and grepping the trace file (10 records, no prompt, key or note text), but renaming it leaves the probes green.
- Live runs on tablet and phone, Describe-place prose, the hosted wire. `LLM_ASSISTANT_SCOPE.md`.
- Region edits: a multi-zoom look at each stamp, a ridge chord across strokes, a per-cell cost, a quality bar for real models; the noise operation. `LLM_ASSISTANT_SCOPE.md` LLM-7, s.5h.
- Undo-and-regenerate: hand edits dropped by Apply's discard question are not restored.
- Rust request builder has no private-note check of its own (the shell is the one gate). `llm_stream.rs`.
- Action catalogue: review the `unreviewed` rows; a name-to-settlement lookup; AC-6 (a forcing harness first). `ASSISTANT_ACTIONS_PROPOSAL.md`.
- Model list: record real list replies (OpenAI, OpenRouter, Gemini, vLLM); embedding filter; a tools mark. `models.rs`.
- Profiles: phone quick-bar/ring switch; per-profile `rag_pre`/`rag_tools`. `llm_profiles.gd`.
- Grounded prose: the third-of-runs dead Send click; empty 25 km neighbour facts without villages. `place_facts.rs`.
- Retrieval RK-8 to RK-11 live runs (owner-run model passes). `RAG_KNOWLEDGE_BASE_RESEARCH.md` §8.4.
- Consent: a real LM Studio, a remote host and a device. `llm_consent.gd`.

### Performance, GPU and memory
- Serial generation floor (priority floods, in-place jump floods, D8): goes into the refactor (Ruling FL item 3); each needs a ruling and re-baseline. `PERFORMANCE_BENCHMARKS.md` §12.6.
- Pad 3: the `RAYON_NUM_THREADS=1` column; in-app timing of `absorb()`, `warm_render_caches()` and first draw (`bridge.last_generate_ms`).
- GPU: the Erode op's thermal pass not checked across devices; the integrated Radeon not re-run at 16k. `erode_op`.
- 16k/32k: 32k not completed (commit limit); the unbroken-out 150 s of Tectonics; GPU at 32k (2 GiB limit). `PERFORMANCE_BENCHMARKS.md` §13.
- Stream power on GPU: SP-G0 measure first. `GPU_STREAM_POWER_SCOPE.md`.
- `build_water_bodies` on GPU (large, research). `GPU_LAYER_INTEGRATION_SCOPE.md`.
- Tiled GPU compute beyond `gpu_warp`'s band split. `HARDWARE_ACCELERATION.md` §18.
- Multi-GPU "Split tiles": nothing left to split since Ruling EZ item 3 moved the domain warp to the CPU; a mode needs a stage that splits. Was a disabled `Preferences ▸ Multi-GPU mode` radio until IA-3 (Q5; its id `ID_LIST_GPU_MODE + 1` stays reserved). `menus.gd::_build_gpu_mode_menu`.
- Multi-GPU "Alternate frames": not built (only the 3D view could use it). Was a disabled radio until IA-3 (Q5; `ID_LIST_GPU_MODE + 2` reserved). `menus.gd::_build_gpu_mode_menu`.
- VRAM fallback "Reduce working res": nothing computes a stage at a reduced grid. Was a disabled radio until IA-3 (Q5; `ID_LIST_GPU_FALLBACK + 1` reserved). `menus.gd::_build_gpu_fallback_menu`.
- EF-9.5 (incremental importance refresh after an edit): no function; no ruling drops it, but the cache it targeted is gone and the boost field rebuilds whole off-thread (Ruling CL item 4). Build only if an edit-to-redraw delay is measured (`ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` §8.3). Discrete-model engine half (`subdivision::select_tiles`, `PolicyField`) is test-only: the refactor (queue item 6) decides drop or keep with the rest of the dead-code sweep.
- Memory: lower the suitability plateau only if the handset peak says so. `MEMORY_OPTIMIZATION_SCOPE.md`.
- Search field lag of 10-40 s on the 6T (not reproduced on desktop): time a keystroke on the device.

### Discipline, tests and documents
- Ruling BK: annotate existing code for a human auditor (large). Count with `cartalith-native/tools/find_gaps.py`; the live batch log, the scan's blind spots and the next order are `cartalith-native/docs/evidence/bk-annotation-batches.md` (batches 1 to 34 are in the archive). After batch 37: Rust 108 items / 258 tests / 54 consts left, shell 0 undocumented `func`s (batch 37 closed all 388; the scan does not count shell constants or comment accuracy, so extend it before calling the shell annotated); worst `cartalith-urban` (26/192/24), `cartalith-civ` (49/43/3: `town_freeze*`, `urban_adapter*`, generated goldens), `cartalith-engine` (21/17/6, the hypsometry lane), `cartalith-godot` (11/1/21: the `town_layout_bridge*` files and a generated fixture). Generated test files (`golden_parity_*`, `tile_biome_fixture.rs`) cannot be annotated by hand: put the docs in their capture scripts in `tools/`.
- Defects left from the annotation pass (batch 36 and 37; not fixed, comments only): `right_dock.gd::setup`'s world-replaced handler leaves `CTX_ROUTE`, `CTX_FACTION`, `CTX_MEASURE`, `CTX_CONFLICT`, `CTX_REGION`, `CTX_WILDLIFE` and `CTX_HISTORY` holding an index into the world that was replaced (the code's own comment names it as unmeasured and unfixed); `cartalith-godot/tests/ac4_live.rs` and `ac2_live.rs` `dechunk` read an unparsable chunk length as `0` and end the body there, so a garbled reply looks like a short complete one (test harness only); `find_gaps.py` flags a `mod tests;` that lives in a sibling directory or under `#[path]` although its file opens with `//!` (script false positive).
- (held: no HTML work, owner 2026-11-29) Reference: v2.71's function index and drift file (the file is in `reference/`; neither exists). `RC_ENGINE_CHANGES.md`.

### Device passes (owner-run)
- **Quick bar `+` on the Pad** (owner report 2026-11-29, fixed off-device: STATUS "Quick bar glyphs on Android"). On the next APK open the tablet quick bar and confirm the `+` and, with many pins, the `…` chip draw; then `adb -s <pad> pull /system/fonts` and `/product/fonts` into a folder and run `python -I -X utf8 cartalith-native/tools/font_coverage.py <folder>`: any `NONE` line is a glyph empty on the Pad (add a subset symbol font then). `quick_bar.gd`, `_glyphcover_probe.gd`.
- Ruling IF on the 6T and the Pad: select, drag, resize and hide a settlement's name with the Label tool; the right-click card (hold) on a hand-placed name.
- Timeline restyle on the 6T and Pad, and the owner's own vault through the import prompt (the ladder leftovers' device legs).
- MS-10 on the 6T, a tablet and a 4K window; MS-1 B7, B9 export half, B10. `MOBILE_SHELL_PROPOSAL.md`.
- VE-0, VE-4 (SAF), VE-8 (toolbar over the real keyboard, both orientations), VE-7's Android picture read; Vault milestone 4 (`vault_saf_android.gd` first run 2026-11-23, failed, fixed off-device: see Vault and save format).
- CQ-5 on the Pad; CQ-6 6T bars; CQ-8's Android share sheet and picker; CM-4 pen barrel and haptics; F5b edge sliders on the Pad.
- Pen: SP-0, SP-2 to SP-7 and the Tool fan target (`STYLO2_PEN_PROPOSAL.md` §11); the Stylo 2's pressure, tilt, hover and palm through the Stylus tester; SH-2's `disable_scroll_deadzone` (measure first); ET-D5 brush controls on real pen and touch.
- The VIBRATE permission on the 6T (`adb logcat | grep -i "VIBRATE permission"`); the rest of SH-0 (`wm density`, `getevent -lt`, `dumpsys input`).
- Welcome idle-mode fix, menu-drag fix, central touch-scroll fix and the two scroll reports on the handset.
- The 3D gate on a slow device (3D-0(c), 3D-7); CP-4 colour paint on glass; E5 export dialog on a phone; AP-8 folder import; EF-9 timing on the 6T.
- Pop-outs on monitor 2 (planner, dialogs, OS Ctrl+Z/Y/S). `POPOUT_WINDOWS_SCOPE.md` §12, §14.
- Idle power on the device; the ~9.4 s boot stall (needs a profileable build); the generation peak on the handset; R1's Godot hunk; six features never driven since 2026-08-24; phone landscape re-capture.
- The phone glass checks left by 2026-11-13..17 work (coach tips, card buttons, memory readout, scale bar, long-press pin, asset library persistence, peek sheet tap-through).
- Three-platform design-conformance verification with Fable, when all GUI work is done (owner, 2026-09-05). `DESIGN_HANDOFF.md`.

## Blocked

| Item | Blocked on |
|---|---|
| Zoom refinement ZR-1 on; Ruling FH's save prompt and disk cap | owner decision after ZR-0's no-go (close ZR, or scope a coarse-level landform process); folded into world-scale terrain |
| World-scale terrain, FG's B1/B4/B5 | the refactor (owner order) |
| Serial generation floor | the refactor (Ruling FL item 3) |
| GF-8's Rock drafts in `drafts/paint.json` | the GF-9 switch-on (Ruling EA item 6) |
| Fit-scale mountain breadth | multi-ridge orogenic belts |
| `cartalith-gpu` device throughput tests; one `cargo test --workspace` run without the low-memory guard | the owner enlarging the page file |
| Press `.icc` loader | a real press profile (Ruling CF item 3) |
| §47 hi-DPI at `_phone_scale` 3.664 | a OnePlus 12 on the bench |
| GPU §21 thermal/mobile scheduling | an Android GPU compute path (none exists) |
| Pad 3 felt relief | the Pad has no vibration motor; OnePlus pen SDK or sound/visual cues (`STYLUS_HAPTICS_RESEARCH.md` Q10, Q11) |
| Every device pass above | the owner attaching the 6T and the Pad |

## Held by the owner (not work until the owner says)

- HTML working copy stage 2 (phone and tablet shells). `html/README.md` — no HTML work for now (owner, 2026-11-08).
- HTML stage 3 (Context modules, planner window). `html/README.md`.
- HTML versions v2.74 to v2.77 by Ruling EF (fix pass, speed pass, three ports, Measure). `html/audits/v2.72-2026-11-01/`.
- Moving each HTML version into `Cartalith_RC` (owner's own step).
- HTML stage-1 findings: hidden `#assetsPanel` in Assets mode; the place editor over the timeline strip at 1 366 x 768.
- Haptic feedback SH-7, SH-8, SH-12 and the Q13 pen-motor experiment (parked 2026-11-02).
- SH-5's Rust half (`tilt_size`/`tilt_min`) and sculpt's inner hover ring (Ruling EE scope; not scheduled).
- Performance telemetry (Ruling AZ: parked).
- Cartalith-specific small LLM, Qwen3.5-4B (Ruling EP: after the rest of Cartalith); SL-0 onward; MiniMind idea. `SMALL_LLM_ADDON_RESEARCH.md`.
- FH-R2 S3b (R2-5) and S7 world-instanced religions (unscheduled, Ruling EA). `FH_R2_PLAN.md`.
- Story menus §8 later rows (Ruling EA item 7: "None for now"). `STORY_MENUS_PROPOSAL.md` §8.
- River stretch variants beyond Ruling FS's shipped setting. `urban_river_stretch`.

## Owner questions still owed
- **Climate vs cited Earth (2026-11-30, `docs/evidence/lowland-remap-il-2026-11-29/earth_reference.md`):** against NCEP/NCAR R1 1991-2020 land below 500 m, the IL planet's lowlands run warm at N40 (+5.3 C), N50 (+4.1), N0/S0 (+3.6) and the southern polar bands; the offsets are the climate model's own (IL, II and remap-off agree within 0.6 C), and its sea is 2.6-3.0 C warm. Owner (Ruling IL: "respect its own climate model"): leave the model as is, or scope a model-input calibration (`equator_temp`/`pole_temp`, a hemispheric pole term, ocean heat transport) against the cited bands? Default: scope it, build nothing until answered.

Checked against `LARGE_ITEM_RULINGS.md` through Ruling IC (2026-11-28); numbering kept from the rebuild, answered items removed.

- **DL Q8, the `improvedAgrarian` levy** (`ECOLOGICAL_ARMY_TERM_SCOPE.md` §10.15-§10.16, measured 2026-11-30). The driver
  grid still has 853 readings where the standing army is at or above the field army, all at logistics below 0.20. No
  generated world has one: the 20-world sweep reads 290 of 290 ordered. The sweep's levy reads 43 within, 0 above and
  247 below its band. Options:
  - **D**, a bonus derived by the khanate's rule (+0.305): clears the class and reaches the band, but puts Kingdom B's
    field army at 73 624 against the stated 40 000-60 000.
  - **S**, +0.0305, fitted: clears the class and keeps B at a field army of 52 283, but leaves 185 of 290 below the
    band.
  - **F**, a floor at the band edge, fitted: leaves 9 of the class.
  - Or keep the class named and pinned.
  - **Q21:** prevent the class at all? Default: no.
  - **Q22:** should the levy reach its band, by D with B's pin re-based? Default: ask before building.
  - **Q23:** S, only if Q21 is yes.
