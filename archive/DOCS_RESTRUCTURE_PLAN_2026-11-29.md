# Documentation restructure plan, 2026-11-29 (Ruling IG audit)

**A dated cut; a read-only audit. It moves, edits and deletes nothing.** Written by an audit lane under Ruling IG (`LARGE_ITEM_RULINGS.md`, the last ruling): *"we should only have the research and information present for the current godot version"*. Verdicts are judgements from the evidence named in each row. Line counts are `wc -l` on 2026-11-29. Every "lean" or "after cuts" figure is an **estimate**, not a measurement. `STATUS.md` still wins on any status. Delete this file when section 8 is done.

**Method and limits.** Per file: (1) whether `OUTSTANDING_WORK.md` names the file or one of its milestone ids; (2) whether the file's own header calls it superseded, a dated cut, history, closed or retired; (3) for kept subsystem documents, one symbol searched with `git grep` in `cartalith-native/`. Milestone ids were grepped as prefixes (`CQ-`, `ET-`, `RR-`), so a prefix shared by two documents (`AP-`, `SP-`, `SH-`, `ET-`) was settled by reading the OUTSTANDING line. No scope document was read end to end: a KEEP-LEAN cut figure comes from the file's size and its milestone history. **`cartalith-native/docs/evidence/` (5 130 tracked files) is out of scope and must not move**: Rust tests read `docs/evidence/assistant-actions-ac0-2026-10-31/tools/tasks.json` (`tests/ac2_actions.rs`, `tests/ac4_live.rs`).

## 1. Summary

### 1a. Text documents (root `*.md`, `cartalith-native/docs/*.md`, the source project's `docs/` tree)

| Verdict | Files | Lines now | Lines that leave the active tree | Lines left |
|---|---:|---:|---:|---:|
| KEEP | 58 | 36,634 | 0 | 36,634 |
| KEEP-LEAN | 20 | 40,580 | 27,230 (cut, estimate) | 13,350 |
| ARCHIVE | 115 | 96,008 | 96,008 | 0 |
| MERGE | 2 | 705 | 625 (each merged file keeps about 40 lines) | 80 |
| OWNER | 15 | 1,861 | 1,861 if the owner takes the default (ARCHIVE) | 0 |
| **Total** | **210** | **175,788** | **123,863** (OWNER excluded) or **125,724** (OWNER taken as ARCHIVE) | **50,064** (OWNER excluded) |

The active documentation falls from 175,788 lines to about **50,064**. The cores in it are STATUS ~1 200, rulings ~1 400, DECISIONS ~700, MISTAKES ~500, CLAUDE.md ~130 (sections 2 to 6). The four porting references are untouched (`SAVEFILE_COMPAT.md` alone is 3 970 lines).

ARCHIVE lines by place:

| Place | ARCHIVE files | ARCHIVE lines |
|---|---:|---:|
| root `*.md` | 74 | 55,756 |
| `cartalith-native/docs/` (`CHANGELOG.md`, retired) | 1 | 29,582 |
| `docs/` (source project) | 40 | 10,670 |

### 1b. Other trees (files and size; most is not Markdown)

| Tree | Verdict | Size | Evidence |
|---|---|---|---|
| `reference/` | KEEP (fixed) | 7.8 MB, 5 files | frozen snapshots; every scope line range resolves against them |
| `skills/` (6 skills; installed copies under `.claude/skills/`) | KEEP | 92 KB, 12 files | agent skills, not documentation; `SKILLS.md` names them |
| `cartalith-native/drafts/` (3 folders) | ARCHIVE | 448 KB | unapplied drafts whose targets shipped: `DccTheme.classify` and `class_short_dp` in `dcc_theme.gd` (mobile-shell), `shell/command_index.gd` (pc-shell), `StylusInput` in `colour_paint_tool.gd` and `map_overlay.gd` (stylus-input); each README says it is not a status record |
| `html/` | OWNER (default: leave in place) | 60 MB | the HTML working copy (v2.72 to v2.74 DCC tests, changelogs, audits), not the Godot app; held by the owner ("no HTML work", OUTSTANDING Held) |
| `design/` | per folder, section 7 | 38 MB, 227 tracked files | kept: canvases the GUI documents cite as the target; archived: superseded rounds |

## 2. STATUS.md: what a lean rewrite keeps and drops

`cartalith-native/docs/STATUS.md` is **10 737 lines** (11 `##` and 271 `###` headings). Read at its headings: lines 1 to 4 637 are dated change entries, newest first; then `Orientation` (4 638), `What this file is` (4 855), `The last seven days` (4 903), `What is left` (8 226, a copy of OUTSTANDING), `Milestone ledger` (8 346, about 1 700 lines), `Ledger totals` (10 079), `Claims this file deliberately does not make`, `Known defects in the project record` (10 208, about 170 lines), `Maintaining this file`, and one late entry at 10 718.

**Keep (about 1 200 lines, estimate), one block per area stating what the app does now and a symbol to check it at:** generation pipeline and parity; rivers, water and lakes; terrain appearance, LOD and 3D; civilisation (factions, governments, borders, economy, military, religion); routes, planner and travel; towns and urban layout (with the switches that are ON in the app and OFF in `WorldParams::defaults`, each named once); timeline and story; vault and retrieval; the assistant; editing tools, colour paint, labels and pins; save format and export; desktop, tablet and phone shells; Android and device state; performance and GPU. Plus the `Orientation` block (trimmed), the `Maintaining this file` rules, the newest test total and build version once, and only the known defects still true.

**Drop, after freezing the whole file verbatim as `archive/STATUS_2026-11-29.md`:** every dated per-change entry with its measurement log, probe names, mutant counts and frame lists (about 4 600 lines); `What is left`; the milestone ledger and ledger totals (a count log, the kind of second source CLAUDE.md warns about); the `Where we left off` narrative.

**Hazard:** OUTSTANDING_WORK and other documents cite STATUS entries by title ("Ruling HU", "Pin size law", "Labels on touch", "Vault rows"). The lean file must keep a heading for each, or the citing row must be rewritten to point at the archive.

## 3. LARGE_ITEM_RULINGS.md: only rulings still in force

4 213 lines and **145 `## Ruling` headings** (AA to IG), plus the pre-letter blocks (the "eighteen Large rows", the four GUI blockers, Rulings A to G of 2026-09-07/08, the 2026-09-06 "nineteen decisions"). Superseded or withdrawn, found by grepping `supersed|withdrawn|reopens|overrides|reverses|retires` and reading each hit:

| Ruling | Superseded by |
|---|---|
| G | itself: withdrawn the same hour (2026-09-08), refuted by its own verifier; no successor |
| D | FM (2026-11-16): the per-stage tablet `Run stage NN` button was never built; DT, DY, EG reshaped the shells |
| ED | EE (2026-11-02), which "supersedes the parts of Ruling ED that looked past standard input" |
| EE | EK (2026-11-09): the "no Kotlin plugin, no BLE" clause is lifted for a read-only Stylo 2 plugin (in part) |
| DK | EP (2026-11-11, partly reopens) and ID (2026-11-28, reopens): the small model is scheduled for after the rest |
| DD, DI | DS (2026-10-26): Apply on a setting proposal now regenerates; it overrides their "Apply never regenerates" rule |
| DT ("domain tab keeps GENERATE") | EH (2026-11-08): the phone's GENERATE column retires |
| CK (Q2, Q3) | DY (2026-11-01, PQ6): World renamed Records; the tablet menu split reopens both |
| AV (Military wording) | AW (2026-09-24), which says "Supersedes Ruling AV's Military wording" |
| AF (cadence question) | AP and AQ (2026-09-23/24): a derived view replaces the persisted Journey entity (in part) |
| EN (item 5, "rivers never move") | ES (2026-11-12) and EV (2026-11-13), each "overrides Ruling EN item 5" |
| EY (the PC's GPU default) | HP (2026-11-23): CPU by default on every device |
| EZ (item 2, the PC's GPU default) | HP, as above |
| FN | FQ (2026-11-16), then FS (2026-11-17): the river stretch ships ON |
| FQ ("stays OFF" reading) | FS (2026-11-17): accepted at 4.1 / 3.7 % and shipped |

**Count: 16 rulings superseded in whole or in part** (G, D, ED, EE, DK, DD, DI, DT, CK, AV, AF, EN, EY, EZ, FN, FQ); G, D and FN are wholly gone. Two further items of the 2026-09-06 block carry inline `Superseded` marks (by AO and AP). The grep finds only supersessions that name themselves; a rule overtaken silently by a later build would not appear, so treat 16 as a floor.

**A second cut matters more.** Many rulings are one-shot answers or schedules ("HQ's answers", "stop at PS-2 + fix E", "build the tooling plan") whose outcome is a built feature that STATUS records. A lean file keeps a ruling only if it states a standing rule a later change must obey: BK (annotation), EG and EM (the 900 dp line, screen decides class), HP (CPU default), GV (region provenance), FT (no map rotation), the §7p re-baseline rulings, EN (river drawing rule), FA/FC (pin rules), GI/HK (faction rules). From the headings I estimate **60 to 70 of the 145 are standing rules**, about **1 400 lines** kept (estimate), the rest frozen verbatim in `archive/LARGE_ITEM_RULINGS_2026-11-29.md`.

**No ruling letter may disappear.** Rust and GDScript comments cite rulings by letter 6 700 times (187 distinct `Ruling XX` strings; Ruling BK requires it). The lean file keeps a one-line stub for each dropped ruling (`Ruling HQ: answered, built; text in archive/LARGE_ITEM_RULINGS_2026-11-29.md`), so `grep "Ruling EV"` still lands somewhere.

## 4. DECISIONS.md

1 647 lines, 28 `##` sections (§1 to §9, §7a to §7r). Keep each decision and its one-paragraph reason; drop the measurement narrative. **§4 "2D only for v1" is superseded in part by §4a** (3D approved, Ruling CS); keep both with a pointer. The largest sections hold re-baseline logs: §7l (816 to 1 173, 358 lines), §7p (1 362 to 1 589, 227 lines), §7i (524 to 641). §8 (documentation here, code in a new repository) and §9 (Godot version pinned) are administrative and shrink to a line each. §7b, §7c, §7e to §7g, §7k, §7m to §7o, §7q, §7r are decisions still true of the code. Estimate **about 700 lines kept**; original frozen as `archive/DECISIONS_2026-11-29.md`. **Section numbers must not change**: code comments cite `DECISIONS.md §7i`, `§7p` and so on.

## 5. MISTAKES.md

855 lines. The **preflight table (lines 19 to 244)** is the owner's instruction of 2026-09-03 and stays whole. Below it, `Why each rule exists` (245 to 613) holds about 41 dated entries, many with a `×N` count, then `Merged candidates` (614 to 855). Keep the table, and per entry the rule, the root cause in two sentences, the `×N` and how to verify; drop each entry's session narrative (the 2026-09-07 and 2026-09-08 batch stories repeat a shape the entries above already state). Estimate **about 500 lines**; nothing in it is HTML-era, every row is a rule for this repository. Original frozen as `archive/MISTAKES_2026-11-29.md`.

## 6. The other core files

- **`OUTSTANDING_WORK.md`** (199 lines): keep unchanged; it is already the lean form. After the moves delete its Ruling IG row and the `Test hygiene: the staging file MISTAKES_CANDIDATES...` line.
- **`ARCHITECTURE.md`** (167), **`README.md`** (203), **`SESSION_HANDOFF.md`** (353): keep. README's reading order (lines 69 to 153) lists documents and shrinks by about 60 lines; SESSION_HANDOFF's tail "What was in flight (2026-10-19)" (line 290 on) is stale state the file says it must not carry.
- **`CLAUDE.md`** (386 lines): keep-lean to about 130. About 230 of its lines are the `Contents` table. Afterwards the table lists only kept files (about 60 rows, one line each), or is replaced by one sentence and `ls`. The naming-hazard section loses hazards 1 and 3 when `docs/` and the retired `CHANGELOG.md` move. Standing constraints and the working rules stay.

### 6b. CLAUDE.md `Contents` rows that would go

150 document rows match a file in this plan: **75 go** (ARCHIVE, MERGE or OWNER) and 75 stay.

`OUTSTANDING_WORK_ARCHIVE_2026-11-22.md` (ARCHIVE), `ALIGNMENT_AUDIT.md` (ARCHIVE), `PARITY_AUDIT.md` (ARCHIVE), `MVP_SCOPE.md` (ARCHIVE), `PHASE2_SCOPE.md` (ARCHIVE), `JOURNEY_PLANNER_SCOPE.md` (ARCHIVE), `ECONOMY_SCOPE.md` (ARCHIVE), `GOVERNMENTS_SCOPE.md` (ARCHIVE), `RELIGION_DIFFUSION_SCOPE.md` (ARCHIVE), `TIMELINE_SCOPE.md` (ARCHIVE), `STORY_PLANNING_SCOPE.md` (ARCHIVE), `ASSET_LIBRARY_SCOPE.md` (ARCHIVE), `TERRAIN_APPEARANCE_SCOPE.md` (ARCHIVE), `RIVERS_IN_MAP_SCOPE.md` (ARCHIVE), `UNIFIED_TOOL_PLAN.md` (ARCHIVE), `SCULPT_LIVE_SCOPE.md` (ARCHIVE), `EROSION_GEOLOGICAL_TIME_SCOPE.md` (ARCHIVE), `GPU_COMPUTE_PILOT_SCOPE.md` (ARCHIVE), `CPU_MULTITHREADING_SCOPE.md` (ARCHIVE), `LOD_TILING_BASE_SCOPE.md` (ARCHIVE), `LOD_TILING_INTEGRATION_SCOPE.md` (ARCHIVE), `MARKDOWN_VAULT_SCOPE.md` (ARCHIVE), `DCC_CONTROL_INDEX.md` (ARCHIVE), `SCULPT_FUNCTION_CHART.md` (ARCHIVE), `GUI_SHELL_SCOPE.md` (ARCHIVE), `GUI_FEATURE_PARITY_SCOPE.md` (ARCHIVE), `GUI_GAP_REGISTER.md` (ARCHIVE), `UNWIRED_FUNCTIONS.md` (ARCHIVE), `SCREENS_NEEDED.md` (ARCHIVE), `STRANDED_TOOLS.md` (ARCHIVE), `FUNCTIONAL_CONTRACT.md` (ARCHIVE), `PORT_ONLY_FEATURES.md` (MERGE), `PC_SHELL_PROPOSAL.md` (ARCHIVE), `LLM_INTEGRATION_RESEARCH.md` (ARCHIVE), `MISTAKES_CANDIDATES_2026-10-26.md` (ARCHIVE), `LINEART_METHODS_RESEARCH_2026-10-18.md` (ARCHIVE), `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` (ARCHIVE), `TERRAIN_STREAK_SPIKE_2026-10-18.md` (ARCHIVE), `EDIFICE_AND_STREAKS_2026-10-18.md` (ARCHIVE), `VOLCANO_APPEARANCE_NOTE_2026-10-19.md` (ARCHIVE), `CITY_MAP_LOOK_SCOPE.md` (ARCHIVE), `RIVER_GATE_MEASUREMENTS.md` (ARCHIVE), `MAP_INTERACTION_RESEARCH.md` (ARCHIVE), `LAKE_FILL_RESEARCH.md` (ARCHIVE), `NEW_WORLD_PREVIEW_PROPOSAL.md` (ARCHIVE), `RELIGION_GOVERNMENT_EXPANSION_RESEARCH.md` (ARCHIVE), `FACTION_SURFACES_INVENTORY.md` (ARCHIVE), `FACTION_HUB_DESIGN.md` (ARCHIVE), `DUPLICATE_WAYS_FINDING_2026-10-18.md` (ARCHIVE), `PLANNER_AUDIT_2026-10-11.md` (ARCHIVE), `OUTSTANDING_AUDIT_2026-10-11.md` (ARCHIVE), `OUTSTANDING_AUDIT_2026-11-12_A.md` (ARCHIVE), `OUTSTANDING_AUDIT_2026-11-12_B.md` (ARCHIVE), `OUTSTANDING_AUDIT_2026-11-12_C.md` (ARCHIVE), `ANNOTATION_AUDIT.md` (ARCHIVE), `ANNOTATION_REVIEW_2026-10-12.md` (ARCHIVE), `MARKDOWN_VAULT_INTEGRATION.md` (ARCHIVE), `TERRAIN_ARCHITECTURE_RESEARCH.md` (ARCHIVE), `HETEROGENEOUS_COMPUTE_RESEARCH.md` (ARCHIVE), `TERRAIN_APPEARANCE_RESEARCH.md` (ARCHIVE), `GENERATION_PIPELINE_ARCHITECTURE_RESEARCH.md` (ARCHIVE), `HYDROLOGY_CLASSIFICATION_RESEARCH.md` (ARCHIVE), `LANDMARK_GENERATION_RESEARCH.md` (ARCHIVE), `REFERENCE_MAP_RECONSTRUCTION_RESEARCH.md` (ARCHIVE), `PIN_PALETTE_SCOPE.md` (ARCHIVE), `TOWN_GENERATOR_JUDGEMENT.md` (ARCHIVE), `MEDIEVAL_TOWN_GROWTH_RESEARCH.md` (ARCHIVE), `DOCS_AUDIT_2026-11-16.md` (ARCHIVE), `GUI_PLANS_AUDIT_2026-11-16.md` (ARCHIVE), `EDIT_FROM_CONTEXT_AUDIT.md` (ARCHIVE), `RIVER_ZOOM_VISIBILITY_RESEARCH.md` (ARCHIVE), `PARALLEL_STREETS_SCOPE.md` (ARCHIVE), `BORDER_FORMATION_RESEARCH.md` (ARCHIVE), `TOOLING_PLAN.md` (ARCHIVE), `WORLD_SCALE_CHATGPT_REVIEW_2026-11-22.md` (MERGE)

Rows to rewrite: `cartalith-native/docs/` (CHANGELOG leaves; STATUS stays), `docs/` (drops with the folder), `design/` (names the kept list), `cartalith-native/drafts/` (drops), `html/` (only if it moves). The `reference/` row is unchanged.

## 3b. Root documents, per file

"Open in OUTSTANDING" means the file, or a milestone id of it, is named on a live row. Verdict KEEP-LEAN shows an estimated line count after cuts.

| File | Lines | Verdict | Evidence | After |
|---|---:|---|---|---:|
| `3D_VIEWPORT_SCOPE.md` | 1,476 | KEEP-LEAN | 3D-4..3D-8 open in OUTSTANDING (Rendering); `view3d_quadtree` exists; cut the as-built history | 900 |
| `ALIGNMENT_AUDIT.md` | 193 | ARCHIVE | self-described dated audit (2026-09-24), findings only; its one open gap list is already a line in OUTSTANDING (Towns) |  |
| `ANDROID_BUILD_SCOPE.md` | 795 | KEEP | build recipe + open row (remote debugger, device passes); Android is a shipping target |  |
| `ANDROID_UI_SPEC.md` | 978 | KEEP | per-screen inventory of the phone GUI target (`design/Cartalith-Android-2026-09-07.dc.html`); phone form ships |  |
| `ANNOTATION_AUDIT.md` | 962 | ARCHIVE | dated census (2026-09-28), findings only; the live row is Ruling BK in OUTSTANDING |  |
| `ANNOTATION_REVIEW_2026-10-12.md` | 379 | ARCHIVE | dated verifier review, findings only |  |
| `ARCHITECTURE.md` | 167 | KEEP | core file |  |
| `ASSET_LIBRARY_SCOPE.md` | 876 | ARCHIVE | Phase 4 built (library persists per device, Ruling FR); 0 open rows (AP-8 device pass is the proposal's) |  |
| `ASSET_PACK_TOOLS_PROPOSAL.md` | 1,146 | KEEP | AP-8 folder-import device pass open in OUTSTANDING (Device passes); `asset_library_window.gd` exists |  |
| `ASSISTANT_ACTIONS_PROPOSAL.md` | 405 | KEEP | AC-6 and catalogue rows open in OUTSTANDING (Assistant); `list_actions` exists |  |
| `BORDER_FORMATION_RESEARCH.md` | 272 | ARCHIVE | research for Ruling GL F25; built as Ruling GO; no open row |  |
| `CHRONOS_TIMELINE_DESIGN.md` | 345 | KEEP | timeline-ladder leftovers open in OUTSTANDING (Timeline); `chronos_items` exists |  |
| `CITY_MAP_LOOK_SCOPE.md` | 414 | ARCHIVE | CL-0..CL-11 built (`poi_bridge` exists); 0 CL- ids in OUTSTANDING |  |
| `CLAUDE.md` | 386 | KEEP-LEAN | core file; drop ~230 lines of Contents rows (see section 6) | 130 |
| `COASTAL_SETBACK_RESEARCH.md` | 1,134 | KEEP-LEAN | CS-3 landings open (OUTSTANDING 2b); cut the cited-example survey to the rule and bars | 450 |
| `CODEBASE_INVENTORY.md` | 1,131 | KEEP | R0 inventory the refactor (OUTSTANDING item 6) starts from |  |
| `CODEBASE_REFACTOR_PROPOSAL.md` | 172 | KEEP | OUTSTANDING item 6 (the refactor) is open |  |
| `COLOUR_PAINT_SCOPE.md` | 765 | KEEP | CP-4 on glass open in OUTSTANDING (Device passes); `colour_paint_tool.gd` exists |  |
| `CPU_MULTITHREADING_SCOPE.md` | 650 | ARCHIVE | 3 milestones built (`rayon` in the workspace); 0 open rows |  |
| `CUSTOM_QUICK_BAR_SCOPE.md` | 660 | KEEP-LEAN | CQ-5/CQ-6/CQ-8 device passes open; `quick_bar` exists; cut milestone prose already built | 350 |
| `DCC_CONTROL_INDEX.md` | 1,185 | ARCHIVE | self-described "frozen audit of 2026-08-18, not the state of the shell" |  |
| `DCC_SHELL_SCOPE.md` | 644 | KEEP-LEAN | carries the lifted UI hold and which-canvas-wins ruling; GUI stage rows open; its dated as-built sections are records | 250 |
| `DCC_SHELL_SPEC.md` | 1,094 | KEEP | OUTSTANDING: section 11 (51 stale citations) open; the shell's implementation spec |  |
| `DECISIONS.md` | 1,647 | KEEP-LEAN | core file; see section 4 | 700 |
| `DELTA_GEOMETRY_RESEARCH.md` | 822 | KEEP-LEAN | section 14.6 and 14.8 open in OUTSTANDING (river combs, basin capture); cut the sections already built | 500 |
| `DESIGN_HANDOFF.md` | 333 | KEEP | OUTSTANDING: three-platform conformance check cites it; tokens and frame geometry for the shipped shell |  |
| `DOCS_AUDIT_2026-11-16.md` | 530 | ARCHIVE | dated cut |  |
| `DUPLICATE_WAYS_FINDING_2026-10-18.md` | 102 | ARCHIVE | findings only; cause fixed |  |
| `ECOLOGICAL_ARMY_TERM_SCOPE.md` | 872 | KEEP | OUTSTANDING Military rows cite sections 10.7 and 10.8 |  |
| `ECONOMY_SCOPE.md` | 579 | ARCHIVE | economy aggregation built; 0 open rows |  |
| `EDIFICE_AND_STREAKS_2026-10-18.md` | 369 | ARCHIVE | findings only; answered by Ruling CM/CO |  |
| `EDITING_TOOLS_SCOPE.md` | 1,157 | KEEP-LEAN | ET-C2, ET-D2..D5 open in OUTSTANDING; cut built ET milestones | 600 |
| `EDIT_FROM_CONTEXT_AUDIT.md` | 190 | ARCHIVE | findings-only audit |  |
| `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` | 1,446 | KEEP-LEAN | EF-9 dead-code and EF-9.5 rows open; `ef9_bridge` exists; cut built EF-0..EF-8 prose | 500 |
| `EROSION_GEOLOGICAL_TIME_SCOPE.md` | 208 | ARCHIVE | "partial by its own account"; its missing parts are taken by Ruling BH / `GEOLOGY_FIRST_SCOPE.md` |  |
| `EXPORT_SCOPE.md` | 896 | KEEP | OUTSTANDING Export rows cite it (`EXPORT_URBAN_MIN_BOX_PX` exists) |  |
| `FACTION_HUB_DESIGN.md` | 490 | ARCHIVE | hub built (STATUS); 0 open rows |  |
| `FACTION_SURFACES_INVENTORY.md` | 187 | ARCHIVE | self-described snapshot (2026-10-05) |  |
| `FEATURES.md` | 322 | KEEP | user-facing list of the current app; header says dated cut, so refresh it in the rewrite and take PORT_ONLY_FEATURES into it |  |
| `FH_R2_PLAN.md` | 337 | KEEP | OUTSTANDING: FH-R2 M2 re-measure and S3b/S7 held rows |  |
| `FUNCTIONAL_CONTRACT.md` | 897 | ARCHIVE | legacy-HTML capability ledger tagged per DECISIONS 7d; the port is past it; 0 open rows |  |
| `GENERATION_PARAMETERS.md` | 1,057 | KEEP | every exposed generation parameter and its API; current |  |
| `GENERATION_PIPELINE_ARCHITECTURE_RESEARCH.md` | 1,085 | ARCHIVE | agent research (2026-08-24); its own section 4 says what has since been built |  |
| `GEOLOGY_FIRST_SCOPE.md` | 5,610 | KEEP-LEAN | GF-9 switch-on and GF-8 drafts open (OUTSTANDING); `geology_processes` exists; 5 610 lines is mostly built-milestone history | 1800 |
| `GOVERNMENTS_SCOPE.md` | 596 | ARCHIVE | G1 built (STATUS, Ruling CZ; `civ_default_government` exists); 0 open rows |  |
| `GPU_COMPUTE_PILOT_SCOPE.md` | 214 | ARCHIVE | the pilot is done; superseded by GPU_LAYER_INTEGRATION_SCOPE |  |
| `GPU_LAYER_INTEGRATION_SCOPE.md` | 1,086 | KEEP | OUTSTANDING Performance: `build_water_bodies` on GPU row |  |
| `GPU_STREAM_POWER_SCOPE.md` | 581 | KEEP | SP-G0 open in OUTSTANDING |  |
| `GUI_FEATURE_PARITY_SCOPE.md` | 539 | ARCHIVE | self-described 2026-08-18 audit |  |
| `GUI_GAP_REGISTER.md` | 8,671 | ARCHIVE | self-described "history, not status" (8 671 lines); the device-build recipe it holds must be copied to ANDROID_BUILD_SCOPE first (memory note cartalith_apk_build_and_drop) |  |
| `GUI_PLANS_AUDIT_2026-11-16.md` | 205 | ARCHIVE | dated cut, findings only |  |
| `GUI_SHELL_SCOPE.md` | 546 | ARCHIVE | self-described superseded, "kept for history" |  |
| `HARDWARE_ACCELERATION.md` | 508 | KEEP | OUTSTANDING Performance cites section 18 |  |
| `HETEROGENEOUS_COMPUTE_RESEARCH.md` | 3,148 | ARCHIVE | owner-supplied research, "mostly not yet applicable"; 0 rows |  |
| `HYDROLOGY_CLASSIFICATION_RESEARCH.md` | 512 | ARCHIVE | verbatim import; applied as Rulings Q and T; 0 open rows |  |
| `JOURNEY_PLANNER_SCOPE.md` | 523 | ARCHIVE | jp* planner built; 0 open rows (R8 cites the view, not the scope) |  |
| `JOURNEY_PLANNER_SPEC.md` | 271 | KEEP | UI spec of the shipped planner window |  |
| `JS_SEMANTICS_AUDIT.md` | 1,056 | KEEP | fixed rule: porting reference |  |
| `LAKE_FILL_RESEARCH.md` | 86 | ARCHIVE | research (2026-10-10); lake balance built (`apply_lake_balance`) |  |
| `LANDMARK_GENERATION_RESEARCH.md` | 1,401 | ARCHIVE | owner-supplied verbatim import; the scope absorbs it |  |
| `LANDMARK_GENERATION_SCOPE.md` | 761 | KEEP | OUTSTANDING: Landmark M8/M9 open; `kinds()` still has six `buildable: false` |  |
| `LARGE_ITEM_RULINGS.md` | 4,213 | KEEP-LEAN | core file; see section 3 | 1400 |
| `LINEART_METHODS_RESEARCH_2026-10-18.md` | 378 | ARCHIVE | data-only research; recommendation lives in the proposal |  |
| `LLM_ASSISTANT_SCOPE.md` | 609 | KEEP | LLM-7 and consent rows open in OUTSTANDING; `llm_stream` exists |  |
| `LLM_INTEGRATION_RESEARCH.md` | 226 | ARCHIVE | research that LLM_ASSISTANT_SCOPE absorbed; no status column, no rows |  |
| `LOD_DETAIL_SCOPE.md` | 729 | KEEP | LOD-D4 snow-aspect bar open in OUTSTANDING; `snow_aspect_c` exists |  |
| `LOD_TILING_BASE_SCOPE.md` | 175 | ARCHIVE | base built (`cartalith-spatial`); 0 open rows |  |
| `LOD_TILING_INTEGRATION_SCOPE.md` | 346 | ARCHIVE | tiers built; 0 open rows |  |
| `MAP_CONTEXT_SCOPE.md` | 586 | KEEP | OUTSTANDING: F5 ring slot replacement open; `context_broker` exists |  |
| `MAP_INTERACTION_RESEARCH.md` | 146 | ARCHIVE | research feeding MOBILE_SHELL_PROPOSAL 2.5, answered by Rulings EB/EC |  |
| `MAP_STYLE_RESEARCH.md` | 539 | KEEP | OUTSTANDING: Raisz / mappa-mundi / OS symbology rows (Ruling BI) need a scope from it |  |
| `MARKDOWN_VAULT_INTEGRATION.md` | 1,223 | ARCHIVE | owner-supplied V1 design, scheduled and built via MARKDOWN_VAULT_SCOPE |  |
| `MARKDOWN_VAULT_SCOPE.md` | 667 | ARCHIVE | vault milestones built (`cartalith-vault` crate); open rows cite VAULT_EDITOR_PROPOSAL and STATUS |  |
| `MEDIEVAL_TOWN_GROWTH_RESEARCH.md` | 379 | ARCHIVE | research for a judgement that Ruling FE answered; 0 rows |  |
| `MEMORY_OPTIMIZATION_SCOPE.md` | 1,255 | KEEP-LEAN | OUTSTANDING: suitability plateau row open; cut the measured-pass history | 450 |
| `MILITARY_MANPOWER_SCOPE.md` | 1,401 | KEEP-LEAN | owner's verbatim spec of the shipped model; OUTSTANDING Military rows DL Q2/Q8 depend on it; cut the build log | 700 |
| `MISTAKES.md` | 855 | KEEP-LEAN | core file; see section 5 | 500 |
| `MISTAKES_CANDIDATES_2026-10-26.md` | 205 | ARCHIVE | header: merged into MISTAKES.md 2026-11-11, "kept for history"; delete the OUTSTANDING Test-hygiene line |  |
| `MOBILE_SHELL_MS1_SPEC.md` | 721 | KEEP | MS-1 B7/B9/B10 device rows open |  |
| `MOBILE_SHELL_PROPOSAL.md` | 579 | KEEP | MS-10 and MS-1 device passes open; design of the shipped phone/tablet shells |  |
| `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` | 664 | ARCHIVE | findings only; answered by Rulings CI/CU |  |
| `MVP_SCOPE.md` | 107 | ARCHIVE | Phase 1 boundary; complete |  |
| `NEW_WORLD_PREVIEW_PROPOSAL.md` | 724 | ARCHIVE | built under Ruling CE; 0 NWP- ids in OUTSTANDING |  |
| `OUTSTANDING_AUDIT_2026-10-11.md` | 251 | ARCHIVE | dated cut |  |
| `OUTSTANDING_AUDIT_2026-11-12_A.md` | 514 | ARCHIVE | dated cut |  |
| `OUTSTANDING_AUDIT_2026-11-12_B.md` | 178 | ARCHIVE | dated cut |  |
| `OUTSTANDING_AUDIT_2026-11-12_C.md` | 143 | ARCHIVE | dated cut |  |
| `OUTSTANDING_WORK.md` | 196 | KEEP | core file (199 lines, already lean) |  |
| `OUTSTANDING_WORK_ARCHIVE_2026-11-22.md` | 5,719 | ARCHIVE | already a frozen archive (5 717 lines); `git mv` it, nothing else changes |  |
| `OWNER_FINDINGS_2026-11-21.md` | 232 | ARCHIVE | owner bug list of 2026-11-21, answered by Rulings GI/GL; 0 mentions in OUTSTANDING |  |
| `PARALLEL_STREETS_SCOPE.md` | 1,870 | ARCHIVE | PS-0..PS-7 resolved (STATUS: PS-7 built, `urban_parallel_streets` on, no UI; Ruling HW/IB); 0 open rows in OUTSTANDING; if the owner wants the 1 870-line scope kept, KEEP-LEAN to ~500 |  |
| `PARITY_AUDIT.md` | 1,460 | ARCHIVE | three dated passes, findings only |  |
| `PARITY_TESTING.md` | 164 | KEEP | fixed rule: porting reference |  |
| `PC_SHELL_PROPOSAL.md` | 871 | ARCHIVE | PC-1..PC-11 built (STATUS; `command_index` exists); 0 PC- ids open |  |
| `PERFORMANCE_BENCHMARKS.md` | 1,457 | KEEP-LEAN | OUTSTANDING cites 12.6 and 13; cut superseded measurement tables | 800 |
| `PHASE2_SCOPE.md` | 1,014 | ARCHIVE | 21 milestones built; 0 open rows |  |
| `PIN_PALETTE_SCOPE.md` | 62 | ARCHIVE | PP-1..PP-7 built (Rulings FD, FP; `PinMarker`); 0 PP- ids open |  |
| `PLANNER_AUDIT_2026-10-11.md` | 237 | ARCHIVE | read-only dated audit |  |
| `POPOUT_WINDOWS_SCOPE.md` | 250 | KEEP | OUTSTANDING Device passes cites sections 12 and 14 |  |
| `PORT_ONLY_FEATURES.md` | 113 | MERGE | into FEATURES.md (a list of what the current app has that the legacy did not; 113 lines) |  |
| `PROVENANCE.md` | 140 | KEEP | porting reference (sources and formats); drop its pointers to archived docs/ research per section 8 |  |
| `RAG_KNOWLEDGE_BASE_RESEARCH.md` | 312 | KEEP | RK-8..RK-11 open in OUTSTANDING |  |
| `RC_ENGINE_CHANGES.md` | 2,737 | KEEP | fixed rule: porting reference |  |
| `README.md` | 203 | KEEP | core file; trim the contents/reading-order tail once archive/ exists |  |
| `REFERENCES.md` | 88 | KEEP | external libraries; current |  |
| `REFERENCE_DRIFT_v2.10_to_v2.11.md` | 313 | KEEP | needed to resolve every scope line range into the frozen v2.10 (CLAUDE.md constraint) |  |
| `REFERENCE_MAP_RECONSTRUCTION_RESEARCH.md` | 616 | ARCHIVE | not a scope; RM- unbuilt (`reference_map_load` absent), 0 rows |  |
| `RELIGION_DIFFUSION_SCOPE.md` | 671 | ARCHIVE | owner-supplied model built (`diffusion` exists); 0 open rows |  |
| `RELIGION_GOVERNMENT_EXPANSION_RESEARCH.md` | 226 | ARCHIVE | verbatim import; FH_R2_PLAN carries its open parts |  |
| `RENDER_TARGET_GAP_ASSESSMENT_2026-10-17.md` | 269 | KEEP | OUTSTANDING: render-target gap list open (its own cites) |  |
| `RIVERS_IN_MAP_SCOPE.md` | 296 | ARCHIVE | RIM-1..RIM-7 built (Ruling BU); 0 RIM- ids |  |
| `RIVER_GATE_MEASUREMENTS.md` | 625 | ARCHIVE | data-only, answered by Ruling CF |  |
| `RIVER_REALISM_SCOPE.md` | 793 | KEEP | OUTSTANDING: RR milestones not yet built; `channel_disc` exists |  |
| `RIVER_ZOOM_VISIBILITY_RESEARCH.md` | 848 | ARCHIVE | research answered by Ruling EN (built) |  |
| `ROADMAP.md` | 319 | KEEP-LEAN | phases 0-6 mostly done; keep render-target section and the open phases | 120 |
| `SAVEFILE_COMPAT.md` | 3,970 | KEEP | fixed rule: porting reference (3 970 lines; trimming is a later owner call) |  |
| `SCREENS_NEEDED.md` | 67 | ARCHIVE | briefs for surfaces now designed and built |  |
| `SCULPT_FUNCTION_CHART.md` | 258 | ARCHIVE | 2026-08 chart of the HTML panel vs port |  |
| `SCULPT_LIVE_SCOPE.md` | 376 | ARCHIVE | L1-L3 built; 0 open rows |  |
| `SESSION_HANDOFF.md` | 353 | KEEP | core file |  |
| `SKILLS.md` | 174 | KEEP | which skills ship; current |  |
| `SMALL_LLM_ADDON_RESEARCH.md` | 387 | KEEP | Ruling ID (2026-11-28) reopened it; SL-0 go/no-go is open |  |
| `STORY_MENUS_PROPOSAL.md` | 368 | KEEP | OUTSTANDING Held: section 8 later rows |  |
| `STORY_PLANNING_SCOPE.md` | 216 | ARCHIVE | settlement timelines and overlay built; 0 open rows |  |
| `STRANDED_TOOLS.md` | 136 | ARCHIVE | self-described closed 2026-08-19, history only |  |
| `STYLO2_PEN_PROPOSAL.md` | 505 | KEEP | SP-0, SP-2..SP-7 open in OUTSTANDING; pen plugin exists |  |
| `STYLUS_HAPTICS_RESEARCH.md` | 1,685 | KEEP-LEAN | SH- rows open or held; cut the AI-source commentary and the closed device questions | 600 |
| `TABLET_UI_SPEC.md` | 712 | KEEP | Ruling HO (tablet worlds grid) open; tablet GUI target |  |
| `TERRAIN_APPEARANCE_RESEARCH.md` | 1,159 | ARCHIVE | owner-supplied verbatim import; source of a built scope |  |
| `TERRAIN_APPEARANCE_SCOPE.md` | 883 | ARCHIVE | Phase 3 fidelity milestones built; open snow row lives in LOD_DETAIL_SCOPE |  |
| `TERRAIN_ARCHITECTURE_RESEARCH.md` | 2,331 | ARCHIVE | owner-supplied, "mostly Phase-3-or-later"; 0 rows |  |
| `TERRAIN_COMPUTE_METHODS_RESEARCH.md` | 200 | KEEP | sources for WORLD_SCALE_TERRAIN_PLAN (OUTSTANDING item 7) |  |
| `TERRAIN_STREAK_SPIKE_2026-10-18.md` | 359 | ARCHIVE | data-only spike, answered by Ruling CM |  |
| `TIMELINE_SCOPE.md` | 437 | ARCHIVE | timeline/collapse built; open rows cite CHRONOS_TIMELINE_DESIGN |  |
| `TOOLCHAIN.md` | 175 | KEEP | setup; current |  |
| `TOOLING_PLAN.md` | 363 | ARCHIVE | built under Ruling GP (`cartalith_trace` exists); 0 open rows |  |
| `TOWN_GENERATOR_JUDGEMENT.md` | 225 | ARCHIVE | owner questions answered by Ruling FE; changes built |  |
| `TOWN_LAYOUT_SAVE_SCOPE.md` | 477 | KEEP | OUTSTANDING: TL-5 device leg open |  |
| `TRAVEL_LIBRARY_SPEC.md` | 266 | KEEP | UI spec of a shipped window (GUI target) |  |
| `UI_SHELL_DESIGN.md` | 139 | KEEP | the DCC shell rule set; cited by every GUI spec |  |
| `UNIFIED_TOOL_PLAN.md` | 1,543 | ARCHIVE | tool milestones A-F built (`tool_strip.gd`); 0 open rows; name collides with docs/UNIFIED_TOOL_PLAN.md |  |
| `UNWIRED_FUNCTIONS.md` | 301 | ARCHIVE | self-described dated cut |  |
| `URBAN_MORPHOLOGY_SCOPE.md` | 1,966 | KEEP-LEAN | urban rows open in OUTSTANDING (Towns); milestones 1-17 closed; cut their history | 700 |
| `VAULT_EDITOR_PROPOSAL.md` | 413 | KEEP | VE-0/4/7/8 open in OUTSTANDING |  |
| `VISION.md` | 296 | KEEP | the owner's target render and gap assessment; the render-target gap list is open |  |
| `VOLCANO_APPEARANCE_NOTE_2026-10-19.md` | 20 | ARCHIVE | 20-line owner note; answered by research and Ruling CW |  |
| `VOLCANO_APPEARANCE_RESEARCH.md` | 689 | KEEP | OUTSTANDING Volcano leftovers cite it |  |
| `WORLD_EMBOSS_FINDINGS_2026-11-15.md` | 276 | KEEP | bars B1-B8 behind Ruling FG's open B1/B4/B5 |  |
| `WORLD_SCALE_CHATGPT_REVIEW_2026-11-22.md` | 592 | MERGE | into WORLD_SCALE_TERRAIN_PLAN.md (it proposes unapplied edits to that plan; Ruling GV folded them) |  |
| `WORLD_SCALE_TERRAIN_PLAN.md` | 324 | KEEP | OUTSTANDING item 7 (parked, not dropped) |  |
| `ZOOM_REFINEMENT_SCOPE.md` | 654 | KEEP | OUTSTANDING Blocked: ZR-1 awaits the owner's close-or-scope decision |  |

### 3c. `cartalith-native/docs/`

| File | Lines | Verdict | Evidence | After |
|---|---:|---|---|---:|
| `STATUS.md` | 10,739 | KEEP-LEAN | core file; see section 2 | 1200 |
| `CHANGELOG.md` | 29,582 | ARCHIVE | retired 2026-08-31 and frozen; CLAUDE.md says trust nothing in it |  |
| `3D_TERRAIN_RENDER_RESEARCH.md` | 1,708 | KEEP-LEAN | 3D-4..3D-8 open; cut research already folded into the scope | 700 |

### 3d. The source project's `docs/` tree (HTML era)

| Group | Files | Lines | Verdict |
|---|---:|---:|---|
| `docs/*.md` (plans, `HANDOFF.md` 3 695 lines, session logs, `README.md`) | 17 | 5,828 | ARCHIVE |
| `docs/research/*.md` not cited as engine rationale | 23 | 4,842 | ARCHIVE |
| `docs/research/` notes cited by `PROVENANCE.md` or a kept scope as the reason a rule exists | 15 | 1,861 | OWNER (default ARCHIVE) |
| `docs/research/lod extra info.md` | 1 | 1,950 | KEEP (relocate) |

The OWNER notes: `collapse-timeline-dynamics.md`, `engine-optimization.md`, `gravity-influence.md`, `multiscale-rivers.md`, `natural-rivers.md`, `physical-model-tails.md`, `pipeline-order-audit.md`, `political-fragmentation.md`, `river-overhaul.md`, `scale-invariant-terrain.md`, `settlement-emergence.md`, `settlement-resources.md`, `solar-energy-budget.md`, `system-coupling-audit.md`, `weather-model-v2.md`. They are HTML-era derivations behind rules the Rust port reproduces. The question is whether `PROVENANCE.md`'s pointer to them counts as research for the current Godot version. Outside `docs/` they are named only by PROVENANCE, TIMELINE_SCOPE, ECONOMY_SCOPE, PHASE2_SCOPE and a handful of Rust comments.

## 4b. Links that break and how to fix them

`git grep -l -F` of each ARCHIVE and OWNER file name across tracked files. **Kept docs**: Markdown that stays and names it. **Code**: `.rs`/`.gd` files naming it in comments (comment-only; nothing loads them). **Other**: JSON, Python, shell, design and evidence files. References from files that move too are not counted.

| Moving file | Kept docs that name it | Code | Other |
|---|---|---:|---:|
| `ALIGNMENT_AUDIT.md` | `CLAUDE.md`, `LANDMARK_GENERATION_SCOPE.md`, `OUTSTANDING_WORK.md`, `SAVEFILE_COMPAT.md`, `STATUS.md` | 9 | 0 |
| `ANNOTATION_AUDIT.md` | `CLAUDE.md`, `STATUS.md` | 0 | 0 |
| `ANNOTATION_REVIEW_2026-10-12.md` | `CLAUDE.md`, `STATUS.md` | 0 | 0 |
| `ASSET_LIBRARY_SCOPE.md` | `ASSET_PACK_TOOLS_PROPOSAL.md`, `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `DCC_SHELL_SCOPE.md`, `README.md`, `REFERENCE_DRIFT_v2.10_to_v2.11.md` +3 | 14 | 1 |
| `BORDER_FORMATION_RESEARCH.md` | `CLAUDE.md`, `DECISIONS.md`, `LARGE_ITEM_RULINGS.md`, `STATUS.md` | 3 | 1 |
| `CITY_MAP_LOOK_SCOPE.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `GENERATION_PARAMETERS.md`, `LARGE_ITEM_RULINGS.md`, `STATUS.md` | 25 | 0 |
| `CPU_MULTITHREADING_SCOPE.md` | `ARCHITECTURE.md`, `CLAUDE.md`, `GPU_LAYER_INTEGRATION_SCOPE.md`, `GPU_STREAM_POWER_SCOPE.md`, `HARDWARE_ACCELERATION.md`, `LANDMARK_GENERATION_SCOPE.md` +3 | 18 | 1 |
| `DCC_CONTROL_INDEX.md` | `CLAUDE.md`, `DCC_SHELL_SCOPE.md`, `DESIGN_HANDOFF.md`, `GEOLOGY_FIRST_SCOPE.md`, `LLM_ASSISTANT_SCOPE.md`, `ROADMAP.md` +1 | 4 | 2 |
| `DOCS_AUDIT_2026-11-16.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `LARGE_ITEM_RULINGS.md` | 0 | 0 |
| `DUPLICATE_WAYS_FINDING_2026-10-18.md` | `CLAUDE.md`, `STATUS.md` | 7 | 0 |
| `ECONOMY_SCOPE.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `MEMORY_OPTIMIZATION_SCOPE.md`, `README.md`, `ROADMAP.md`, `STATUS.md` | 17 | 2 |
| `EDIFICE_AND_STREAKS_2026-10-18.md` | `CLAUDE.md`, `DECISIONS.md`, `GENERATION_PARAMETERS.md`, `LARGE_ITEM_RULINGS.md`, `ROADMAP.md`, `STATUS.md` | 9 | 0 |
| `EDIT_FROM_CONTEXT_AUDIT.md` | `CLAUDE.md`, `LARGE_ITEM_RULINGS.md`, `STATUS.md` | 6 | 0 |
| `EROSION_GEOLOGICAL_TIME_SCOPE.md` | `CLAUDE.md`, `GEOLOGY_FIRST_SCOPE.md`, `GPU_STREAM_POWER_SCOPE.md`, `LARGE_ITEM_RULINGS.md`, `README.md`, `STATUS.md` | 1 | 0 |
| `FACTION_HUB_DESIGN.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `FH_R2_PLAN.md`, `SAVEFILE_COMPAT.md`, `STATUS.md` | 19 | 0 |
| `FACTION_SURFACES_INVENTORY.md` | `CLAUDE.md` | 1 | 0 |
| `FUNCTIONAL_CONTRACT.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `GENERATION_PARAMETERS.md`, `LARGE_ITEM_RULINGS.md`, `README.md`, `REFERENCE_DRIFT_v2.10_to_v2.11.md` +2 | 7 | 1 |
| `GENERATION_PIPELINE_ARCHITECTURE_RESEARCH.md` | `CLAUDE.md`, `DECISIONS.md`, `PERFORMANCE_BENCHMARKS.md` | 2 | 0 |
| `GOVERNMENTS_SCOPE.md` | `CLAUDE.md`, `ECOLOGICAL_ARMY_TERM_SCOPE.md`, `LARGE_ITEM_RULINGS.md`, `SAVEFILE_COMPAT.md`, `STATUS.md` | 10 | 0 |
| `GPU_COMPUTE_PILOT_SCOPE.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `DECISIONS.md`, `GPU_LAYER_INTEGRATION_SCOPE.md`, `HARDWARE_ACCELERATION.md`, `README.md` +1 | 3 | 2 |
| `GUI_FEATURE_PARITY_SCOPE.md` | `CLAUDE.md`, `DCC_SHELL_SCOPE.md`, `GENERATION_PARAMETERS.md`, `README.md`, `STATUS.md` | 3 | 0 |
| `GUI_GAP_REGISTER.md` | `3D_VIEWPORT_SCOPE.md`, `ANDROID_BUILD_SCOPE.md`, `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `CUSTOM_QUICK_BAR_SCOPE.md`, `DCC_SHELL_SCOPE.md` +22 | 113 | 16 |
| `GUI_PLANS_AUDIT_2026-11-16.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `STATUS.md` | 3 | 0 |
| `GUI_SHELL_SCOPE.md` | `CLAUDE.md`, `DCC_SHELL_SCOPE.md`, `README.md`, `VISION.md`, `STATUS.md` | 0 | 2 |
| `HETEROGENEOUS_COMPUTE_RESEARCH.md` | `CLAUDE.md`, `GPU_LAYER_INTEGRATION_SCOPE.md`, `HARDWARE_ACCELERATION.md`, `README.md` | 0 | 1 |
| `HYDROLOGY_CLASSIFICATION_RESEARCH.md` | `CLAUDE.md`, `FH_R2_PLAN.md`, `LARGE_ITEM_RULINGS.md` | 3 | 0 |
| `JOURNEY_PLANNER_SCOPE.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `DCC_SHELL_SCOPE.md`, `JOURNEY_PLANNER_SPEC.md`, `README.md`, `ROADMAP.md` +3 | 4 | 0 |
| `LAKE_FILL_RESEARCH.md` | `CLAUDE.md`, `DECISIONS.md`, `LARGE_ITEM_RULINGS.md`, `RIVER_REALISM_SCOPE.md`, `ZOOM_REFINEMENT_SCOPE.md`, `STATUS.md` | 4 | 0 |
| `LANDMARK_GENERATION_RESEARCH.md` | `CLAUDE.md`, `FH_R2_PLAN.md`, `LANDMARK_GENERATION_SCOPE.md`, `README.md`, `ROADMAP.md`, `STATUS.md` | 8 | 1 |
| `LINEART_METHODS_RESEARCH_2026-10-18.md` | `ASSET_PACK_TOOLS_PROPOSAL.md`, `CLAUDE.md`, `LARGE_ITEM_RULINGS.md`, `STATUS.md` | 5 | 0 |
| `LLM_INTEGRATION_RESEARCH.md` | `CLAUDE.md`, `LARGE_ITEM_RULINGS.md`, `LLM_ASSISTANT_SCOPE.md`, `RAG_KNOWLEDGE_BASE_RESEARCH.md`, `SMALL_LLM_ADDON_RESEARCH.md`, `STATUS.md` | 1 | 0 |
| `LOD_TILING_BASE_SCOPE.md` | `CLAUDE.md`, `DCC_SHELL_SCOPE.md`, `LOD_DETAIL_SCOPE.md`, `README.md`, `ROADMAP.md`, `WORLD_SCALE_TERRAIN_PLAN.md` +2 | 2 | 2 |
| `LOD_TILING_INTEGRATION_SCOPE.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md`, `LOD_DETAIL_SCOPE.md`, `PERFORMANCE_BENCHMARKS.md`, `README.md` +2 | 8 | 0 |
| `MAP_INTERACTION_RESEARCH.md` | `CLAUDE.md`, `LARGE_ITEM_RULINGS.md`, `MOBILE_SHELL_PROPOSAL.md`, `STYLO2_PEN_PROPOSAL.md`, `STYLUS_HAPTICS_RESEARCH.md`, `STATUS.md` | 2 | 5 |
| `MARKDOWN_VAULT_INTEGRATION.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `RAG_KNOWLEDGE_BASE_RESEARCH.md`, `README.md`, `ROADMAP.md` | 13 | 2 |
| `MARKDOWN_VAULT_SCOPE.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `LANDMARK_GENERATION_SCOPE.md`, `LLM_ASSISTANT_SCOPE.md`, `RAG_KNOWLEDGE_BASE_RESEARCH.md`, `README.md` +3 | 21 | 2 |
| `MEDIEVAL_TOWN_GROWTH_RESEARCH.md` | `CLAUDE.md`, `GENERATION_PARAMETERS.md`, `LARGE_ITEM_RULINGS.md` | 4 | 2 |
| `MISTAKES_CANDIDATES_2026-10-26.md` | `CLAUDE.md`, `MISTAKES.md`, `OUTSTANDING_WORK.md`, `SESSION_HANDOFF.md`, `STATUS.md` | 0 | 0 |
| `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` | `CLAUDE.md`, `DECISIONS.md`, `GENERATION_PARAMETERS.md`, `LARGE_ITEM_RULINGS.md`, `LOD_DETAIL_SCOPE.md`, `ROADMAP.md` +3 | 6 | 1 |
| `MVP_SCOPE.md` | `SKILL.md`, `SKILL.md`, `ARCHITECTURE.md`, `CLAUDE.md`, `DCC_SHELL_SCOPE.md`, `HARDWARE_ACCELERATION.md` +9 | 13 | 0 |
| `NEW_WORLD_PREVIEW_PROPOSAL.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `LARGE_ITEM_RULINGS.md` | 6 | 1 |
| `OUTSTANDING_AUDIT_2026-10-11.md` | `CLAUDE.md` | 0 | 0 |
| `OUTSTANDING_AUDIT_2026-11-12_A.md` | `CLAUDE.md` | 0 | 0 |
| `OUTSTANDING_AUDIT_2026-11-12_B.md` | `CLAUDE.md` | 0 | 0 |
| `OUTSTANDING_AUDIT_2026-11-12_C.md` | `CLAUDE.md`, `STATUS.md` | 0 | 0 |
| `OUTSTANDING_WORK_ARCHIVE_2026-11-22.md` | `CLAUDE.md`, `OUTSTANDING_WORK.md` | 0 | 0 |
| `OWNER_FINDINGS_2026-11-21.md` | `STATUS.md` | 1 | 0 |
| `PARALLEL_STREETS_SCOPE.md` | `CLAUDE.md`, `DECISIONS.md`, `GENERATION_PARAMETERS.md`, `LARGE_ITEM_RULINGS.md`, `STATUS.md` | 16 | 36 |
| `PARITY_AUDIT.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `DECISIONS.md`, `URBAN_MORPHOLOGY_SCOPE.md`, `STATUS.md` | 45 | 1 |
| `PC_SHELL_PROPOSAL.md` | `ASSISTANT_ACTIONS_PROPOSAL.md`, `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `LARGE_ITEM_RULINGS.md`, `MOBILE_SHELL_MS1_SPEC.md`, `MOBILE_SHELL_PROPOSAL.md` +5 | 72 | 24 |
| `PHASE2_SCOPE.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `DECISIONS.md`, `README.md`, `REFERENCE_DRIFT_v2.10_to_v2.11.md`, `ROADMAP.md` +1 | 18 | 3 |
| `PIN_PALETTE_SCOPE.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `LARGE_ITEM_RULINGS.md`, `SAVEFILE_COMPAT.md`, `STATUS.md` | 11 | 3 |
| `PLANNER_AUDIT_2026-10-11.md` | `CLAUDE.md`, `LARGE_ITEM_RULINGS.md` | 9 | 0 |
| `REFERENCE_MAP_RECONSTRUCTION_RESEARCH.md` | `CLAUDE.md`, `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md`, `LARGE_ITEM_RULINGS.md`, `README.md`, `ROADMAP.md`, `STATUS.md` | 0 | 0 |
| `RELIGION_DIFFUSION_SCOPE.md` | `CLAUDE.md`, `FH_R2_PLAN.md`, `README.md`, `STATUS.md` | 9 | 1 |
| `RELIGION_GOVERNMENT_EXPANSION_RESEARCH.md` | `CLAUDE.md`, `FH_R2_PLAN.md`, `STATUS.md` | 4 | 0 |
| `RIVERS_IN_MAP_SCOPE.md` | `3D_VIEWPORT_SCOPE.md`, `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `LARGE_ITEM_RULINGS.md`, `LOD_DETAIL_SCOPE.md`, `MAP_STYLE_RESEARCH.md` +3 | 5 | 0 |
| `RIVER_GATE_MEASUREMENTS.md` | `CLAUDE.md`, `DECISIONS.md`, `LARGE_ITEM_RULINGS.md`, `STATUS.md` | 3 | 0 |
| `RIVER_ZOOM_VISIBILITY_RESEARCH.md` | `CLAUDE.md`, `LARGE_ITEM_RULINGS.md`, `RIVER_REALISM_SCOPE.md`, `STATUS.md` | 2 | 0 |
| `SCREENS_NEEDED.md` | `CLAUDE.md`, `LLM_ASSISTANT_SCOPE.md` | 0 | 1 |
| `SCULPT_FUNCTION_CHART.md` | `CLAUDE.md`, `DCC_SHELL_SPEC.md`, `EDITING_TOOLS_SCOPE.md`, `LLM_ASSISTANT_SCOPE.md`, `MAP_CONTEXT_SCOPE.md`, `STATUS.md` | 3 | 0 |
| `SCULPT_LIVE_SCOPE.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `EDITING_TOOLS_SCOPE.md`, `README.md`, `STATUS.md` | 6 | 1 |
| `STORY_PLANNING_SCOPE.md` | `CHRONOS_TIMELINE_DESIGN.md`, `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `LANDMARK_GENERATION_SCOPE.md`, `LARGE_ITEM_RULINGS.md`, `MILITARY_MANPOWER_SCOPE.md` +4 | 31 | 1 |
| `STRANDED_TOOLS.md` | `CLAUDE.md`, `DCC_SHELL_SCOPE.md`, `DCC_SHELL_SPEC.md`, `STATUS.md` | 7 | 1 |
| `TERRAIN_APPEARANCE_RESEARCH.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `DCC_SHELL_SPEC.md`, `README.md`, `VISION.md`, `3D_TERRAIN_RENDER_RESEARCH.md` | 4 | 0 |
| `TERRAIN_APPEARANCE_SCOPE.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `GENERATION_PARAMETERS.md`, `GPU_LAYER_INTEGRATION_SCOPE.md`, `LARGE_ITEM_RULINGS.md`, `LOD_DETAIL_SCOPE.md` +6 | 6 | 1 |
| `TERRAIN_ARCHITECTURE_RESEARCH.md` | `3D_VIEWPORT_SCOPE.md`, `CLAUDE.md`, `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md`, `HARDWARE_ACCELERATION.md`, `README.md`, `3D_TERRAIN_RENDER_RESEARCH.md` | 2 | 0 |
| `TERRAIN_STREAK_SPIKE_2026-10-18.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `DECISIONS.md`, `GENERATION_PARAMETERS.md`, `LARGE_ITEM_RULINGS.md`, `ROADMAP.md` +1 | 6 | 0 |
| `TIMELINE_SCOPE.md` | `CHRONOS_TIMELINE_DESIGN.md`, `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `DECISIONS.md`, `LARGE_ITEM_RULINGS.md`, `README.md` +1 | 18 | 0 |
| `TOOLING_PLAN.md` | `SKILL.md`, `ARCHITECTURE.md`, `CLAUDE.md`, `LARGE_ITEM_RULINGS.md`, `LLM_ASSISTANT_SCOPE.md`, `SMALL_LLM_ADDON_RESEARCH.md` +2 | 21 | 5 |
| `TOWN_GENERATOR_JUDGEMENT.md` | `CLAUDE.md`, `DECISIONS.md`, `GENERATION_PARAMETERS.md`, `LARGE_ITEM_RULINGS.md`, `RIVER_REALISM_SCOPE.md`, `STATUS.md` | 13 | 12 |
| `UNIFIED_TOOL_PLAN.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `DCC_SHELL_SCOPE.md`, `DCC_SHELL_SPEC.md`, `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md`, `LARGE_ITEM_RULINGS.md` +5 | 59 | 4 |
| `UNWIRED_FUNCTIONS.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `DECISIONS.md`, `DESIGN_HANDOFF.md`, `LARGE_ITEM_RULINGS.md`, `SESSION_HANDOFF.md` +1 | 23 | 0 |
| `VOLCANO_APPEARANCE_NOTE_2026-10-19.md` | `CLAUDE.md`, `ROADMAP.md`, `SESSION_HANDOFF.md`, `VOLCANO_APPEARANCE_RESEARCH.md`, `STATUS.md` | 0 | 0 |
| `cartalith-native/docs/CHANGELOG.md` | `SKILL.md`, `ARCHITECTURE.md`, `CLAUDE.md`, `DCC_SHELL_SCOPE.md`, `GPU_LAYER_INTEGRATION_SCOPE.md`, `MEMORY_OPTIMIZATION_SCOPE.md` +8 | 21 | 4 |
| `docs/AFFORDANCE_FIELD_PLAN.md` | none | 0 | 7 |
| `docs/ASSET_PACK_FORMAT.md` | none | 1 | 8 |
| `docs/ASSET_PACK_INTEGRATION.md` | none | 0 | 0 |
| `docs/ATLAS_ARCHITECTURE.md` | `UI_SHELL_DESIGN.md` | 0 | 7 |
| `docs/BIOME_AND_VISUALS_PLAN.md` | `PROVENANCE.md`, `UI_SHELL_DESIGN.md` | 1 | 7 |
| `docs/DEEP_MERGE_PLAN.md` | none | 0 | 0 |
| `docs/GENERATOR_PARAMETERS.md` | `DCC_SHELL_SPEC.md`, `GENERATION_PARAMETERS.md`, `UI_SHELL_DESIGN.md` | 0 | 0 |
| `docs/HANDOFF.md` | `CLAUDE.md`, `CODEBASE_REFACTOR_PROPOSAL.md`, `CUSTOM_QUICK_BAR_SCOPE.md`, `FH_R2_PLAN.md`, `LARGE_ITEM_RULINGS.md`, `LLM_ASSISTANT_SCOPE.md` +4 | 10 | 9 |
| `docs/LOD_PYRAMID_PLAN.md` | none | 0 | 7 |
| `docs/README.md` | `ANDROID_BUILD_SCOPE.md`, `ANDROID_UI_SPEC.md`, `CLAUDE.md`, `COASTAL_SETBACK_RESEARCH.md`, `CODEBASE_REFACTOR_PROPOSAL.md`, `DCC_SHELL_SPEC.md` +9 | 12 | 23 |
| `docs/ROADMAP.md` | `SKILL.md`, `SKILL.md`, `ARCHITECTURE.md`, `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `DCC_SHELL_SPEC.md` +10 | 6 | 0 |
| `docs/SCULPT_EDITOR_INTEGRATION_PLAN.md` | `UI_SHELL_DESIGN.md` | 0 | 8 |
| `docs/SESSION_LOG_2026-06-10.md` | none | 0 | 0 |
| `docs/SESSION_LOG_2026-06-11.md` | none | 0 | 0 |
| `docs/UNIFIED_TOOL_PLAN.md` | `CLAUDE.md`, `CODEBASE_INVENTORY.md`, `DCC_SHELL_SCOPE.md`, `DCC_SHELL_SPEC.md`, `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md`, `LARGE_ITEM_RULINGS.md` +5 | 59 | 4 |
| `docs/WORLD_CENTRIC_ARCHITECTURE.md` | none | 0 | 0 |
| `docs/WORLD_REGIONAL_TILING_PLAN.md` | none | 0 | 7 |
| `docs/research/agricultural-productivity.md` | none | 0 | 7 |
| `docs/research/asset-candidates.md` | none | 0 | 0 |
| `docs/research/azgaar-comparative-analysis.md` | none | 0 | 0 |
| `docs/research/better-terrain.md` | none | 0 | 0 |
| `docs/research/collapse-timeline-dynamics.md` | none | 1 | 8 |
| `docs/research/compute-offload-audit.md` | none | 0 | 0 |
| `docs/research/engine-optimization.md` | `PROVENANCE.md` | 0 | 7 |
| `docs/research/food-logistics.md` | none | 0 | 7 |
| `docs/research/gravity-influence.md` | `PROVENANCE.md` | 1 | 7 |
| `docs/research/map-painting-ux.md` | none | 0 | 0 |
| `docs/research/multiscale-detail-editing.md` | none | 0 | 0 |
| `docs/research/multiscale-rivers.md` | `PROVENANCE.md` | 0 | 7 |
| `docs/research/natural-rivers.md` | `PROVENANCE.md` | 0 | 7 |
| `docs/research/performance-audit-gen1.md` | none | 0 | 0 |
| `docs/research/physical-model-tails.md` | `PROVENANCE.md` | 0 | 0 |
| `docs/research/pipeline-order-audit.md` | `PROVENANCE.md` | 0 | 7 |
| `docs/research/political-fragmentation.md` | `DECISIONS.md` | 0 | 7 |
| `docs/research/river-lod-brief.md` | none | 0 | 7 |
| `docs/research/river-overhaul.md` | `PROVENANCE.md` | 0 | 7 |
| `docs/research/routing-audit.md` | none | 0 | 7 |
| `docs/research/rust-wasm-lod-brief.md` | none | 0 | 0 |
| `docs/research/save-export-architecture-audit.md` | none | 0 | 8 |
| `docs/research/scale-invariant-terrain.md` | `DECISIONS.md`, `PROVENANCE.md` | 2 | 7 |
| `docs/research/sdf-control-fields.md` | none | 0 | 7 |
| `docs/research/settlement-density.md` | none | 0 | 8 |
| `docs/research/settlement-emergence.md` | none | 0 | 8 |
| `docs/research/settlement-generation-audit.md` | `FH_R2_PLAN.md` | 0 | 7 |
| `docs/research/settlement-resources.md` | none | 1 | 7 |
| `docs/research/solar-energy-budget.md` | `PROVENANCE.md` | 0 | 7 |
| `docs/research/system-coupling-audit.md` | `PROVENANCE.md` | 1 | 7 |
| `docs/research/tectonic-feature-graph.md` | none | 1 | 7 |
| `docs/research/terrain-rendering-enhancement.md` | none | 0 | 7 |
| `docs/research/travel-speeds.md` | none | 1 | 7 |
| `docs/research/ui-unified-tool.md` | none | 0 | 0 |
| `docs/research/ui-ux-upgrade.md` | none | 0 | 0 |
| `docs/research/water-access-travel.md` | none | 0 | 7 |
| `docs/research/weather-model-v2.md` | `PROVENANCE.md` | 0 | 7 |
| `docs/research/wildlife-layer.md` | none | 0 | 7 |

Totals: 510 (kept doc, moved file) pairs and 886 (code file, moved file) pairs.

**Fixes.**

1. **Do not rewrite the code comments.** Add `archive/README.md`, one table of old path, new path, one line why, plus a sentence in `CLAUDE.md`: *a name that is not at the root is in `archive/`; `git log --follow` finds it*. `git mv` keeps history.
2. **Kept Markdown files**: change each hit to `archive/<name>` or, where the sentence says "built, see X", to "built; history in `archive/X`". Biggest sets: `CLAUDE.md` (the Contents table is removed whole), `OUTSTANDING_WORK.md`, `README.md`, `SESSION_HANDOFF.md`, `MISTAKES.md`, `DECISIONS.md`, `ROADMAP.md`, `STATUS.md` (the lean rewrite removes most), `SKILLS.md`, `PROVENANCE.md`. Read every hit; do not sed blindly.
3. **Open OUTSTANDING rows that cite a file being archived** need the file kept or the row to carry its own symbol. Found: `ALIGNMENT_AUDIT.md` (the row already lists the gaps; drop the citation), `MISTAKES_CANDIDATES_2026-10-26.md` (delete the row). Check the rest with `grep -o '[A-Z_0-9]*\.md' OUTSTANDING_WORK.md | sort -u` against section 3b.
4. **File reads by code**: none of the moved files is read by code. The only documentation files code reads are under `cartalith-native/docs/evidence/`, which stays.
5. **Design folders' READMEs and `.dc.html` files** name root documents; `design/mobile-shell-2026-10-31/` names `PC_SHELL_PROPOSAL.md` (ARCHIVE). Patch with an `archive/` prefix.

## 5. Proposed `archive/` layout

**Flat, with one index, and sub-folders only where names collide.** By-kind folders (audits, scopes, research) were considered and rejected: file names already carry the kind (`_AUDIT_`, `_RESEARCH`, `_SCOPE`), a kind folder lengthens every citation, and Ruling IG item 1 says "one `archive/` folder". Collisions force the exceptions:

```
archive/                           at the repository root, beside reference/
  README.md                        index: old path, new path, one line why (generated from section 3b)
  *.md                             about 76 root documents, original names, git mv
  STATUS_2026-11-29.md             old STATUS, verbatim (Ruling IG item 2)
  LARGE_ITEM_RULINGS_2026-11-29.md old rulings, verbatim
  DECISIONS_2026-11-29.md          old DECISIONS, verbatim
  MISTAKES_2026-11-29.md           old MISTAKES, verbatim
  CHANGELOG_native_retired.md      cartalith-native/docs/CHANGELOG.md (name collides with the source project's)
  source-project-docs/             docs/ moved whole (ROADMAP.md and UNIFIED_TOOL_PLAN.md collide with root names)
  drafts/                          cartalith-native/drafts/ moved whole
  design/                          archived design folders and canvases, same names (section 7)
```

`OUTSTANDING_WORK_ARCHIVE_2026-11-22.md` goes in unchanged so "OUTSTANDING_WORK.md §N" citations still resolve. Take the four `*_2026-11-29.md` freezes **before** writing the lean versions, each with the header note the old CHANGELOG carries. `CLAUDE.md` says one line: nothing in `archive/` is read by default.

## 7. `design/`, per folder

Kept: canvases the GUI documents cite as the target (`DESIGN_HANDOFF.md`, `DCC_SHELL_SCOPE.md`, `ANDROID_UI_SPEC.md`, `TABLET_UI_SPEC.md`, `MOBILE_SHELL_PROPOSAL.md`) or that code reads.

| Folder or file | Verdict | Size | Evidence |
|---|---|---|---|
| `dcc-environment-2026-08-31/` | KEEP | 876 KB | DCC shell design and build answers; cited by 18 documents and 31 code comments; BUILD_ANSWERS sections 3 and 4 open in OUTSTANDING |
| `mobile-shell-2026-10-31/` | KEEP | 1.5 MB | phone, tablet and desktop mockups (`Desktop.dc.html`); cited by 12 documents; MS-10 and MS-1 device rows open |
| `mcp-2026-09-07/` | KEEP | 704 KB | the Tablet and Android canvases the specs follow; cited by 11 documents and 24 code comments |
| `map-context-2026-09-25/` | KEEP | 164 KB | MAP_CONTEXT_SCOPE prototype; F5 open |
| `story-menus-2026-10-17/` | KEEP | 972 KB | STORY_MENUS_PROPOSAL mock; its section 8 rows are held |
| `timeline-designs-2026-11-22/` | KEEP | 124 KB | the mockup the timeline ladder is judged against (Ruling GT; OUTSTANDING Timeline) |
| `vision-render-2026-10-17/` | KEEP | 160 KB | the owner's target render (Ruling CI); cited by 8 |
| `owner-references-2026-09-12/` | KEEP | 444 KB | Aletsch LOD target and walled-town plan, named by Rulings H and K; 22 code comments cite it; owner-supplied |
| `vault-templates/` | KEEP | 24 KB | 6 Rust files cite it (the vault's templates) |
| `Cartalith DCC Shell, Cartalith-Android-2026-09-07, Journey Planner DCC (.dc.html), cartalith-menu-structure.md, app-icon*.png, support.js` | KEEP |  | the current shell, phone and planner canvases, the menu rules, the app icon, and the canvas runtime the .dc.html files load |
| `landmark-generation/, landmark-icons/` | OWNER | 2.5 MB each | owner-supplied glyph canvases; landmark M8 is open and code cites `landmark-generation` 10 times; default KEEP |
| `pin-icons-2026-11-15/` | OWNER | 11.5 MB, 63 files | icon sheets and `slice_pins.py`, the source of shipped pin icons (Rulings FD, FP); cited by 0 documents; if it is the only copy of the source art, KEEP (a source asset is not documentation) |
| `proposed-2026-09-05/, proposed-2026-09-05-round2/, round3-corrected/, ROUND3_INDEX.md` | ARCHIVE | 8.6 MB | pre-DCC design rounds, superseded by the DCC shell (the newer canvas wins, DCC_SHELL_SCOPE); about 49 code comments cite them (comment-only) |
| `android-2026-08-30/, phone-redesign/` | ARCHIVE | 2.4 MB | earlier phone designs superseded by `Cartalith-Android-2026-09-07.dc.html` and the mobile-shell canvas |
| `settlement-editor-2026-09-21/, vault-browser-2026-09-21/` | ARCHIVE | 388 KB | mockups of built features; the shells are the record |
| `new-world-preview-2026-10-11/, llm-assistant-2026-10-25/` | ARCHIVE | 60 KB | mockups of built features (Ruling CE, the LLM scope); `llm-assistant` is cited by no document |
| `Cartalith Android Phone, Cartalith GUI, Measurement Toolbar, Paint Toolbar, Menu Structure v2, Menu Structure v3 (.dc.html)` | ARCHIVE | 6 canvases | older canvases the DCC shell superseded; v3 is cited by 4 documents, so read `cartalith-menu-structure.md` first (it keeps the menu rules) |

Code comments cite design paths about 270 times; the archive redirect covers them. **A design folder moves only after its inbound list is read** (`git grep -l <folder>`), since some archived folders are also cited by kept specs.

## 8. Order of moves, with a check after each

All moves are `git mv`, one commit per step, none while a lane is editing STATUS or OUTSTANDING (Ruling IG item 4). Nothing is deleted.

**0. Freeze the cores verbatim.** Copy STATUS, LARGE_ITEM_RULINGS, DECISIONS and MISTAKES to `archive/<NAME>_2026-11-29.md` with a header note. Commit the copies alone.
*Check:* `diff` of each copy against its original shows only the header.

**1. Move the dated cuts and audits.** Everything named `*AUDIT*`, `*FINDING*`, `INVESTIGATION`, `SPIKE`, `UNWIRED_FUNCTIONS`, `MISTAKES_CANDIDATES`, `OUTSTANDING_WORK_ARCHIVE_2026-11-22` and `cartalith-native/docs/CHANGELOG.md`. Fewest inbound links; no scope depends on them. Create `archive/README.md`.
*Check:* `git status` shows only renames; `git log --follow archive/<file>` has history; the 4b rows for these files are patched; `git grep -F <name>` finds only `archive/` and the redirect.

**2. Move the closed scopes, proposals and research.** The remaining root ARCHIVE rows, in batches of about 20, patching the kept documents that name each batch.
*Check:* After each batch, a script that extracts every `NAME.md` from kept Markdown and tests that it exists at the root or in `archive/`. No Rust changed, so `cargo test` is not needed.

**3. Move `docs/`, `cartalith-native/drafts/` and the archived design folders.** First relocate `docs/research/lod extra info.md` to `research/`. Then `docs/` to `archive/source-project-docs/`, `drafts/` to `archive/drafts/`, design folders last (270 code comments name them).
*Check:* `godot --headless --import`, then `git diff project.godot` and restore the comment block if stripped (MISTAKES); `cargo test -p cartalith-godot --test ac2_actions` still finds `docs/evidence/.../tasks.json`.

**4. Merge two files.** `PORT_ONLY_FEATURES.md` into `FEATURES.md`; `WORLD_SCALE_CHATGPT_REVIEW_2026-11-22.md` into `WORLD_SCALE_TERRAIN_PLAN.md` (only the proposals Ruling GV adopted). Originals go to `archive/`.
*Check:* Section numbers of `WORLD_SCALE_TERRAIN_PLAN.md` cited by OUTSTANDING and Ruling GV (9, 10, 10a, 11) are unchanged.

**5. Rewrite the cores lean.** STATUS, then rulings, then DECISIONS and MISTAKES, then CLAUDE.md, README, SESSION_HANDOFF; one commit each.
*Check:* Every `Ruling XX` string found by `git grep -ohE 'Ruling [A-Z]{2}'` in `*.rs`/`*.gd` has a heading or stub in the new rulings file; every `DECISIONS.md §N` cited in code still exists; every STATUS heading OUTSTANDING cites still exists.

**6. Cut the KEEP-LEAN scopes.** One per commit, after step 5, each original cut kept in `archive/<name>_2026-11-29.md`. By size: GEOLOGY_FIRST_SCOPE, URBAN_MORPHOLOGY_SCOPE, ELEVATION_FIELD_ARCHITECTURE_RESEARCH, 3D_TERRAIN_RENDER_RESEARCH, EDITING_TOOLS_SCOPE, COASTAL_SETBACK_RESEARCH, PERFORMANCE_BENCHMARKS, MEMORY_OPTIMIZATION_SCOPE, then the rest.
*Check:* Every section number OUTSTANDING or code cites for that file still exists.

**7. Final sweep.** Regenerate `archive/README.md`, trim the `CLAUDE.md` Contents table, delete this plan and OUTSTANDING's Ruling IG row, record it in `STATUS.md`.
*Check:* No kept Markdown names a file that exists nowhere.

## 9. What needs the owner

1. **`html/` (60 MB):** leave in place, or `archive/html/`. It is held and is the owner's staging toward `Cartalith_RC`. Default: leave it and treat `html/README.md` as the one exception to Ruling IG.
2. **The 15 `docs/research/` notes behind `PROVENANCE.md`** (3d): keep as engine rationale or archive. Default ARCHIVE, with PROVENANCE's pointers rewritten.
3. **`design/pin-icons-2026-11-15/` (11.5 MB) and `design/landmark-*`:** the only copies of source art for shipped icons? If yes, KEEP.
4. **`SAVEFILE_COMPAT.md` (3 970 lines):** fixed KEEP by the ruling, but it is the largest kept file and 65 STATUS entries cite it. Any trim is the owner's call.
5. **Two ARCHIVE verdicts the owner may reverse:** `PARALLEL_STREETS_SCOPE.md` (PS-7 built, so no open row; 1 870 lines) and `GUI_GAP_REGISTER.md` (8 671 lines, calls itself history; **copy the device-build recipe it holds to `ANDROID_BUILD_SCOPE.md` first**, since the owner's note says it was filed there on purpose).
6. **The standing-rule sort of the 145 rulings** (section 3) is the one judgement here that deserves the owner's glance at the list before the rewrite.
7. **`FEATURES.md`:** it calls itself a dated cut. Keep it (refreshed, with `PORT_ONLY_FEATURES.md` merged in) or archive it and drop it from README.
8. **Untracked files** in `git status` (`cartalith-native/godot-project/AGENTS.md`, hundreds of `_*_probe.gd.uid`) are not documentation and were not touched.

## 10. Where this plan can be wrong

- "0 open rows in OUTSTANDING" tests the file name and milestone prefixes only. A few open rows name a symbol, not the document. Re-open the row at its symbol before moving a file the owner cares about (MISTAKES: believing a backlog row).
- Symbols found present: `view3d_quadtree`, `channel_disc`, `geology_processes`, `erode_op`, `llm_stream`, `list_actions`, `quick_bar`, `command_index`, `colour_paint`, `urban_parallel_streets`, `town_layout`, `chronos_items`, `border_friction`, `civ_default_government`, `poi_bridge`, `cartalith_trace`, `context_broker`, `snow_aspect_c`, `ef9_bridge`, `comb_host`, `tl_range`, `build_water_bodies`. Absent: `vault_editor`, `stylo`, `new_world_preview`, `zoom_refine`, `reference_map_load`, `stack_edit`, `eco_army`; the first three, `stack_edit` and `eco_army` are guessed names whose features ship under other names, while `zoom_refine` and `reference_map_load` match the facts that ZR-0 was a no-go and RM- was never built.
- Lean figures and the ruling sort are estimates.

