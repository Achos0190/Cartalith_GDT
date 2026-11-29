# archive/

**Nothing in this folder is read by default, and nothing in it is current.** Owner, Ruling IG (2026-11-29):
*"we should only have the research and information present for the current godot version"*. Documents that no
longer describe the current app were moved here with `git mv`, so `git log --follow archive/<name>` shows their
history. Code comments and older documents that cite one of these by its bare name mean the file here: **a name
that is not at the root is in `archive/`**. Do not edit these files; a frozen copy that needs correcting is
superseded by a current document instead. Status is `cartalith-native/docs/STATUS.md`; what is left is
`OUTSTANDING_WORK.md`.

The plan and the per-file evidence for each move are `DOCS_RESTRUCTURE_PLAN_2026-11-29.md` (here).

## The core documents, frozen before their lean rewrites (2026-11-29)

| Frozen copy | Current, lean version | Why |
|---|---|---|
| `STATUS_2026-11-29.md` | `cartalith-native/docs/STATUS.md` | every dated change entry, the milestone ledger and its totals, the "last seven days" narrative and the known-defects list, verbatim |
| `LARGE_ITEM_RULINGS_2026-11-29.md` | `LARGE_ITEM_RULINGS.md` | every ruling in full; the lean file keeps the rulings in force and a one-line stub for every other letter |
| `DECISIONS_2026-11-29.md` | `DECISIONS.md` | every decision with its full measurement and re-baseline narrative; section numbers unchanged in the lean file |
| `MISTAKES_2026-11-29.md` | `MISTAKES.md` | every entry with its session narrative; the lean file keeps every preflight row, rule and count |
| `CLAUDE_2026-11-29.md` | `CLAUDE.md` | the Contents table with a row for every document before the move |

## Root documents (and the retired port CHANGELOG)

| Old path | Now | Why |
|---|---|---|
| `ALIGNMENT_AUDIT.md` | `archive/ALIGNMENT_AUDIT.md` | self-described dated audit (2026-09-24), findings only; its one open gap list is already a line in OUTSTANDING (Towns) |
| `ANNOTATION_AUDIT.md` | `archive/ANNOTATION_AUDIT.md` | dated census (2026-09-28), findings only; the live row is Ruling BK in OUTSTANDING |
| `ANNOTATION_REVIEW_2026-10-12.md` | `archive/ANNOTATION_REVIEW_2026-10-12.md` | dated verifier review, findings only |
| `ASSET_LIBRARY_SCOPE.md` | `archive/ASSET_LIBRARY_SCOPE.md` | Phase 4 built (library persists per device, Ruling FR); 0 open rows (AP-8 device pass is the proposal's) |
| `BORDER_FORMATION_RESEARCH.md` | `archive/BORDER_FORMATION_RESEARCH.md` | research for Ruling GL F25; built as Ruling GO; no open row |
| `CITY_MAP_LOOK_SCOPE.md` | `archive/CITY_MAP_LOOK_SCOPE.md` | CL-0..CL-11 built (`poi_bridge` exists); 0 CL- ids in OUTSTANDING |
| `CPU_MULTITHREADING_SCOPE.md` | `archive/CPU_MULTITHREADING_SCOPE.md` | 3 milestones built (`rayon` in the workspace); 0 open rows |
| `DCC_CONTROL_INDEX.md` | `archive/DCC_CONTROL_INDEX.md` | self-described "frozen audit of 2026-08-18, not the state of the shell" |
| `DOCS_AUDIT_2026-11-16.md` | `archive/DOCS_AUDIT_2026-11-16.md` | dated cut |
| `DOCS_RESTRUCTURE_PLAN_2026-11-29.md` | `archive/DOCS_RESTRUCTURE_PLAN_2026-11-29.md` | the Ruling IG audit and move plan; applied 2026-11-29 |
| `DUPLICATE_WAYS_FINDING_2026-10-18.md` | `archive/DUPLICATE_WAYS_FINDING_2026-10-18.md` | findings only; cause fixed |
| `ECONOMY_SCOPE.md` | `archive/ECONOMY_SCOPE.md` | economy aggregation built; 0 open rows |
| `EDIFICE_AND_STREAKS_2026-10-18.md` | `archive/EDIFICE_AND_STREAKS_2026-10-18.md` | findings only; answered by Ruling CM/CO |
| `EDIT_FROM_CONTEXT_AUDIT.md` | `archive/EDIT_FROM_CONTEXT_AUDIT.md` | findings-only audit |
| `EROSION_GEOLOGICAL_TIME_SCOPE.md` | `archive/EROSION_GEOLOGICAL_TIME_SCOPE.md` | "partial by its own account"; its missing parts are taken by Ruling BH / `GEOLOGY_FIRST_SCOPE.md` |
| `FACTION_HUB_DESIGN.md` | `archive/FACTION_HUB_DESIGN.md` | hub built (STATUS); 0 open rows |
| `FACTION_SURFACES_INVENTORY.md` | `archive/FACTION_SURFACES_INVENTORY.md` | self-described snapshot (2026-10-05) |
| `FUNCTIONAL_CONTRACT.md` | `archive/FUNCTIONAL_CONTRACT.md` | legacy-HTML capability ledger tagged per DECISIONS 7d; the port is past it; 0 open rows |
| `GENERATION_PIPELINE_ARCHITECTURE_RESEARCH.md` | `archive/GENERATION_PIPELINE_ARCHITECTURE_RESEARCH.md` | agent research (2026-08-24); its own section 4 says what has since been built |
| `GOVERNMENTS_SCOPE.md` | `archive/GOVERNMENTS_SCOPE.md` | G1 built (STATUS, Ruling CZ; `civ_default_government` exists); 0 open rows |
| `GPU_COMPUTE_PILOT_SCOPE.md` | `archive/GPU_COMPUTE_PILOT_SCOPE.md` | the pilot is done; superseded by GPU_LAYER_INTEGRATION_SCOPE |
| `GUI_FEATURE_PARITY_SCOPE.md` | `archive/GUI_FEATURE_PARITY_SCOPE.md` | self-described 2026-08-18 audit |
| `GUI_GAP_REGISTER.md` | `archive/GUI_GAP_REGISTER.md` | self-described "history, not status" (8 671 lines); the device-build recipe it holds must be copied to ANDROID_BUILD_SCOPE first (memory note cartalith_apk_build_and_drop) |
| `GUI_PLANS_AUDIT_2026-11-16.md` | `archive/GUI_PLANS_AUDIT_2026-11-16.md` | dated cut, findings only |
| `GUI_SHELL_SCOPE.md` | `archive/GUI_SHELL_SCOPE.md` | self-described superseded, "kept for history" |
| `HETEROGENEOUS_COMPUTE_RESEARCH.md` | `archive/HETEROGENEOUS_COMPUTE_RESEARCH.md` | owner-supplied research, "mostly not yet applicable"; 0 rows |
| `HYDROLOGY_CLASSIFICATION_RESEARCH.md` | `archive/HYDROLOGY_CLASSIFICATION_RESEARCH.md` | verbatim import; applied as Rulings Q and T; 0 open rows |
| `JOURNEY_PLANNER_SCOPE.md` | `archive/JOURNEY_PLANNER_SCOPE.md` | jp* planner built; 0 open rows (R8 cites the view, not the scope) |
| `LAKE_FILL_RESEARCH.md` | `archive/LAKE_FILL_RESEARCH.md` | research (2026-10-10); lake balance built (`apply_lake_balance`) |
| `LANDMARK_GENERATION_RESEARCH.md` | `archive/LANDMARK_GENERATION_RESEARCH.md` | owner-supplied verbatim import; the scope absorbs it |
| `LINEART_METHODS_RESEARCH_2026-10-18.md` | `archive/LINEART_METHODS_RESEARCH_2026-10-18.md` | data-only research; recommendation lives in the proposal |
| `LLM_INTEGRATION_RESEARCH.md` | `archive/LLM_INTEGRATION_RESEARCH.md` | research that LLM_ASSISTANT_SCOPE absorbed; no status column, no rows |
| `LOD_TILING_BASE_SCOPE.md` | `archive/LOD_TILING_BASE_SCOPE.md` | base built (`cartalith-spatial`); 0 open rows |
| `LOD_TILING_INTEGRATION_SCOPE.md` | `archive/LOD_TILING_INTEGRATION_SCOPE.md` | tiers built; 0 open rows |
| `MAP_INTERACTION_RESEARCH.md` | `archive/MAP_INTERACTION_RESEARCH.md` | research feeding MOBILE_SHELL_PROPOSAL 2.5, answered by Rulings EB/EC |
| `MARKDOWN_VAULT_INTEGRATION.md` | `archive/MARKDOWN_VAULT_INTEGRATION.md` | owner-supplied V1 design, scheduled and built via MARKDOWN_VAULT_SCOPE |
| `MARKDOWN_VAULT_SCOPE.md` | `archive/MARKDOWN_VAULT_SCOPE.md` | vault milestones built (`cartalith-vault` crate); open rows cite VAULT_EDITOR_PROPOSAL and STATUS |
| `MEDIEVAL_TOWN_GROWTH_RESEARCH.md` | `archive/MEDIEVAL_TOWN_GROWTH_RESEARCH.md` | research for a judgement that Ruling FE answered; 0 rows |
| `MISTAKES_CANDIDATES_2026-10-26.md` | `archive/MISTAKES_CANDIDATES_2026-10-26.md` | header: merged into MISTAKES.md 2026-11-11, "kept for history"; delete the OUTSTANDING Test-hygiene line |
| `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` | `archive/MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` | findings only; answered by Rulings CI/CU |
| `MVP_SCOPE.md` | `archive/MVP_SCOPE.md` | Phase 1 boundary; complete |
| `NEW_WORLD_PREVIEW_PROPOSAL.md` | `archive/NEW_WORLD_PREVIEW_PROPOSAL.md` | built under Ruling CE; 0 NWP- ids in OUTSTANDING |
| `OUTSTANDING_AUDIT_2026-10-11.md` | `archive/OUTSTANDING_AUDIT_2026-10-11.md` | dated cut |
| `OUTSTANDING_AUDIT_2026-11-12_A.md` | `archive/OUTSTANDING_AUDIT_2026-11-12_A.md` | dated cut |
| `OUTSTANDING_AUDIT_2026-11-12_B.md` | `archive/OUTSTANDING_AUDIT_2026-11-12_B.md` | dated cut |
| `OUTSTANDING_AUDIT_2026-11-12_C.md` | `archive/OUTSTANDING_AUDIT_2026-11-12_C.md` | dated cut |
| `OUTSTANDING_WORK_ARCHIVE_2026-11-22.md` | `archive/OUTSTANDING_WORK_ARCHIVE_2026-11-22.md` | already a frozen archive (5 717 lines); `git mv` it, nothing else changes |
| `OWNER_FINDINGS_2026-11-21.md` | `archive/OWNER_FINDINGS_2026-11-21.md` | owner bug list of 2026-11-21, answered by Rulings GI/GL; 0 mentions in OUTSTANDING |
| `PARALLEL_STREETS_SCOPE.md` | `archive/PARALLEL_STREETS_SCOPE.md` | PS-0..PS-7 resolved (STATUS: PS-7 built, `urban_parallel_streets` on, no UI; Ruling HW/IB); 0 open rows in OUTSTANDING; if the owner wants the 1 870-line scope kept, KEEP-LEAN to ~500 |
| `PARITY_AUDIT.md` | `archive/PARITY_AUDIT.md` | three dated passes, findings only |
| `PC_SHELL_PROPOSAL.md` | `archive/PC_SHELL_PROPOSAL.md` | PC-1..PC-11 built (STATUS; `command_index` exists); 0 PC- ids open |
| `PHASE2_SCOPE.md` | `archive/PHASE2_SCOPE.md` | 21 milestones built; 0 open rows |
| `PIN_PALETTE_SCOPE.md` | `archive/PIN_PALETTE_SCOPE.md` | PP-1..PP-7 built (Rulings FD, FP; `PinMarker`); 0 PP- ids open |
| `PLANNER_AUDIT_2026-10-11.md` | `archive/PLANNER_AUDIT_2026-10-11.md` | read-only dated audit |
| `PORT_ONLY_FEATURES.md` | `archive/PORT_ONLY_FEATURES.md` | merged into `FEATURES.md` ("Beyond the legacy HTML"); original kept with its 2026-09-13 status column |
| `REFERENCE_MAP_RECONSTRUCTION_RESEARCH.md` | `archive/REFERENCE_MAP_RECONSTRUCTION_RESEARCH.md` | not a scope; RM- unbuilt (`reference_map_load` absent), 0 rows |
| `RELIGION_DIFFUSION_SCOPE.md` | `archive/RELIGION_DIFFUSION_SCOPE.md` | owner-supplied model built (`diffusion` exists); 0 open rows |
| `RELIGION_GOVERNMENT_EXPANSION_RESEARCH.md` | `archive/RELIGION_GOVERNMENT_EXPANSION_RESEARCH.md` | verbatim import; FH_R2_PLAN carries its open parts |
| `RIVERS_IN_MAP_SCOPE.md` | `archive/RIVERS_IN_MAP_SCOPE.md` | RIM-1..RIM-7 built (Ruling BU); 0 RIM- ids |
| `RIVER_GATE_MEASUREMENTS.md` | `archive/RIVER_GATE_MEASUREMENTS.md` | data-only, answered by Ruling CF |
| `RIVER_ZOOM_VISIBILITY_RESEARCH.md` | `archive/RIVER_ZOOM_VISIBILITY_RESEARCH.md` | research answered by Ruling EN (built) |
| `SCREENS_NEEDED.md` | `archive/SCREENS_NEEDED.md` | briefs for surfaces now designed and built |
| `SCULPT_FUNCTION_CHART.md` | `archive/SCULPT_FUNCTION_CHART.md` | 2026-08 chart of the HTML panel vs port |
| `SCULPT_LIVE_SCOPE.md` | `archive/SCULPT_LIVE_SCOPE.md` | L1-L3 built; 0 open rows |
| `STORY_PLANNING_SCOPE.md` | `archive/STORY_PLANNING_SCOPE.md` | settlement timelines and overlay built; 0 open rows |
| `STRANDED_TOOLS.md` | `archive/STRANDED_TOOLS.md` | self-described closed 2026-08-19, history only |
| `TERRAIN_APPEARANCE_RESEARCH.md` | `archive/TERRAIN_APPEARANCE_RESEARCH.md` | owner-supplied verbatim import; source of a built scope |
| `TERRAIN_APPEARANCE_SCOPE.md` | `archive/TERRAIN_APPEARANCE_SCOPE.md` | Phase 3 fidelity milestones built; open snow row lives in LOD_DETAIL_SCOPE |
| `TERRAIN_ARCHITECTURE_RESEARCH.md` | `archive/TERRAIN_ARCHITECTURE_RESEARCH.md` | owner-supplied, "mostly Phase-3-or-later"; 0 rows |
| `TERRAIN_STREAK_SPIKE_2026-10-18.md` | `archive/TERRAIN_STREAK_SPIKE_2026-10-18.md` | data-only spike, answered by Ruling CM |
| `TIMELINE_SCOPE.md` | `archive/TIMELINE_SCOPE.md` | timeline/collapse built; open rows cite CHRONOS_TIMELINE_DESIGN |
| `TOOLING_PLAN.md` | `archive/TOOLING_PLAN.md` | built under Ruling GP (`cartalith_trace` exists); 0 open rows |
| `TOWN_GENERATOR_JUDGEMENT.md` | `archive/TOWN_GENERATOR_JUDGEMENT.md` | owner questions answered by Ruling FE; changes built |
| `UNIFIED_TOOL_PLAN.md` | `archive/UNIFIED_TOOL_PLAN.md` | tool milestones A-F built (`tool_strip.gd`); 0 open rows; name collides with docs/UNIFIED_TOOL_PLAN.md |
| `UNWIRED_FUNCTIONS.md` | `archive/UNWIRED_FUNCTIONS.md` | self-described dated cut |
| `VOLCANO_APPEARANCE_NOTE_2026-10-19.md` | `archive/VOLCANO_APPEARANCE_NOTE_2026-10-19.md` | 20-line owner note; answered by research and Ruling CW |
| `WORLD_SCALE_CHATGPT_REVIEW_2026-11-22.md` | `archive/WORLD_SCALE_CHATGPT_REVIEW_2026-11-22.md` | its sections 3 and 4.1 merged into `WORLD_SCALE_TERRAIN_PLAN.md` section 13; Ruling GV applied the rest |
| `cartalith-native/docs/CHANGELOG.md` | `archive/CHANGELOG_native_retired.md` | retired 2026-08-31 and frozen; history before 2026-08-26 only (renamed: its name collides with the source project's CHANGELOG) |

## The source project's `docs/` tree (HTML era)

The whole tree, moved as `archive/source-project-docs/` (two of its names collide with root documents:
`ROADMAP.md` and `UNIFIED_TOOL_PLAN.md`). Its 15 research notes cited by `PROVENANCE.md` are archived with
it, their links repointed (owner answer). One note was not archived: `docs/research/lod extra info.md` moved
to `research/lod extra info.md`, since `LOD_DETAIL_SCOPE.md` builds on it.

| Old path | Now |
|---|---|
| `docs/AFFORDANCE_FIELD_PLAN.md` | `archive/source-project-docs/AFFORDANCE_FIELD_PLAN.md` |
| `docs/ASSET_PACK_FORMAT.md` | `archive/source-project-docs/ASSET_PACK_FORMAT.md` |
| `docs/ASSET_PACK_INTEGRATION.md` | `archive/source-project-docs/ASSET_PACK_INTEGRATION.md` |
| `docs/ATLAS_ARCHITECTURE.md` | `archive/source-project-docs/ATLAS_ARCHITECTURE.md` |
| `docs/BIOME_AND_VISUALS_PLAN.md` | `archive/source-project-docs/BIOME_AND_VISUALS_PLAN.md` |
| `docs/DEEP_MERGE_PLAN.md` | `archive/source-project-docs/DEEP_MERGE_PLAN.md` |
| `docs/GENERATOR_PARAMETERS.md` | `archive/source-project-docs/GENERATOR_PARAMETERS.md` |
| `docs/HANDOFF.md` | `archive/source-project-docs/HANDOFF.md` |
| `docs/LOD_PYRAMID_PLAN.md` | `archive/source-project-docs/LOD_PYRAMID_PLAN.md` |
| `docs/README.md` | `archive/source-project-docs/README.md` |
| `docs/ROADMAP.md` | `archive/source-project-docs/ROADMAP.md` |
| `docs/SCULPT_EDITOR_INTEGRATION_PLAN.md` | `archive/source-project-docs/SCULPT_EDITOR_INTEGRATION_PLAN.md` |
| `docs/SESSION_LOG_2026-06-10.md` | `archive/source-project-docs/SESSION_LOG_2026-06-10.md` |
| `docs/SESSION_LOG_2026-06-11.md` | `archive/source-project-docs/SESSION_LOG_2026-06-11.md` |
| `docs/UNIFIED_TOOL_PLAN.md` | `archive/source-project-docs/UNIFIED_TOOL_PLAN.md` |
| `docs/WORLD_CENTRIC_ARCHITECTURE.md` | `archive/source-project-docs/WORLD_CENTRIC_ARCHITECTURE.md` |
| `docs/WORLD_REGIONAL_TILING_PLAN.md` | `archive/source-project-docs/WORLD_REGIONAL_TILING_PLAN.md` |
| `docs/research/agricultural-productivity.md` | `archive/source-project-docs/research/agricultural-productivity.md` |
| `docs/research/asset-candidates.md` | `archive/source-project-docs/research/asset-candidates.md` |
| `docs/research/azgaar-comparative-analysis.md` | `archive/source-project-docs/research/azgaar-comparative-analysis.md` |
| `docs/research/better-terrain.md` | `archive/source-project-docs/research/better-terrain.md` |
| `docs/research/collapse-timeline-dynamics.md` | `archive/source-project-docs/research/collapse-timeline-dynamics.md` |
| `docs/research/compute-offload-audit.md` | `archive/source-project-docs/research/compute-offload-audit.md` |
| `docs/research/engine-optimization.md` | `archive/source-project-docs/research/engine-optimization.md` |
| `docs/research/food-logistics.md` | `archive/source-project-docs/research/food-logistics.md` |
| `docs/research/gravity-influence.md` | `archive/source-project-docs/research/gravity-influence.md` |
| `docs/research/lod extra info.md` | `research/lod extra info.md` |
| `docs/research/map-painting-ux.md` | `archive/source-project-docs/research/map-painting-ux.md` |
| `docs/research/multiscale-detail-editing.md` | `archive/source-project-docs/research/multiscale-detail-editing.md` |
| `docs/research/multiscale-rivers.md` | `archive/source-project-docs/research/multiscale-rivers.md` |
| `docs/research/natural-rivers.md` | `archive/source-project-docs/research/natural-rivers.md` |
| `docs/research/performance-audit-gen1.md` | `archive/source-project-docs/research/performance-audit-gen1.md` |
| `docs/research/physical-model-tails.md` | `archive/source-project-docs/research/physical-model-tails.md` |
| `docs/research/pipeline-order-audit.md` | `archive/source-project-docs/research/pipeline-order-audit.md` |
| `docs/research/political-fragmentation.md` | `archive/source-project-docs/research/political-fragmentation.md` |
| `docs/research/river-lod-brief.md` | `archive/source-project-docs/research/river-lod-brief.md` |
| `docs/research/river-overhaul.md` | `archive/source-project-docs/research/river-overhaul.md` |
| `docs/research/routing-audit.md` | `archive/source-project-docs/research/routing-audit.md` |
| `docs/research/rust-wasm-lod-brief.md` | `archive/source-project-docs/research/rust-wasm-lod-brief.md` |
| `docs/research/save-export-architecture-audit.md` | `archive/source-project-docs/research/save-export-architecture-audit.md` |
| `docs/research/scale-invariant-terrain.md` | `archive/source-project-docs/research/scale-invariant-terrain.md` |
| `docs/research/sdf-control-fields.md` | `archive/source-project-docs/research/sdf-control-fields.md` |
| `docs/research/settlement-density.md` | `archive/source-project-docs/research/settlement-density.md` |
| `docs/research/settlement-emergence.md` | `archive/source-project-docs/research/settlement-emergence.md` |
| `docs/research/settlement-generation-audit.md` | `archive/source-project-docs/research/settlement-generation-audit.md` |
| `docs/research/settlement-resources.md` | `archive/source-project-docs/research/settlement-resources.md` |
| `docs/research/solar-energy-budget.md` | `archive/source-project-docs/research/solar-energy-budget.md` |
| `docs/research/system-coupling-audit.md` | `archive/source-project-docs/research/system-coupling-audit.md` |
| `docs/research/tectonic-feature-graph.md` | `archive/source-project-docs/research/tectonic-feature-graph.md` |
| `docs/research/terrain-rendering-enhancement.md` | `archive/source-project-docs/research/terrain-rendering-enhancement.md` |
| `docs/research/travel-speeds.md` | `archive/source-project-docs/research/travel-speeds.md` |
| `docs/research/ui-unified-tool.md` | `archive/source-project-docs/research/ui-unified-tool.md` |
| `docs/research/ui-ux-upgrade.md` | `archive/source-project-docs/research/ui-ux-upgrade.md` |
| `docs/research/water-access-travel.md` | `archive/source-project-docs/research/water-access-travel.md` |
| `docs/research/weather-model-v2.md` | `archive/source-project-docs/research/weather-model-v2.md` |
| `docs/research/wildlife-layer.md` | `archive/source-project-docs/research/wildlife-layer.md` |

## `cartalith-native/drafts/` (GDScript drafts never loaded by Godot; their targets shipped)

| Old path | Now |
|---|---|
| `cartalith-native/drafts/mobile-shell/01_dcc_theme_classify.gd` | `archive/drafts/mobile-shell/01_dcc_theme_classify.gd` |
| `cartalith-native/drafts/mobile-shell/02_dcc_shell_density_unit.gd` | `archive/drafts/mobile-shell/02_dcc_shell_density_unit.gd` |
| `cartalith-native/drafts/mobile-shell/03_dcc_shell_phone_tabs.gd` | `archive/drafts/mobile-shell/03_dcc_shell_phone_tabs.gd` |
| `cartalith-native/drafts/mobile-shell/04_phone_domain_fan.gd` | `archive/drafts/mobile-shell/04_phone_domain_fan.gd` |
| `cartalith-native/drafts/mobile-shell/05_phone_menu_root.gd` | `archive/drafts/mobile-shell/05_phone_menu_root.gd` |
| `cartalith-native/drafts/mobile-shell/06_quick_drawer.gd` | `archive/drafts/mobile-shell/06_quick_drawer.gd` |
| `cartalith-native/drafts/mobile-shell/07_quick_bar_phone_drawer_patch.gd` | `archive/drafts/mobile-shell/07_quick_bar_phone_drawer_patch.gd` |
| `cartalith-native/drafts/mobile-shell/08_menus_tablet_bar.gd` | `archive/drafts/mobile-shell/08_menus_tablet_bar.gd` |
| `cartalith-native/drafts/mobile-shell/09_menus_phone_rows.gd` | `archive/drafts/mobile-shell/09_menus_phone_rows.gd` |
| `cartalith-native/drafts/mobile-shell/README.md` | `archive/drafts/mobile-shell/README.md` |
| `cartalith-native/drafts/mobile-shell/check_symbols.sh` | `archive/drafts/mobile-shell/check_symbols.sh` |
| `cartalith-native/drafts/pc-shell/01_menus_ids_helpers.gd` | `archive/drafts/pc-shell/01_menus_ids_helpers.gd` |
| `cartalith-native/drafts/pc-shell/02_menus_world.gd` | `archive/drafts/pc-shell/02_menus_world.gd` |
| `cartalith-native/drafts/pc-shell/03_menus_edit.gd` | `archive/drafts/pc-shell/03_menus_edit.gd` |
| `cartalith-native/drafts/pc-shell/04_menus_story.gd` | `archive/drafts/pc-shell/04_menus_story.gd` |
| `cartalith-native/drafts/pc-shell/05_menus_window.gd` | `archive/drafts/pc-shell/05_menus_window.gd` |
| `cartalith-native/drafts/pc-shell/06_menus_help_assets.gd` | `archive/drafts/pc-shell/06_menus_help_assets.gd` |
| `cartalith-native/drafts/pc-shell/07_command_index.gd` | `archive/drafts/pc-shell/07_command_index.gd` |
| `cartalith-native/drafts/pc-shell/08_shortcuts_dialog.gd` | `archive/drafts/pc-shell/08_shortcuts_dialog.gd` |
| `cartalith-native/drafts/pc-shell/09_app_keys.gd` | `archive/drafts/pc-shell/09_app_keys.gd` |
| `cartalith-native/drafts/pc-shell/10_dcc_shell_menu_hover.gd` | `archive/drafts/pc-shell/10_dcc_shell_menu_hover.gd` |
| `cartalith-native/drafts/pc-shell/11_tool_options_bar.gd` | `archive/drafts/pc-shell/11_tool_options_bar.gd` |
| `cartalith-native/drafts/pc-shell/90_pc_milestone_stubs.gd` | `archive/drafts/pc-shell/90_pc_milestone_stubs.gd` |
| `cartalith-native/drafts/pc-shell/README.md` | `archive/drafts/pc-shell/README.md` |
| `cartalith-native/drafts/pc-shell/check_symbols.sh` | `archive/drafts/pc-shell/check_symbols.sh` |
| `cartalith-native/drafts/stylus-input/00_stylus_tester.gd` | `archive/drafts/stylus-input/00_stylus_tester.gd` |
| `cartalith-native/drafts/stylus-input/01_dcc_settings_stylus.gd` | `archive/drafts/stylus-input/01_dcc_settings_stylus.gd` |
| `cartalith-native/drafts/stylus-input/10_pressure_curve.gd` | `archive/drafts/stylus-input/10_pressure_curve.gd` |
| `cartalith-native/drafts/stylus-input/11_hover_inner_ring.gd` | `archive/drafts/stylus-input/11_hover_inner_ring.gd` |
| `cartalith-native/drafts/stylus-input/README.md` | `archive/drafts/stylus-input/README.md` |
| `cartalith-native/drafts/stylus-input/check_symbols.sh` | `archive/drafts/stylus-input/check_symbols.sh` |

## `design/` rounds and canvases superseded by the DCC shell, phone and mobile-shell canvases

The archived `.dc.html` canvases load `support.js` from their own folder; that file stays in `design/`, so
open them from there (copy one back) if a canvas has to render. The pin-icon sheets, the landmark canvases,
and every canvas a GUI document cites as the target stay in `design/` (owner answer).

| Old path | Now |
|---|---|
| `design/Cartalith Android Phone.dc.html` | `archive/design/Cartalith Android Phone.dc.html` |
| `design/Cartalith GUI.dc.html` | `archive/design/Cartalith GUI.dc.html` |
| `design/Cartalith Measurement Toolbar.dc.html` | `archive/design/Cartalith Measurement Toolbar.dc.html` |
| `design/Cartalith Menu Structure v2.dc.html` | `archive/design/Cartalith Menu Structure v2.dc.html` |
| `design/Cartalith Menu Structure v3.dc.html` | `archive/design/Cartalith Menu Structure v3.dc.html` |
| `design/Cartalith Paint Toolbar.dc.html` | `archive/design/Cartalith Paint Toolbar.dc.html` |
| `design/ROUND3_INDEX.md` | `archive/design/ROUND3_INDEX.md` |
| `design/android-2026-08-30/Cartalith Android.dc.html` | `archive/design/android-2026-08-30/Cartalith Android.dc.html` |
| `design/android-2026-08-30/README.md` | `archive/design/android-2026-08-30/README.md` |
| `design/llm-assistant-2026-10-25/index.html` | `archive/design/llm-assistant-2026-10-25/index.html` |
| `design/new-world-preview-2026-10-11/mockup.html` | `archive/design/new-world-preview-2026-10-11/mockup.html` |
| `design/phone-redesign/Browse.dc.html` | `archive/design/phone-redesign/Browse.dc.html` |
| `design/phone-redesign/DirectionA.dc.html` | `archive/design/phone-redesign/DirectionA.dc.html` |
| `design/phone-redesign/DirectionB.dc.html` | `archive/design/phone-redesign/DirectionB.dc.html` |
| `design/phone-redesign/DirectionC.dc.html` | `archive/design/phone-redesign/DirectionC.dc.html` |
| `design/phone-redesign/Main.dc.html` | `archive/design/phone-redesign/Main.dc.html` |
| `design/phone-redesign/canvas.json` | `archive/design/phone-redesign/canvas.json` |
| `design/phone-redesign/cartalith-phone.html` | `archive/design/phone-redesign/cartalith-phone.html` |
| `design/proposed-2026-09-05-round2/AppDialogs.dc.html` | `archive/design/proposed-2026-09-05-round2/AppDialogs.dc.html` |
| `design/proposed-2026-09-05-round2/AssetFamilies.dc.html` | `archive/design/proposed-2026-09-05-round2/AssetFamilies.dc.html` |
| `design/proposed-2026-09-05-round2/BiomePaint.dc.html` | `archive/design/proposed-2026-09-05-round2/BiomePaint.dc.html` |
| `design/proposed-2026-09-05-round2/BrowseModes.dc.html` | `archive/design/proposed-2026-09-05-round2/BrowseModes.dc.html` |
| `design/proposed-2026-09-05-round2/DataManager.dc.html` | `archive/design/proposed-2026-09-05-round2/DataManager.dc.html` |
| `design/proposed-2026-09-05-round2/LayersPopover.dc.html` | `archive/design/proposed-2026-09-05-round2/LayersPopover.dc.html` |
| `design/proposed-2026-09-05-round2/Main.dc.html` | `archive/design/proposed-2026-09-05-round2/Main.dc.html` |
| `design/proposed-2026-09-05-round2/MenuOrphans.dc.html` | `archive/design/proposed-2026-09-05-round2/MenuOrphans.dc.html` |
| `design/proposed-2026-09-05-round2/PhoneFailureStates.dc.html` | `archive/design/proposed-2026-09-05-round2/PhoneFailureStates.dc.html` |
| `design/proposed-2026-09-05-round2/PhoneOverflow.dc.html` | `archive/design/proposed-2026-09-05-round2/PhoneOverflow.dc.html` |
| `design/proposed-2026-09-05-round2/PhoneViewportControls.dc.html` | `archive/design/proposed-2026-09-05-round2/PhoneViewportControls.dc.html` |
| `design/proposed-2026-09-05-round2/Timeline.dc.html` | `archive/design/proposed-2026-09-05-round2/Timeline.dc.html` |
| `design/proposed-2026-09-05-round2/WorldDockB.dc.html` | `archive/design/proposed-2026-09-05-round2/WorldDockB.dc.html` |
| `design/proposed-2026-09-05-round2/_mk.sh` | `archive/design/proposed-2026-09-05-round2/_mk.sh` |
| `design/proposed-2026-09-05-round2/_shared.css` | `archive/design/proposed-2026-09-05-round2/_shared.css` |
| `design/proposed-2026-09-05-round2/canvas.json` | `archive/design/proposed-2026-09-05-round2/canvas.json` |
| `design/proposed-2026-09-05-round2/cartalith-blocked-surfaces.html` | `archive/design/proposed-2026-09-05-round2/cartalith-blocked-surfaces.html` |
| `design/proposed-2026-09-05/DataPane.dc.html` | `archive/design/proposed-2026-09-05/DataPane.dc.html` |
| `design/proposed-2026-09-05/DeltaVertical.dc.html` | `archive/design/proposed-2026-09-05/DeltaVertical.dc.html` |
| `design/proposed-2026-09-05/Main.dc.html` | `archive/design/proposed-2026-09-05/Main.dc.html` |
| `design/proposed-2026-09-05/Modal.dc.html` | `archive/design/proposed-2026-09-05/Modal.dc.html` |
| `design/proposed-2026-09-05/Relations.dc.html` | `archive/design/proposed-2026-09-05/Relations.dc.html` |
| `design/proposed-2026-09-05/Religion.dc.html` | `archive/design/proposed-2026-09-05/Religion.dc.html` |
| `design/proposed-2026-09-05/SettlementExtras.dc.html` | `archive/design/proposed-2026-09-05/SettlementExtras.dc.html` |
| `design/proposed-2026-09-05/StatusBar.dc.html` | `archive/design/proposed-2026-09-05/StatusBar.dc.html` |
| `design/proposed-2026-09-05/Wildlife.dc.html` | `archive/design/proposed-2026-09-05/Wildlife.dc.html` |
| `design/proposed-2026-09-05/_mk.sh` | `archive/design/proposed-2026-09-05/_mk.sh` |
| `design/proposed-2026-09-05/_shared.css` | `archive/design/proposed-2026-09-05/_shared.css` |
| `design/proposed-2026-09-05/canvas.json` | `archive/design/proposed-2026-09-05/canvas.json` |
| `design/proposed-2026-09-05/cartalith-undrawn-surfaces.html` | `archive/design/proposed-2026-09-05/cartalith-undrawn-surfaces.html` |
| `design/round3-corrected/FindOnMap.dc.html` | `archive/design/round3-corrected/FindOnMap.dc.html` |
| `design/round3-corrected/Main.dc.html` | `archive/design/round3-corrected/Main.dc.html` |
| `design/round3-corrected/Rail.dc.html` | `archive/design/round3-corrected/Rail.dc.html` |
| `design/round3-corrected/SaveLayout.dc.html` | `archive/design/round3-corrected/SaveLayout.dc.html` |
| `design/round3-corrected/canvas.json` | `archive/design/round3-corrected/canvas.json` |
| `design/round3-corrected/cartalith-round3-redrawn.html` | `archive/design/round3-corrected/cartalith-round3-redrawn.html` |
| `design/vault-browser-2026-09-21/Cartalith Vault Browser.dc.html` | `archive/design/vault-browser-2026-09-21/Cartalith Vault Browser.dc.html` |
| `design/vault-browser-2026-09-21/support.js` | `archive/design/vault-browser-2026-09-21/support.js` |

## Scope and research documents cut lean (Ruling IG, step 6)

The original of each is frozen here verbatim; the live file keeps the design still in force, the open milestones and every cited section number.

| Live file | Frozen original | Cut |
|---|---|---|
| `GEOLOGY_FIRST_SCOPE.md` | `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md` | the measured findings of GF-0..GF-8, the GF-10 NO-GO and the stream-power refresh (5.4-5.11), the as-built narration under 7 (GF-4/5/6/8 measured, Ruling BY/CG/CH follow-ups), 4.15, 1.1-1.5 and the amendment preamble |
| `URBAN_MORPHOLOGY_SCOPE.md` | `archive/URBAN_MORPHOLOGY_SCOPE_2026-11-29.md` | per-milestone golden-verification, mutation-testing and survivor logs, fixture-round narration and "corrections to later milestones" (milestones 1-17 are closed) |
| `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` | `archive/ELEVATION_FIELD_ARCHITECTURE_RESEARCH_2026-11-29.md` | 8.1 (the 2026-09-27 re-opening at the symbols), the built EF-9.0..EF-9.4 milestone bodies and 8.4 Findings (the measurements behind Ruling CL) |
| `cartalith-native/docs/3D_TERRAIN_RENDER_RESEARCH.md` | `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` | the survey sections folded into `3D_VIEWPORT_SCOPE.md` (what the engine produced, the visibility-driven rendering survey, the five approaches, milestones D, conflicts E) and the parked-status note |
| `EDITING_TOOLS_SCOPE.md` | `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` | 3 (what existed when scoped) and the design and acceptance bodies of the built milestones ET-D1..D3, ET-C1, C3, C4, ET-E1..E4 and ET-F1..F3 |
| `EDITING_TOOLS_SCOPE.md` | `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` | 3 (what existed when scoped) and the design and acceptance bodies of the built milestones ET-D1..D3, ET-C1, C3, C4, ET-E1, E2 and ET-F1..F3 |
| `COASTAL_SETBACK_RESEARCH.md` | `archive/COASTAL_SETBACK_RESEARCH_2026-11-29.md` | the cited-example survey 1.1-1.8 (the findings are Summary 0 and the sources 6), the engine-as-read 2.1-2.3, the CS-0 measurement tables 7.1-7.6 and the as-built narration 8.1-8.2 |
| `PERFORMANCE_BENCHMARKS.md` | `archive/PERFORMANCE_BENCHMARKS_2026-11-29.md` | the 2026-08-24/25 tables superseded by the Snapdragon and per-stage measurements of 12 (3.1-3.5, 4, 5.1-5.5, 7.1-7.3) and the as-fixed narration of 9.1, 9.2, 10.2 and 10.3 |
| `MEMORY_OPTIMIZATION_SCOPE.md` | `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` | the 2026-08-16 first pass, the 2026-08-25 measurement narration (generation peak method and tables, R1-R3 audit and verification, overlay levers) and the 2026-09-27 pass tables; the ranked list, what is not a candidate and what is left are kept |
| `MEMORY_OPTIMIZATION_SCOPE.md` | `archive/MEMORY_OPTIMIZATION_SCOPE_2026-11-29.md` | the 2026-08-16 first pass, the 2026-08-25 measurement narration (generation peak method and tables, R1-R3 audit and verification, overlay levers) and the 2026-09-27 pass tables; the ranked list, what is not a candidate and what is left are kept |
| `3D_VIEWPORT_SCOPE.md` | `archive/3D_VIEWPORT_SCOPE_2026-11-29.md` | the evidence behind 2.1 (device sharing), 2.4 (the scope's own measurements) and the 3D-0 tables 8.1, 8.2 and 8.4; the design, gate, milestones, risks, owner questions, 8.3 and the go/no-go are kept |
| `CUSTOM_QUICK_BAR_SCOPE.md` | `archive/CUSTOM_QUICK_BAR_SCOPE_2026-11-29.md` | the "what exists today" read (1) and the dated CQ-0 to CQ-7 measurement sections 11-16 and 18; the design (3-5), milestones, risks, owner questions and the CQ-8 as-built sections 17 and 19 are kept |
| `DCC_SHELL_SCOPE.md` | `archive/DCC_SHELL_SCOPE_2026-11-29.md` | the 2026-08-17/18 records: the control-index and design-import sections, the concurrent-work note and the three "as built" sections for milestones 1-3, whose files no longer exist |
| `CUSTOM_QUICK_BAR_SCOPE.md` | `archive/CUSTOM_QUICK_BAR_SCOPE_2026-11-29.md` | the "what exists today" read (1) and the dated CQ-0 to CQ-7 measurement sections 11-16 and 18; the design (3-5), milestones, risks, owner questions and the CQ-8 as-built sections 17 and 19 are kept |
| `DCC_SHELL_SCOPE.md` | `archive/DCC_SHELL_SCOPE_2026-11-29.md` | the 2026-08-17/18 records: the control-index and design-import sections, the concurrent-work note and the three "as built" sections for milestones 1-3, whose files no longer exist |
| `DELTA_GEOMETRY_RESEARCH.md` | `archive/DELTA_GEOMETRY_RESEARCH_2026-11-29.md` | 6 (the deltas read at the symbols on 2026-11-11), and the dated build, diagnosis and fix narration of 10, 11 and 12; the research (1-5), redesign (7), bars (8), Ruling ER (13) and Ruling EV (14) are kept |
| `MILITARY_MANPOWER_SCOPE.md` | `archive/MILITARY_MANPOWER_SCOPE_2026-11-29.md` | the worked-example and live-figure verification of 3.1, 3.2 and 3.2a; the verbatim specification, the derivation, the four findings, campaigns (5) and the garrison and year-cursor sections are kept |
| `ROADMAP.md` | `archive/ROADMAP_2026-11-29.md` | the per-phase history of phases 0-5 (corrections recorded as the work started), condensed to what each phase is; phase 6, the render target, "Not a phase: LOD and large worlds" and the open options are kept |
| `ROADMAP.md` | `archive/ROADMAP_2026-11-29.md` | the per-phase history of phases 0-5 (corrections recorded as the work started), condensed to what each phase is; phase 6, the render target, "Not a phase: LOD and large worlds" and the open options are kept |
| `STYLUS_HAPTICS_RESEARCH.md` | `archive/STYLUS_HAPTICS_RESEARCH_2026-11-29.md` | the process narration of the 2026-11-01 fact-check and the 2026-11-02 supplement merge (their corrections are already in the text and the tags [verified/secondary/unconfirmed: id] still point at the kept Sources), the HTML working copy paragraph (5.3) and the tablet-identity detail (1.1) |
