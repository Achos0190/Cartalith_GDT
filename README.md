# Cartalith — native port

A ground-up native port of **Cartalith Gen1**, the single-file HTML
worldbuilding tool, to a Rust engine inside Godot 4 — shipping a Windows
`.exe` and an Android `.apk`.

The frozen source lives in `reference/`; it is never modified. The port's own
code is the Cargo workspace in `cartalith-native/`.

## What the program is

Cartalith is a worldbuilding tool. One **Generate** turns a set of parameters into a whole world, in causal order:
plates and mountain belts, volcanoes, rock, erosion, rivers and lakes, climate, and then, in the civilisation layer,
biomes, factions and borders, towns with their own street layouts, roads, sea lanes and landmarks. On that world the user
plots stories on a timeline, keeps notes in a Markdown Vault, plans journeys, edits the terrain and the map's look, zooms
in through tiles re-synthesised per level or opens a 3D view, exports print-size maps, and can ask an optional assistant (off by default)
about the world. One Godot shell serves desktop, tablet and phone, switching form live from the window's size.

Under it, a Rust engine does every computation and the Godot shell does windows, input and drawing; only
`cartalith-godot` touches Godot. The engine was first proved number for number against the JS original (golden-value
parity, `DECISIONS.md` §7). Since Ruling LE (2026-12-22) our own results are the standard: the tests hold what the app makes at its own
settings, and the generator has one path, without the HTML's (`PARITY_TESTING.md`).

**For the whole picture, read `PROGRAM_OUTLINE.md`**: what Cartalith is and why it exists, the generation pipeline stage
by stage, and the features by domain (WORLD, CIVIL, CARTO, Vault, assistant, export, devices), each naming its crate,
module and main functions and the ruling or research behind it, checked at the code of named commits. It is a map,
not a status file, and it names what is still pending (Ruling LA (ao)'s basin lakes, for one) rather
than describing it as built.

## Where things stand

**In `cartalith-native/docs/STATUS.md`, and only there** (owner decision, 2026-08-31). Read it before starting work.
This file carries no phase table and no progress claim: a second place to look drifts.

| Question | Answer |
|---|---|
| How far along is anything? | **`cartalith-native/docs/STATUS.md`** |
| What is left to pick up? | `OUTSTANDING_WORK.md`, the routed backlog |
| What did the owner decide? | `LARGE_ITEM_RULINGS.md` (rulings) and `DECISIONS.md` (architecture) |
| What is a milestone, and why is it shaped that way? | the owning `*_SCOPE.md`, indexed in `CLAUDE.md`'s Contents table |
| What goes wrong here, and how is it avoided? | `MISTAKES.md`, its preflight table first |
| What happened, and when? | `git log` (the retired port CHANGELOG is `archive/CHANGELOG_native_retired.md`, historical only) |
| What does the program do, and where is each part in the code? | `PROGRAM_OUTLINE.md` |
| How is the code laid out, and how do I work in it? | the rest of this file |

**Standing decisions that are not status.** The UI hold was lifted by the owner on 2026-08-18 (wording and scope at the
top of `DCC_SHELL_SCOPE.md`). The 3D vertex-mesh viewport was approved on 2026-10-19 (Ruling CS) as `DECISIONS.md` §4a,
beside §4; its design is `3D_VIEWPORT_SCOPE.md`. How much has been *built* under either is `STATUS.md`'s answer.

**Documents that no longer describe the current app are in `archive/`** (Ruling IG, 2026-11-29; map in `archive/README.md`).
Nothing there is read by default and nothing there is current. A scope or research document that was cut lean keeps its
section numbers and points at its frozen original in `archive/` (the file name plus `_2026-11-29`).

## The workspace

The crates under `cartalith-native/crates/` (`ls` it for the live set) — one per subsystem, plus the
dependency-free `cartalith-jsmath` leaf (`ARCHITECTURE.md`). Only
`cartalith-godot` depends on `gdext`; everything else is plain Rust and
testable without Godot.

`cartalith-jsmath` · `cartalith-rng` · `cartalith-noise` ·
`cartalith-terrain` · `cartalith-climate` · `cartalith-erosion` ·
`cartalith-hydrology` · `cartalith-civ` · `cartalith-engine` ·
`cartalith-io` · `cartalith-gpu` · `cartalith-spatial` ·
`cartalith-assets` · `cartalith-urban` · `cartalith-vault` ·
`cartalith-knowledge` · `cartalith-llm` · `cartalith-llm-loopback` · `cartalith-trace` · `cartalith-render` · `cartalith-app` · `cartalith-godot`

`cartalith-render` draws: the renderer with its looks, the rivers, the data maps, the icon packs, the export writers and the print sheet, without Godot.
`cartalith-civ` holds the civilisation layer and its data, the faction roster, what a rebuild keeps, the water
classification and the journey planner. `cartalith-engine` holds the app's parameter table (`params`). `cartalith-app`
is for what the app holds that is not a Godot object: today an empty `WorldSession`, the questions to the operating system (free
space, memory in use) and the New World preview's request; the session's fields come with `REFACTOR_PLAN.md` T5 and T4.

`cartalith-trace` is the opt-in JSON-lines span and event trace (`ARCHITECTURE.md`);
`cartalith-llm` is the assistant's protocol crate (`LLM_ASSISTANT_SCOPE.md`), with no sockets and no Godot types;
`cartalith-llm-loopback` is test-only and nothing depends on it. `cartalith-vault` is the Markdown Vault integration
(`archive/MARKDOWN_VAULT_SCOPE.md`), depending on `serde`/`serde_json` and on nothing else in the workspace.
`cartalith-knowledge`
is the retrieval layer over the Vault and the world's own data
(`RAG_KNOWLEDGE_BASE_RESEARCH.md`, Ruling DM): a tokenizer, an in-repo BM25, the
world-as-documents renderer, the Vault chunker and the evaluation scorer, with
no Godot type, no model and no socket. It depends on `cartalith-vault`.

## Reading order

**Start here**, the decisions and the rules that govern everything else:

| Document | Covers |
|---|---|
| `CLAUDE.md` | the standing constraints, and the Contents table that indexes every current root document |
| `MISTAKES.md` | the preflight table: what you are about to get wrong |
| `PROGRAM_OUTLINE.md` | what the program is and how it works, stage by stage and domain by domain, with the code for each |
| `cartalith-native/docs/STATUS.md` | what is built |
| `OUTSTANDING_WORK.md` | what is left, by area |
| `DECISIONS.md` | every choice, what it beat, and why, including §7d, the rule that behaviour is the contract and implementation is not |
| `ARCHITECTURE.md` | the Rust-Godot split and the crate layout |
| `PARITY_TESTING.md` | how the engine was checked against the JS engine, and the records that guard it now |
| `JS_SEMANTICS_AUDIT.md` | every place V8 and Rust disagree about a floating-point operation; read before porting |
| `PROVENANCE.md` | sources, algorithms and formats; what must be hand-ported |
| `SESSION_HANDOFF.md` | how to hand the work to a fresh session |

**Then, as the work requires**: the scope document that owns the subsystem. A scope document defines milestones and holds
the design reasoning; it carries no status. The ones in force, by area:

- **Terrain and generation:** `GEOLOGY_FIRST_SCOPE.md`, `HEIGHT_DISTRIBUTION_SCOPE.md`, `RIVER_REALISM_SCOPE.md`,
  `DELTA_GEOMETRY_RESEARCH.md`, `LANDMARK_GENERATION_SCOPE.md`, `VOLCANO_APPEARANCE_RESEARCH.md`,
  `GENERATION_PARAMETERS.md`, `RC_ENGINE_CHANGES.md`.
- **Civilisation and towns:** `URBAN_MORPHOLOGY_SCOPE.md`, `TOWN_LAYOUT_SAVE_SCOPE.md`, `COASTAL_SETBACK_RESEARCH.md`,
  `MILITARY_MANPOWER_SCOPE.md`, `ECOLOGICAL_ARMY_TERM_SCOPE.md`, `FH_R2_PLAN.md`, `CHRONOS_TIMELINE_DESIGN.md`.
- **Rendering and zoom:** `LOD_DETAIL_SCOPE.md`, `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md`, `3D_VIEWPORT_SCOPE.md`
  (with `cartalith-native/docs/3D_TERRAIN_RENDER_RESEARCH.md`), `ZOOM_REFINEMENT_SCOPE.md`, `WORLD_SCALE_TERRAIN_PLAN.md`,
  `MAP_STYLE_RESEARCH.md`, `VISION.md`, `RENDER_TARGET_GAP_ASSESSMENT_2026-10-17.md`.
- **Performance and platform:** `PERFORMANCE_BENCHMARKS.md`, `MEMORY_OPTIMIZATION_SCOPE.md`,
  `GPU_LAYER_INTEGRATION_SCOPE.md`, `GPU_STREAM_POWER_SCOPE.md`, `HARDWARE_ACCELERATION.md`, `ANDROID_BUILD_SCOPE.md`,
  `TOOLCHAIN.md`.
- **Editing, export and tools:** `EDITING_TOOLS_SCOPE.md`, `COLOUR_PAINT_SCOPE.md`, `EXPORT_SCOPE.md`,
  `MAP_CONTEXT_SCOPE.md`, `CUSTOM_QUICK_BAR_SCOPE.md`, `ASSET_PACK_TOOLS_PROPOSAL.md`, `STYLO2_PEN_PROPOSAL.md`,
  `STYLUS_HAPTICS_RESEARCH.md`.
- **Shell and design:** `UI_SHELL_DESIGN.md`, `DCC_SHELL_SCOPE.md`, `DCC_SHELL_SPEC.md`, `DESIGN_HANDOFF.md`,
  `MOBILE_SHELL_PROPOSAL.md`, `MOBILE_SHELL_MS1_SPEC.md`, `ANDROID_UI_SPEC.md`, `TABLET_UI_SPEC.md`,
  `JOURNEY_PLANNER_SPEC.md`, `TRAVEL_LIBRARY_SPEC.md`, `STORY_MENUS_PROPOSAL.md`, `POPOUT_WINDOWS_SCOPE.md`.
- **Assistant, vault and knowledge:** `LLM_ASSISTANT_SCOPE.md`, `ASSISTANT_ACTIONS_PROPOSAL.md`,
  `RAG_KNOWLEDGE_BASE_RESEARCH.md`, `VAULT_EDITOR_PROPOSAL.md`, `SMALL_LLM_ADDON_RESEARCH.md`.
- **The codebase refactor:** `REFACTOR_PLAN.md` (the plan of record), `CAUSAL_ORDER_DESIGN.md`, `CRATE_GRAPH_TARGET.md`,
  `CODEBASE_REFACTOR_PROPOSAL.md` (rules and gates), `POST_REFACTOR_DECISIONS.md`.
- **Porting references:** `SAVEFILE_COMPAT.md`, `REFERENCE_DRIFT_v2.10_to_v2.11.md`, `REFERENCES.md`, `SKILLS.md`.

The Contents table in `CLAUDE.md` is the index of every root-level document, one row each. `research/lod extra info.md` is
the owner-supplied input to `LOD_DETAIL_SCOPE.md`. Everything the old reading order listed that is not above is in
`archive/`.

## Other directories

| Path | What it is |
|---|---|
| `cartalith-native/` | the Cargo workspace and the Godot project |
| `reference/` | frozen snapshots (v2.10, v2.11 and the DCC line's v2.71, below): `Cartalith Gen1 v2.10.html` + `FUNCTION_INDEX.md` — since 2026-08-23 a full checklist: every user-facing control (with backing functions) and a one-line purpose for all 1094 functions — and, since 2026-09-02 (`45b368d`), `Cartalith Gen1 v2.11.html` + `FUNCTION_INDEX_v2.11.md`, a byte copy of the v2.11 still at this repository's root. Scope-document line ranges resolve against v2.10; `REFERENCE_DRIFT_v2.10_to_v2.11.md` maps between them. Since 2026-11-01 also `Cartalith v2.71 DCC test.html`, the DCC line's v2.71, copied byte for byte from `Cartalith_RC` (`ed6b3d9`); its function index and drift file are open work (`OUTSTANDING_WORK.md`) |
| `archive/` | documents that no longer describe the current app (Ruling IG, 2026-11-29), moved with `git mv`: dated audits, closed scopes and research, the source project's old `docs/` tree (`archive/source-project-docs/`), the retired port CHANGELOG, the drafts and superseded design rounds, and the frozen full texts of the core files. Nothing in it is read by default; `archive/README.md` maps every move |
| `research/` | `lod extra info.md`, the one source-project note kept as current (it targets this port's renderer) |
| `design/` | owner-supplied UI mockups and handoff specs, imported verbatim |
| `.claude/skills/` | the vendored Claude Code skills this project uses (the only copy; the root `skills/` folder was removed 2026-12-12) |

## Licence

**MIT OR Apache-2.0** (owner, Ruling IU item 8, 2026-12-05), at your option: `LICENSE` (MIT) and `LICENSE-APACHE` (Apache License 2.0),
the same expression as `license` in `cartalith-native/Cargo.toml`, which every crate inherits. Third-party code taken into the tree is
recorded in `PROVENANCE.md` under "Third-party code".

## Working discipline

The HTML project's discipline — measure before fixing, test everything, finish
one thing before starting the next, document the reasoning — is why it
survived 200+ versions. It carries over, and this port has added to it from
real failures:

- **One place holds state; put it there, in the same change.** A milestone
  moving from open to done is one row edit in
  `cartalith-native/docs/STATUS.md` plus the code. A status sentence added to a
  scope document, to this file, or to a commit message *instead* is a
  regression, however true it is on the day it is written.
- **Verify status against the code, never by copying another document.** A
  document's claim about itself is a claim. The 2026-08-31 audit found
  `STATUS.md` calling landmark generation unbuilt on the day 3 730 lines of it
  shipped, and `ROADMAP.md` filing it as "not scheduled, no code written". Say
  what you opened, and prefer naming a symbol to citing a line number — line
  numbers here have drifted inside a single day.
- **Read the reference before porting.** Every milestone that assumed a scope
  document's description without checking found it wrong: line ranges wrong at
  both ends, functions that turned out to be callers rather than duplicates,
  plans describing the rarer of two code paths.
- **One subsystem at a time**, verified before the next.
- **Faithful, not literal.** Idiomatic Rust is expected; identical numbers are
  also expected. A deviation that changes the numbers is a decision to raise,
  not to make quietly (`DECISIONS.md` §7, §7a, §7d).
- **Golden-matching is necessary and not sufficient.** Mutation-test the
  constants. Fixtures must be *shaped* to reach the code under test —
  quantised where a tie-break hides in continuous values, just-below-a-boundary
  where rounding hides a constant, and built out of the geometry under test.
  Each of those three conventions came from a sweep where every golden passed
  and most mutations survived.
- **Watch for V8's libm.** `Math.hypot` and `Math.exp` both diverge from
  Rust's, and both changed real results — one altered graph topology through a
  snap threshold. Use `geom::js_hypot` and `geom::js_exp`; likewise
  `js_min`/`js_max`, because JS propagates NaN where Rust absorbs it.
- **Say what you verified.** On-device behaviour, touch input and GPU
  rendering cannot be checked from a headless session. "Compiles and passes
  tests" is not "works" — and a synthetic tap at a computed pixel is not
  evidence a person can reach the control.
