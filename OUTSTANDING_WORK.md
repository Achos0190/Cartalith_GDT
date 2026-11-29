# Outstanding work

> **A router, not a status record.** Each line says what is left, who owns it, and the symbol to check.
> **`cartalith-native/docs/STATUS.md` wins on any status**; a line here that disagrees with it is a bug in this file.
> History, evidence, struck rows, count logs and the contradiction log are in `OUTSTANDING_WORK_ARCHIVE_2026-11-22.md`
> (old "`OUTSTANDING_WORK.md` §N" citations resolve there). Re-open a line at its symbol before scheduling it
> (`MISTAKES.md` preflight). When a line is done, delete it here and record it in `STATUS.md`. No "done" column.

Rebuilt from the archive on 2026-11-22 at the owner's request (*"Maybe only keep the things that really need to be
done on the list"*). "(verify)" marks a line that is probably done but not proven at its symbol.

## Next, in order (owner)

2. **(running, Sonnet) River follow-ups:** RR-T1 and RR-T2's town side are built and pushed (`urban_river_smooth`). Left: (a) the harbour-front sea extension (Ruling HC item 3): smooth the `to_sea` river of a river-mouth town too, same switch; (b) RR-T2 in the app: a world with two or more stream towns to measure quay and port counts and frame them (seed 483920 has none: its 20 undrawn river towns are merged `parallel_of` runs, not streams), and "not river-front typed"; (c) re-run `_rivertown_probe.gd` with `--mutate off` (not yet run). Owner `RIVER_REALISM_SCOPE.md` RR-T1, RR-T2. (c) the 20 towns per world on a merged `parallel_of` run keep the raw path at river width while the map draws the same water on the parent run 1-2 cells away: bind them to the parent drawn run (coordinator, 2026-11-22); (d) the probe's `--mutate off` run and the re-run of its edited ONE CURVE bar.
2a. **Ruling HU's leftovers** (built 2026-11-23; STATUS "Ruling HU", evidence `docs/evidence/town-on-bank-hu-2026-11-23/`): (a) after a terrain change (sea level, sculpt) the shell's marker call still costs 62 to 97 ms on the main thread (809 ms before), not broken down; (b) 912345 #25 at 384 (no crossing in HN either) has a long chain and still finds no landing pair; (c) "a press at the drawn point finds it" fails for 83744 #3 and #85 at 384 in HQ's build and this one (not traced); (d) 83744's housed p10 against HN 91.0 -> 89.8 (its least housed towns are not ferry towns; not traced). **CS-0 measured 2026-11-23** (`COASTAL_SETBACK_RESEARCH.md` section 7): the research's go/no-go passes (31 % of coastal towns at 2 048 have a reason; heights resolve at 2 048, not at 384). Coast at 2 048: town bodies mostly at the water, but the market point 100-150 m back in most (25 of 36 by the market, 21 of them with houses within 40 m of the sea; 4 whole towns back with no reason); 5-6 at the water despite a reason. Rivers: 77 % on the bank with no reason, 20 % on a flagged floodplain, where section 3.4's walk finds a terrace for 40 of 51 at 2 048 (30 of 253 at 384). Owner to weigh three points (section 7.7) before CS-1.
2b. **Ruling HS's leftovers** (built 2026-11-23; STATUS "Ruling HS" and "Ruling HZ", `COASTAL_SETBACK_RESEARCH.md` §8.3): (a) the guard keeping 483920 #30 back for its crossings is **built** as Ruling HZ (2026-11-24; CS-3's landings stay later); open: (b) B-FK1's badged hamlets with no quay 29-36 m from the drawn sea (CS-3's landing hard not built), (c) boxes under 2 % sea not coastal to the rule; CS-3's Inspect line.
3. **Builds only when the owner asks.** Latest (2026-11-24, at the 98 % budget stop): v.26.11.24-003 with Ruling HZ -- APK on the 6T and in the D: folder, signed installer in the D: folder; the Pad installs from D:. Device checks due: vault connect on the Pad and 6T (`908b2fd1`'s four steps; delete the 6T's empty `CartalithScratchVault` after), routes at zoom, the TL-5 arm64 town. 
4. **The small open rows** (each under its area below): Ruling GB's leftover towns, name-style
   leftovers.
5. **The menu and function placement audit** (owner, 2026-11-17; Sonnet walks; **the verifier is Opus at high effort with Fable as its advisor**, owner 2026-11-23): map every function to
   every home on desktop, tablet and phone, and report doubles, misplacements and dead entries. Last before the refactor.
5a. **Ruling IA: reorganise the tools and context menus** by global function and by the selected menu item/domain/object, designed from the audit's index (mockup and owner questions first). After item 5, before the refactor.
6. **The codebase refactor** (`CODEBASE_REFACTOR_PROPOSAL.md`; inventory `CODEBASE_INVENTORY.md`). It absorbs the
   serial generation floor (Ruling FL item 3, see Performance).
7. **World-scale terrain** (`WORLD_SCALE_TERRAIN_PLAN.md`; parked until the refactor). It absorbs ZR's no-go decision
   and FG's open bars (see Terrain).
   - Ruling GV (cut-out modes and provenance; folded into the plan, parked with it): a `region_source` manifest, a generation-rules version and field digest in every save, cell units in ground units, a warning on Generate over a region world, Regenerate region from source (plan §9). Free B (Re-simulate region) dropped by the owner.

After the whole list: the **performance pass across devices**, then the small Cartalith model (Ruling ID: SL-0 go/no-go first; Qwen3.5-4B; local Qwen3.8-27B teacher unless the Anthropic terms allow Claude; review by Claude Opus with Fable as advisor) (owner, 2026-11-08), then the LLM line (priority order:
GUI, then engine, then the LLM interface).

## Open work by area

### Timeline and story
- **(running, Sonnet)** **Timeline ladder leftovers** (the 2026-11-28 fix of the owner's report is built, `STATUS.md` "The timeline ladder against its mockup"): the owner's own vault and a 6T and Pad pass of the restyle; L2 as the desktop's Context-panel tab (a sheet today, GT's measured deviation); the "N duplicates" half of the prompt's verdict sentence; the vault editor opens the generated L3 document in Write with Save showing (`VaultWindow._build_editor_pane`). `chronos_items.gd`, `chronos_prompt.gd`.
- **(running, Sonnet)** Junction hamlets in the live list carry founding years 100-300; moving the cursor back and re-snapshotting there gives that year those hamlets. `adopt_junction_hamlets`.

### Towns and urban layout
- **Owner report 2026-11-23, what the road attachment left** (the attachment itself is fixed under `civ.bank_sites`, `STATUS.md` "Roads meet their towns"): (a) **the markers' table is not the laid-out market** for street villages and harbour towns (`bank_site::market_points` reads `um_market_offsets` without laying the town out): the map draws a road end at the plan's market with the town layer on, but the marker itself stands up to several hundred metres from it (4096 #130, 384 #19); (b) **the zoom-notch cost** of `settlement_bank_offsets` on the main thread (15 to 45 ms a notch, the zoom lane's `427b5b64`) was not taken on: make `bank_points_at` async like the markers' table or cache it per zoom step, measured with `_zoomcost_probe.gd --bank on|off`; (c) **ends left at their own bank**: 40 of 403 road ends on 51203 at 4 096 (45 to 61 of about 370 at 384) stop at the bank across from a town that has no crossing there, by rule; a town crossing for them is the town layout's (`urban_town_bridge_search`), not the road's; (d) **clean-world findings, not fixed** (census, 51203 at 4 096, app defaults, switch on): one walled town with no street near its market and an empty ring (#24), 1 ungated wall run and 3 street edges over the drawn river; and the owner's mixed-switch world (bank sites on, `urban_river_smooth` off) puts 2 191 buildings over the drawn river with the switch on, against 3 576 off: `civ.bank_sites` is built against the drawn river, which only `urban_river_smooth` hands the town (the other lane is finding why a new world got those switches off). The sea half landed separately (`77bfe5e7`, `MapOverlay._attach_route_ends`).
- Ruling GB leftovers: 483920 #8 (59 %), #11 (65 %), 912345 #0 (68 %) at 2 048 under 70 % housed; 246371 #0 thins
  east; #11's unbuilt wedge; over-housing (912345 #30, census #2); wall/hull max 1.25; the 1.6 cap binding on 246371 #0. `urban_growth_water_widen`, `urban_town_bridge_search`.
- Settlement #6 with `urban_riverbank` on: growth gathers at the box edge (river port far from the town). `grow`'s `d_m`.
- City Viewer: a bay town's smoothed shore has no shallow band of its own. `urban_shore.gd`.
- Ruling EX: `um_site_profile`'s half-cell river distance (golden-pinned; needs a re-baseline ruling); the Map view's suitability layer shows the frontage term off. `sample_bridge.rs`.
- Town pins: the painted icon set has no `temple`; a landmark hidden by Ruling FC still suppresses its generated icon at its cell. `PinMarker.KIND_ICON`.
- `map_overlay.gd`'s `_town_half_km` comment still says "planned box"; `forget_urban_layout(index)` does not re-read the boxes.
- Landmark M8: six kinds still `buildable: false` (saddle, river crossing, temple, pilgrimage site, tomb, monument; the four cultural ones need designs). `cartalith-civ/src/landmark.rs` `kinds()`.
- Landmark M9 remainder (verify). `LANDMARK_GENERATION_SCOPE.md`.
- `ALIGNMENT_AUDIT.md` D29/H gaps: economy district fills (oreyard, fishery, sawyard, granary, warehouse), generated-but-undrawn urban layers, region export omits `params.json`, `snow_aspect_c` has no control.

### Rivers, water and terrain generation
- **(running, Opus) Ruling IE:** peaks to Earth-summit heights with the climate base re-balanced (high ground cold, lowlands keep today's warmth); cap cones at about 1.3x the peak; then scope a height-distribution change (crests up, lowlands not).
- River combs after Ruling EV: the stale-status fix (snapshot `WorldGen::stages` in `restore_new_world_rules`, restore in `revert_new_world_rules`) and the comb follow-ups. `DELTA_GEOMETRY_RESEARCH.md` §14.6; `comb_host`.
- Ruling EV: basin capture affects 0.05-0.09 % of land (two candidate designs, `DELTA_GEOMETRY_RESEARCH.md` §14.8); small knots where rivers meet.
- `tile::tile_rivers` still uses the reference ease. `cartalith-hydrology`.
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
- An export with `content.coast` on but the live Coastline layer off still copies the plain raster province line along coasts (`580900b5`).
- 3D-4 to 3D-8 (lit drape, sea and atmosphere first). `3D_VIEWPORT_SCOPE.md`; `shell/view3d*.gd`.
- Render target gap list: the open gaps. `RENDER_TARGET_GAP_ASSESSMENT_2026-10-17.md`.
- Ruling FG bars B1, B4, B5 (x4-x32) need real sub-cell landforms; goes with world-scale terrain.
- Snow aspect term: acceptance measure (LOD-D4 bar 1b) not met and found biased. `TerrainAppearance::snow_aspect_c`.
- Deep-zoom diamond lattice: the owner's re-check on a real world; candidate (c) only if residue remains. `relief_lowpass`.
- Export: an owner look at `EXPORT_URBAN_MIN_BOX_PX` (75 px: no town plan at any width on a 1 200 km world); Android tile/frame measurement. `map_overlay.gd`; `EXPORT_SCOPE.md`.
- ET-C2 and Curves, live stack edit at 2048x1312 (measured 2026-11-23, release DLL, other lanes loading the machine; `docs/evidence/render-rows-2026-11-23/`): a stack edit costs about 0.46 s more than the base colour render (`color_texture()` 880 ms with no stack, 1 342 to 1 393 ms with one) and the shell's whole map refresh is 1.05 to 1.12 s per edit, so a drag runs at about 1 frame a second whatever the kind (Curves, Levels and Hue/Sat/Light cost the same) and no per-kind fix reaches 33 ms. The base render is the larger part, so the design question is a drag preview (cached pre-finish bytes, a lower-resolution pass, or the GPU), not a hot spot. The bank seam holds: under a strong water-only stack the river texture and the base agree to 1 LSB at every river-free pixel more than 16 px inside the border, except one pixel at 2 levels. `render.rs` `finish_rgb`; `adjust.rs`.
- ET-D2/D3: a pen's press point (the first dab) carries no pressure, by construction (a press event has none, `world_workspace.gd::_paint_click`), and a held motion whose pressure reads exactly 1.0 or 0.0 with no tilt is not latched as a pen (`StylusInput.has_pen_signature`). No frame of a real pen stroke was lost in anything measured here; a fix means deferring the press dab by one motion event, which changes taps. Device-only (the OnePlus Pad 3 and Stylo 2). `map_overlay.gd::_emit_stroke_sample`.
- ET-D4 commit cost (measured 2026-11-23, release DLL, 2048x1312): a 200-waypoint drag with every leg guided commits in a median 4.8 s (min 4.1, max 9.4 over 7 runs); each leg that must relax to an unguided search adds about 30 ms more (71 relaxed legs: 7.3 s). Cause read at the symbol: `civ_dijkstra_path_guided` (`cartalith-civ/src/tools.rs`) rebuilds the whole-map cost grid (`civ_route_cost_grid`: terrain, way discounts, gravity, guide) and runs a whole-map `road_dijkstra` for every leg, about 24 ms a leg at this size. Candidate fix: build the grid once per commit and search only the corridor's bounding window; it moves no result in principle but is a router change, so it needs the golden and the way-drag tests to prove it. `infra_tools_bridge.rs`.
- **Zoom regression (priority; two causes fixed 2026-11-24, one open; evidence `docs/evidence/zoom-regression-2026-11-23/`):** not load: the 2026-09-28 tree (`7063f4d7` with its own release DLL) gives 22, 21 frames over 16.7 ms on the same machine in the same hour as today's `origin/main` 70, 75, 77, 79, 145. Fixed: `PinMarker.fan_layout`'s O(n^2) pair scan (65-74 ms, once per notch from x3, in the first settlement chunk; Rulings FA/FF/pin rings `c33c0485`, `92a63f48`, `339bd1b3`: settlements joined the fan's item list, so the pair count grew with them) and the `pin_marker.gd` "Invalid polygon data, triangulation failed" lines at x39 (17 per run, now 0, the parts now drawn: float32 at map coordinates near 800; the castle fill also failed at one scale even at the head's own origin). **Open: `MapOverlay._bank_sync` -> `WorldGen::settlement_bank_offsets` (Ruling HG, `4e273cb2`) costs 15-45 ms on the main thread once per notch (any new `ppc` step), inside the first settlement chunk.** About 20 of the over-bar frames per run (`_zoomcost_probe --bank off`: 45-52 against 65-73). Options: profile `bank_site.rs::bank_points_at` (`appearance()`, `town_water()`, `widest_half` and `river_network_key_str()` per call, then `bank_point` per settlement); an async table like Ruling HU's `set_markers_async` (the map keeps the last offsets and asks again when the new ones land); or a coarser `BANK_ZOOM_STEPS` (moves markers: an owner call).
- Zoom residual (measured 2026-11-24, desktop 1600x900, release DLL, vsync off, 2048x1311 seed 24601, 24 notches, `_zoomcost_probe`; the machine was never quiet, 0 to 36 cargo/rustc processes and other lanes' Godot windows in every run, so the frame counts below are loaded counts): the bar (17 or fewer frames over 16.7 ms per run) is NOT met: see `STATUS.md` for the numbers. Still unattributed: about 50 frames a run at 17-25 ms with no overlay chunk drawn (idle floor 10.9-11.8 ms against 9.4 on the September tree in the same hour; the tile install and `zoom_step` at notch 4, where the pyramid starts, 10-22 ms). `viewport_host.gd`, `map_overlay.gd`; the next measure is `--overlays hidden` on both trees to separate the map's own frame from the overlay's.
- Raisz pictograms, mappa-mundi icons, Ordnance Survey symbology (Ruling BI): each needs a scope first.

### Civilisation, routes, planner and military
- City-states section (HX, `8813554a`): the smallest minor seats read "pop 0" because the engine reports no population for them.
- Sea lanes thread with Ruling GS on, on the owner's Pad world (seed 51203, 4 096 x 2 048, wrap, his list with `civ.sea_lanes` forced on): the tightened census bar reads **26.95 km**; framed, two lanes leave the port at (204, 1192) side by side down a narrow strait for about 10 km (`docs/evidence/sea-lane-ends-2026-11-23/owner51203_strait_lanes_on_off.png`). Suspects, read not tested: the lane 4012,1385 -> 204,1192 crosses the wrap seam, and a lane with pen breaks reaches `sea_lanes::snap_parallel` as an empty polyline (`civ_sea_routes_lanes`), so nothing merges; and GU's floor withholds the trunk discount in a strait narrower than half a long lane's median offing, while the thread zone prices trunk and side alike. A fix moves §7p output behind `civ.sea_lanes`. `sea_lanes.rs`, `lib.rs` `civ_sea_routes_lanes`, census `owner51203` (`SEA_CENSUS_PARAMS`).
- R8: seed 707's ~0.1-day sea route, not reproduced in Rust; print `route_get(i).points` in the shell. `journey_planner_view.gd`.
- Military: on industrial rows a high-state-capacity standing army above its band (Ruling DL Q2, measure first). `manpower.rs`; `ECOLOGICAL_ARMY_TERM_SCOPE.md` §10.7.
- Military: DL Q8, the `improvedAgrarian` levy below its band (measure first). `ECOLOGICAL_ARMY_TERM_SCOPE.md` §10.8.
- FH-R2: re-measure M2's cost bar on today's tree by M2's own method (Ruling EA item 4). `FH_R2_PLAN.md` §6.
- G1 caveat: `world_loaded` from an asset pack or fjord carve restarts an open Way/Route draft; File > Open path unprobed. `_redraft_after_world_change`.
- Context card: faction rows only when the click hits no object; `_ctxpicks` fails 2 checks. `civilization_workspace.gd`.

### Desktop, tablet and phone shell
- Phone `-`/`+` slider buttons (`0cac4b6c`) reach only `DccWidgets.slider()` rows; sliders `app.gd` and `asset_library_window.gd` build themselves have none.
- **(running, Opus) Ruling IF:** labels leftovers (`STATUS.md`, "Hand-placed labels pick by their drawn text"): (1) **settlement names are not editable by the Label tool**: they are drawn by their pins (`_draw_settlement_pin`; the label pass gates the class out in `_label_below_lod`), the generated settlement label an override edits is never drawn, and the pin reads `civ.settlements`, so a rename, a move or a hide through the label store would change nothing on screen. Making every map name editable means the pin's name consulting `auto_overrides` for text, offset, size and hidden, or the pin drawing its name through a label row (`SETTLEMENT_LOD`, the occupancy stepping, the pin-name halo); a design change in `map_overlay.gd`'s pin pass plus the label panel, not a few lines. (2) The **right-click context card** still asks the engine's `label_pick_all` (`context_broker.gd::engine_picks`), so on a 2048-class world it misses a hand-placed name's text; `MapOverlay.hand_label_index_at` is the pick to use (topmost only; the card wants every hit, so a `hand_label_indices_at` is the small addition). (3) **A reopened world with no hand-placed labels has no label bridge** (measured on a default world saved with no hand-placed label; `self.labels` is set on open only from a `labels` document, `project_bridge.rs`, so whether the save omits an empty one is the thing to read first), so `labels_generate` answers "Labels need a generated world" and the Labels panel offers Generate labels beside that sentence (frame `docs/evidence/labels-leftovers-2026-11-29/stale_before/desktop_01_reopened_labels.png`); pressing the button there is untried.
- Godot 4.7.2 delivers `parse_input_event` gestures twice (`580900b5`): the magnify is guarded in `viewport_host.gd`; the pan gesture and `city_viewer_window.gd`'s own magnify are not; confirm on a device whether a real Android pinch doubles.
- **Owner report 2026-11-23, landmark and every other pin kind did not scale like settlement pins: built** (`STATUS.md`, "Pin size law"; probe `godot-project/_lmsize_probe.gd`, runner and mutant `tools/lmsize_run.py`, frames `docs/evidence/landmark-size-2026-11-23/`). Not yet device-checked on the Pad or phone. Open from it: placed icons now size by the shared law too (`_icon_radius`, no floor), which changes their on-screen size at every zoom and is for the owner's eye; the engine's icon resize handle (`icon_handles`) still has its own formula.
- **Owner report 2026-11-23, "collision culling and adaptive per zoom seem to no longer work on the tab": built** (`STATUS.md`, "Label collision culling, the live half"; `map_overlay.gd::_ensure_live_label_cull`; drive `godot-project/tools/labels_cull_drive.gd`).
- **Owner report 2026-11-23, "on the phone its impossible to modify existing labels": built** (`STATUS.md`, "Labels on touch"; drive `godot-project/tools/labels_touch_drive.gd`). Still open from it: the Icon and Point-of-interest tools' drags pan the map on touch exactly as Label's did (`ViewportHost.touch_grab_cb` is the hook, set only by the Label tool today); the Labels category in CARTO's phone sheet was not reached by a synthetic finger scroll, so confirm on a device that the category row is reachable; the tablet's other dock sliders now fill their 44 px line, so re-measure the tablet shell's slider rows on a device.
- **Ruling HO:** the tablet starts on the full-screen worlds grid (`scrPicker`, `TABLET_UI_SPEC.md`) instead of the modal welcome card.
- Phone: the undo chip (bottom-left of `_phone_content_gap`) overlaps the tool strip's tool chip at 450x975 whenever any step exists (frame `docs/evidence/shell-batch-b-2026-11-23/after/undo_chip_year.png`: it covers the "IN" of INSPECT); it also does not refresh on a planner stop press (`stops_*` has no change signal). `dcc_shell.gd::_build_phone_undo_chip`, `tool_strip.gd`.
- Touch scroll, still blocking after shell batch B (measured, `tools/shell_batch_b_census_drive.gd`, tablet 1700x1000): a plain `LineEdit` in the Vault window (a drag that starts on it scrolls nothing); `ramp_bar.gd` (owns the drag on purpose); `HSlider`s and the phone's window `SpinBox`es were not on screen to measure in any state visited. Not measured at all: any window the census did not open.
- Phone: the Splat/Biomes probes (Ruling EH item 1 follow-up; owner decision pending).
- Phone 2026-10-26 finding, device only: SwiftKey IME duplication when editing the Save-as name with `adb` key events (unverified with a human typist). `dcc_shell.gd`.
- GUI replacement stages 3, 5, 6 and 7: re-open each spec against the shell and close or narrow (verify; RP-S6 superseded). `design/dcc-environment-2026-08-31/spec/`.
- BUILD_ANSWERS §3: Data manager screenshots for the owner's approval. `data_manager_window.gd`.
- BUILD_ANSWERS §4: content descriptions, dynamic type, the 48 dp sweep, screenshots.
- `DCC_SHELL_SPEC.md` §11: the 51 stale citations (as parity rows).
- Map context: F5 ring slot replacement (later). `MAP_CONTEXT_SCOPE.md`.
- Point Godot's remote debugger at the Android build to read the node tree off the device (owner suggestion). `ANDROID_BUILD_SCOPE.md`.
- UI copy pass, remaining surfaces: listed at the end of `cartalith-native/docs/evidence/ui-copy-2026-10-26/COPY_CHANGES.md`.

### Vault and save format
- **(running, Sonnet)** Vault window editor toolbar "clipped at the right edge at 1600x900" (found 2026-11-22): NOT reproduced on 2026-11-22d. `tools/vault_toolbar_drive.gd` (desktop, tablet; the phone toolbar rides on the keyboard) finds every button inside the editor on the vault window (it wraps: an `HFlowContainer`) and docked in the Note tab; frames in `docs/evidence/small-fixes-2026-11-22d/`. Re-open if the clip is seen again, with the state (note, mode, window size).
- Ruling GZ's device leg (TL-5): **ran 2026-11-23 on the 6T: 33 of 34 unchanged, 1 drawn differently, 0 "within rounding"** (seed 483920 world frozen on x86-64, 34 towns; the same file reopened on x86 gives 34 of 34 unchanged, so it is the architecture). The town is "Dagrhurnridge" (index 13, population 155) and it had **no cheap reason** (recipe and `site_hash` agreed, so the inputs match at the stored precision). **Cause not found; narrowed off-device 2026-11-28** (`docs/evidence/vault-rows-2026-11-28/`, `tl5_*.txt`): not the `within_rounding` limit (a "changed" is a structural difference, not a one-step flip), and not any std-libm site on the town path: every one in `cartalith-urban` and `urban_adapter` swapped to the `cartalith-jsmath` form, or moved by one ulp, leaves all 34 unchanged (only `plaza::square_scale`'s `powf` swapped for exp/ln moves another town, to "rounding"). Built so the next pass names it: Check frozen towns now says, for a changed town with no cheap reason, where the stored forms first differ (`town_freeze::diff::summary`, row key `detail`). **Next APK must show**, on the 6T for that file: `• Dagrhurnridge: the generator draws it differently now (differs in <member>[<index>]: <frozen> vs <arm64> ...)`; paste the line. A first difference in `edges`/`buildings`/`blocks` with different item counts is a flipped discrete decision (a threshold met by one ulp); the same counts with a moved integer is geometry; a difference in `water_mask_runs` or `route_ends` is a context input. Then fix at that site. Still open: seed 912345 (36 towns) not run on the device; the std-libm sites left untouched because `cartalith-urban` is the PS-6 lane's and moving them moves x86 bits (§7p): `plaza::square_scale` powf, `generate::disc_land_share` cos/sin, `wallhug` atan2/hypot/cos/sin/acos, `riverbank` cos, `stretch` hypot; `urban_adapter` `um_infer_age` log10, `um_harbour_scale` powf, the `-orient` rotations, `um_terrain_orient` atan2. `TOWN_LAYOUT_SAVE_SCOPE.md` §8.
- **Android vault connect, device check owed** (owner report 2026-11-23, fixed off-device: STATUS "Connecting a vault on Android"). On the next APK, run the four checks in `cartalith-native/docs/evidence/vault-pad-2026-11-23/README.md` on the Pad, then the 6T (`adb logcat | grep vault-saf`). `vault_saf_android.gd::_query`, `grant_is_held`. **Add, built 2026-11-28 (STATUS "Vault rows"; check on the same two devices):** (a) a refused connect (revoke the folder in Android settings, then Connect) shows its reason inside the vault window and no address, on the 6T and the Pad; (b) a vault connected read-only (`isWritePermission` false) says so at connect and refuses a save in words; (c) `adb logcat | grep vault-saf` after a save on a real provider: the write went through a `.<name>.cartalith-tmp` sibling and left none behind, and `ls` of the vault folder shows no dot-file; (d) edit a note in the Files app, return to Cartalith with the note open: it reloads (clean) or raises the conflict banner (typing); delete it in Files: the deleted-note banner; (e) the folder is named by its leaf (`Vault`), never `content://`, in the vault window and Data.
- **(running, Sonnet)** Ruling FH: the save prompt for refined levels and the disk-cap setting (parked with world-scale terrain, since ZR is a no-go).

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
- EF-9: confirm what in `ef9_bridge.rs` is dead before removing; EF-9.5 has no function yet.
- Memory: lower the suitability plateau only if the handset peak says so. `MEMORY_OPTIMIZATION_SCOPE.md`.
- Search field lag of 10-40 s on the 6T (not reproduced on desktop): time a keystroke on the device.

### Discipline, tests and documents
- **(running, Sonnet: audit) Ruling IG:** documentation keeps only what describes the current Godot app: read-only per-file audit (keep / archive / rewrite), then move to `archive/` and rewrite STATUS and the rulings lean between batches.
- Ruling BK: annotate existing code for a human auditor (large; batch log in the archive). `find_gaps.py`.
- **(running, Sonnet)** Defects found while annotating: `LoadError::OutOfRange`'s literal newline and the rest. `STATUS.md` "Rust annotation pass".
- **(running, Sonnet)** `site::tests::golden_build_site` fails in release (a NaN's sign bit). `crates/cartalith-urban/src/site/tests.rs`.
- (held: no HTML work, owner 2026-11-29) Reference: v2.71's function index and drift file (the file is in `reference/`; neither exists). `RC_ENGINE_CHANGES.md`.
- Test hygiene: the staging file `MISTAKES_CANDIDATES_2026-10-26.md` remains.
- **(running, Sonnet)** Gate: `cargo test --workspace` after any Rust change (newest entry in `STATUS.md`); probes are separate.

### Device passes (owner-run)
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

Checked against `LARGE_ITEM_RULINGS.md` through Ruling IC (2026-11-28); numbering kept from the rebuild, answered items removed.

(none open: Ruling ID answered the small-LLM set, 2026-11-28)
