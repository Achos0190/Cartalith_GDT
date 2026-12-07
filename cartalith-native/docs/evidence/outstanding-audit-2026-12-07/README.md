# Outstanding-work audit, 2026-12-07

Owner, 2026-12-07: "Got the feeling we're doing double or redundant work." Every open row of `OUTSTANDING_WORK.md` (the Next list, every Open-work area, Blocked, Device passes; Held skipped) was re-opened at its named symbol, in `STATUS.md` and in `archive/OUTSTANDING_DONE_LOG.md`, with one or two greps each; no cargo, no Godot. Verdicts: STALE/DONE, DUPLICATE, REFACTOR-OVERLAP (code sits in a family `CODEBASE_REFACTOR_PROPOSAL.md` section 8 rewrites), NEEDS OWNER, LIVE (GUI = visible, ENG = engine-internal; effort S, M, L). The Label manager and lake balance rows are being built and were left alone. Result: 2 rows and 3 clauses closed, 10 rows merged away, 5 rows marked **[after refactor]**; the rest unchanged. Two garbled Next-list rows (6 and 7: a bold sentence had been spliced into the middle of each) were repaired.

| # | Row (short) | Verdict | Evidence | Effort |
|---|---|---|---|---|
| 1 | Next 2: River follow-ups, RR-T2 has no world with stream towns | LIVE ENG | 0 of 202-230 river towns stream-ranked on 6 seeds (the row's own measure); waits on a world, not on code | S |
| 2 | Next 2b: Coastal setback built through Ruling IZ | STALE/DONE | a pure record: STATUS "Ruling IZ item 2", "Ruling JA", "JD", "JE", "JH"; nothing left in it; deleted, logged | - |
| 3 | Next 3: Builds only when the owner asks | DUPLICATE (trimmed) | its device list restated the 004-hang row, the vault-connect row and TL-5; now points at them (the scratch-vault note moved into the vault-connect row) | - |
| 4 | Next 4: Ruling GB leftovers | Held | skipped by the brief | - |
| 5 | Next 6 and 7: refactor; world-scale terrain | already sequenced | the refactor itself; world-scale terrain already says "After the refactor". Text repaired; FG's B1/B4/B5 now stated here once | - |
| 6 | Towns: road-attachment leftovers (market table, ends at own bank, clean-world findings) | LIVE GUI | `bank_site.rs::market_points` / `market_points_marker` still read the table without the laid-out market; STATUS "Roads meet their towns" says the rest is the row's | M |
| 7 | Towns: Ruling GB leftovers | Held | row 4 | - |
| 8 | Towns: what Ruling JB left (islet hamlet, ONE CURVE 173/194) | STALE/DONE | Ruling JC (`LARGE_ITEM_RULINGS.md`): islet drop accepted, bar restated to 85 %; done log "JB-1 and JB-2 answered by Ruling JC"; deleted, logged | - |
| 9 | Towns: Ruling EX `um_site_profile` half-cell | NEEDS OWNER | "golden-pinned; moving it is left open" (`LARGE_ITEM_RULINGS.md` Ruling EX); needs a re-baseline ruling | M |
| 10 | Towns: alignment-audit gaps (5 district fills, undrawn layers, region export omits `params.json`, `snow_aspect_c` control) | LIVE GUI/data | no `oreyard`/`granary` in any `.gd` (`DISTRICT_FILL`); no `snow_aspect` in the shell; `archive/ALIGNMENT_AUDIT.md` D29 | M (S each for export and control) |
| 11 | Rivers: Ruling IO/IP hull table leftovers | NEEDS OWNER | "owner's view whether a small party's cheapest hull being the recommendation is right"; vessel draft field is the L part | L |
| 12 | Rivers: climate and heights leftovers | NEEDS OWNER | "not built, owner Ruling IN item 1 (leave the model; keep the information, may revisit)"; (b)-(c) accepted | - |
| 13 | Rivers: Ruling IM leftovers (B4 p50 at 2048) | NEEDS OWNER | "a better reading round the carved beds, or the owner's view of the bar" | M |
| 14 | Rivers: Ruling EV basin capture, 0.05-0.09 % of land | REFACTOR-OVERLAP | river internals (flow routing and basins, `DELTA_GEOMETRY_RESEARCH.md` 14.8); marked | M ENG |
| 15 | Rivers: RR milestones not built (verify) | LIVE GUI | verified: STATUS builds RR-0 to RR-4, RR-6, RR-8; RR-5 (lake depth tone, render only), RR-7 (owner default "wait") and RR-9 (close-out) are the rest | S-M |
| 16 | Rivers: Lake balance, Ruling JN | in progress | left unchanged | - |
| 17 | Rivers: multi-ridge orogenic belts | LIVE ENG | `cartalith-terrain` has no multi-sheet symbol; Fit-scale breadth waits on it | L |
| 18 | Rivers: landslip and pinnacle landforms | LIVE ENG | no scope document exists (`ls` of the root); step one is the scope | S (scope) |
| 19 | Rivers: volcano leftovers (caldera lake ellipse, rare maars) | LIVE GUI | only the switches appear in STATUS; no fix recorded | S |
| 20 | Render: Ruling IQ item 1 leftovers (glacier layer on old rule) | NEEDS OWNER | "until the owner has seen frames ... an owner call, not open work" | - |
| 21 | Render: 3D-4 to 3D-8 | LIVE GUI | STATUS: "3D-4 to 3D-8 ... are open"; `view3d_terrain.gdshader` is unlit by design | L |
| 22 | Render: render target gap list | LIVE (vague) | findings of 2026-10-17, partly since built (gap 5 "After" note); no symbol, needs a fresh measure before any work | S (measure) |
| 23 | Render: Ruling FG bars B1/B4/B5 | DUPLICATE | next-list row 7 and a Blocked row both say the same; merged into row 7 | - |
| 24 | Render: Planet look (a) cap law, (b) belt crests, (c) device, (d) multi-ridge | NEEDS OWNER (a, c); (b) STALE/DONE | (a) "owner call, `amplify.rs`"; (b) Ruling IQ items 1 and 2 built 2026-12-01 (STATUS); (d) duplicates row 17; clause (b) trimmed, logged | - |
| 25 | Render: deep-zoom diamond lattice | NEEDS OWNER | "the owner's re-check on a real world" | - |
| 26 | Render: export, Android tile/frame measurement | NEEDS OWNER | device only (STATUS "Open: Android tile measurement") | - |
| 27 | Render: ET-C2 and Curves live-edit cost (a drag runs at about 1 frame a second) | LIVE GUI | measured 1.05-1.12 s per edit; design question is a drag preview | M |
| 28 | Render: ET-D2/D3 pen press point | NEEDS OWNER | device-only (Pad 3 and Stylo 2); "changes taps" | - |
| 29 | Render: zoom regression residual, and its second row | LIVE GUI/ENG; second row DUPLICATE | both rows were the same `_zoomcost_probe` residual; merged into one | M |
| 30 | Render: RustGIS line labels (a river's name along its river; ranges named) | LIVE GUI; clause STALE/DONE | `map_overlay.gd::_place_river_labels` still lays on the straightest stretch; "ranges have no proper names" is built by Ruling JI (`labels/range.rs::range_features`); clause trimmed, logged | S |
| 31 | Render: richdem-rs oracle for the fill | REFACTOR-OVERLAP | it checks `FillTilt::Breadth`, the family the refactor unifies (the refactor's section 8 names it a fill oracle); marked | S |
| 32 | Render: derived-field mask with feather | NEEDS OWNER | "only if the owner wants apply where slope is above X" | S-M |
| 33 | Render: Raisz, mappa-mundi, Ordnance Survey symbology | NEEDS OWNER | "each needs a scope first" (Ruling BI) | - |
| 34 | Render: print sheet (PDF) export | LIVE GUI | `export_options.rs` `FORMAT_NAMES` is png, bigtiff, jpeg; no PDF writer | M |
| 35 | Render: VTT battle map export | LIVE ENG | no grid, wall or light data computed | L |
| 36 | Render: 3D anti-aliasing and anisotropy | LIVE GUI | `menus.gd` carries a `_todo`; no `msaa` in `view3d*.gd` | S |
| 37 | Render: 3D viewport defaults (detail, light) | DUPLICATE | the same unwired light/detail work as row 21; merged | - |
| 38 | Shell: Godot 4.7.2 doubled gestures on a device | NEEDS OWNER | device check | - |
| 39 | Shell: pin size law device check; `icon_handles` own formula | NEEDS OWNER | device; `icon_handles` is a probe-tested bridge call | S |
| 40 | Shell: phone labels reachable (device) | NEEDS OWNER | device | - |
| 41 | Shell: touch-scroll census coverage | NEEDS OWNER | "out of reach or unmeasured" by construction (OS dialogs, desktop-only windows) | - |
| 42 | Shell: SwiftKey IME duplication | NEEDS OWNER | "unverified with a human typist" | - |
| 43 | Shell: BUILD_ANSWERS section 3 and section 4 | DUPLICATE (merged); "dynamic type" STALE/DONE | one row now; dynamic type is Preferences > Text size (STATUS "Text size setting"); the screenshots and the 48 dp sweep are live | S-M GUI |
| 44 | Shell: F5 ring slot replacement | NEEDS OWNER | `MAP_CONTEXT_SCOPE.md` F5: "Later" (lifted only for the ring dock) | M |
| 45 | Shell: `town_bank_drive.gd` RESULT FAIL, probe vs shell | LIVE ENG | last touched with Ruling HM (`165da718`, `df926fc1`); needs one run to decide | S |
| 46 | Shell: Ruling JJ leftovers (`menu_visual_drive`, monitor at another scale) | LIVE ENG | items 1 and 2 built (done log); the probe's px/units mix and a second monitor remain | S |
| 47 | Shell: text size leftovers (canvas-drawn text not scaled) | LIVE GUI | `48a7c1f8`; map labels, planner, City Viewer, 3D do not follow the setting | M |
| 48 | Shell: Label manager LM-3..LM-6 | in progress | left unchanged | - |
| 49 | Shell: Godot remote debugger on the Android build | LIVE ENG | owner suggestion, no code yet (`ANDROID_BUILD_SCOPE.md`) | S |
| 50 | Shell: phone scaling device check | NEEDS OWNER | device | - |
| 51 | Shell: long menus scroll | NEEDS OWNER | "Owner or design call (an APPLICATION submenu, a shorter rig list)" | M |
| 52 | Shell: tablet sharpness leftovers | DUPLICATE | same item as the Device-pass row "Tablet sharpness on the Pad 3"; its unmeasured list moved into that row | - |
| 53 | Vault: TL-5 device leg (arm64 town) | NEEDS OWNER | device, next APK | - |
| 54 | Vault: Android vault connect | NEEDS OWNER | device; absorbed Next 3's scratch-vault note | - |
| 55-65 | Assistant (11 rows: `llm.first_byte` assertion, live runs, region edits, undo-and-regenerate, request-builder note check, action catalogue, model list, profiles, grounded prose, RK-8..11, consent) | LIVE (S-M each), the three "live runs" rows NEEDS OWNER | all sequenced "after the refactor" by the owner's section header (not refactor overlap); `llm.first_byte` re-checked: `_tracepref_probe.gd` emits it itself and asserts only `llm.done` | S-M ENG |
| 66 | Perf: serial generation floor | REFACTOR-OVERLAP | already says "goes into the refactor" (Ruling FL item 3); its Blocked-table twin merged away | - |
| 67 | Perf: Pad 3 `RAYON_NUM_THREADS=1`, `absorb()` timing | NEEDS OWNER | device | - |
| 68 | Perf: GPU erode thermal; Radeon at 16k | NEEDS OWNER | device | - |
| 69 | Perf: 16k/32k | NEEDS OWNER | page file (Blocked table) | - |
| 70 | Perf: stream power on GPU, SP-G0 | REFACTOR-OVERLAP | its parallel algorithms replace serial phases that include the fill; marked | M ENG |
| 71 | Perf: `build_water_bodies` on GPU | REFACTOR-OVERLAP | river and lake internals; marked | L ENG |
| 72 | Perf: low-level exact speed-ups | NEEDS OWNER | "owner to choose when (before the refactor, or per family in R3)" | M ENG |
| 73 | Perf: tiled GPU compute beyond `gpu_warp` | LIVE ENG, low value | the GPU is no longer the default (Ruling HP) and the warp moved to the CPU (Ruling EZ item 3) | L |
| 74-76 | Perf: multi-GPU Split tiles, Alternate frames, VRAM "reduce working res" | NEEDS OWNER (consider dropping) | each already says nothing exists to split, alternate or reduce; each was a disabled radio until IA-3 | L each |
| 77 | Perf: EF-9.5 and the discrete-model half | REFACTOR-OVERLAP | the row itself says the refactor decides drop or keep (`subdivision::select_tiles`, `PolicyField` still exist); marked | - |
| 78 | Perf: memory suitability plateau | NEEDS OWNER | "only if the handset peak says so" | - |
| 79 | Perf: an open's longest frame after the texture warm | LIVE ENG | `build_color_texture` about 0.5 s; not yet split further | M |
| 80 | Perf: search field lag on the 6T | NEEDS OWNER | device | - |
| 81 | Discipline: Ruling BK annotation | LIVE (held in part) | what is left is `town_layout_bridge*` "held until the TL-5 arm64 town closes" | L |
| 82 | Discipline: v2.71 index and drift file | Held | "no HTML work, owner 2026-11-29" | - |
| 83-99 | Device passes (17 rows) | NEEDS OWNER (devices) | owner-run; two merged: the vault-timeline row absorbed the "timeline restyle on the 6T and Pad" row; the Pad tablet-sharpness row absorbed row 52 | - |
| 100 | Blocked: ZR-1 and FH prompt, World-scale terrain, Serial floor, Fit-scale breadth | DUPLICATE | each restates next-list row 7, the serial-floor row or the multi-ridge row; four table rows deleted. The remaining Blocked rows are true external blockers | - |

## Counts

Table lines: 100, grouped rows counted once. Not audited: rows 4, 7 and 82 (Held by the owner) and rows 16 and 48 (being built).
STALE/DONE: 2 whole rows (2, 8) and 3 clauses (rows 24, 30, 43); all five are in `archive/OUTSTANDING_DONE_LOG.md` under 2026-12-07. DUPLICATE: 10 rows merged away (rows 23, the zoom row's twin in 29, 37, the BUILD_ANSWERS twin in 43, 52, the timeline-restyle row inside 83-99, and the four Blocked rows in 100), and row 3 trimmed. REFACTOR-OVERLAP, marked **[after refactor]**: rows 14, 31, 70, 71, 77 (rows 5 and 66 already said so). Everything else is LIVE or NEEDS OWNER and unchanged, apart from the two spliced Next rows (6 and 7), repaired in place.

## LIVE GUI/data rows worth doing before the refactor, ranked

Rank is visible value over effort, and none of them touches a family the refactor rewrites.

1. **Zoom regression residual** (row 29, M). The owner flagged it priority; the bar of 17 frames is still unmet. Next measure is `--overlays hidden` on both trees.
2. **River names along their river** (row 30, S). `_place_river_labels` already exists beside the lake and ridge version; it sits next to the Label manager work.
3. **RR-5 lake depth tone** (row 15, S-M). Render only, no generation change, no re-baseline.
4. **Alignment-audit gaps** (row 10): `snow_aspect_c` control (S), region export `params.json` (S), the five economy district fills (M). Visible or data-loss in the City Viewer and region export.
5. **ET-C2 drag preview** (row 27, M). A stack edit runs at about 1 frame a second; a cached or lower-resolution preview is the fix. Check it does not collide with the render-cache family before starting.
6. **Text size on canvas-drawn text** (row 47, M). Map labels, planner, City Viewer and 3D ignore the new setting; the owner asked for it today.
7. **Markers' table not the laid-out market** (row 6, M). A marker stands up to several hundred metres from its town's plan on street villages and harbour towns.
8. **Print sheet PDF, raster-page first** (row 34, M). The export menu row was removed at IA-3; the writer does not exist.
9. **Volcano caldera lake and 3D anti-aliasing** (rows 19 and 36, S each). Small, isolated.
10. **3D-4 lit drape, sea and atmosphere** (row 21, L). The largest visible item; only if the owner wants the 3D view next.
