# Cartalith — native port

A ground-up native port of **Cartalith Gen1**, the single-file HTML
worldbuilding tool, to a Rust engine inside Godot 4 — shipping a Windows
`.exe` and an Android `.apk`.

The frozen source lives in `reference/`; it is never modified. The port's own
code is the Cargo workspace in `cartalith-native/`.

## Where things stand

**In `cartalith-native/docs/STATUS.md`, and only there.** Owner decision,
2026-08-31: that file is the single source of truth for progress. Read it
before starting work.

This README used to open with a phase table. It is gone on purpose. It was a
second place to look, so it drifted — the last version of it described Phase 5
as "milestones 1-7 plus 17a … of ~17" and asserted the UI hold for six days
after `DCC_SHELL_SCOPE.md` had lifted it. Both were corrected by audit rather
than by the work that outdated them, which is the failure mode a single source
exists to remove.

What the rest of this file is for, then:

| Question | Answer |
|---|---|
| How far along is anything? | **`cartalith-native/docs/STATUS.md`** |
| What is left to pick up? | `OUTSTANDING_WORK.md` — the routed backlog |
| What is a milestone, and why is it shaped that way? | the owning `*_SCOPE.md`, below |
| What happened, and when? | `git log`. **`archive/CHANGELOG_native_retired.md` is retired** — frozen 2026-08-31, stops at 2026-08-26, historical narrative only |
| How is the code laid out, and how do I work in it? | the rest of this file |

**Standing decisions that are not status.** The UI hold was lifted by the owner
on 2026-08-18, later the same day it was called — the exact wording and scope
are at the top of `DCC_SHELL_SCOPE.md`. 3D was parked by the owner on
2026-08-31, after the commissioned research landed
(`cartalith-native/docs/3D_TERRAIN_RENDER_RESEARCH.md`), and a 3D vertex-mesh
viewport was approved on 2026-10-19 (Ruling CS) as `DECISIONS.md` §4a, beside §4;
its design is `3D_VIEWPORT_SCOPE.md`. A decision like these keeps its home in the document that records it.
How much has been *built* under either one is `STATUS.md`'s answer, not this
file's.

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
`cartalith-knowledge` · `cartalith-llm` · `cartalith-llm-loopback` · `cartalith-godot`

*(Corrected 2026-11-16 by the docs audit: the list lacked the two LLM crates, and `cartalith-vault` is no longer the
newest. `cartalith-llm` is the assistant's protocol crate, `LLM_ASSISTANT_SCOPE.md`, with no sockets and no Godot
types; `cartalith-llm-loopback` is test-only and nothing depends on it.)*

`cartalith-vault` was, when written, the newest and the only one that was not engine work at
all: the Markdown Vault integration (`archive/MARKDOWN_VAULT_SCOPE.md`), depending on
`serde`/`serde_json` and on nothing else in the workspace. `cartalith-knowledge`
is the retrieval layer over the Vault and the world's own data
(`RAG_KNOWLEDGE_BASE_RESEARCH.md`, Ruling DM): a tokenizer, an in-repo BM25, the
world-as-documents renderer, the Vault chunker and the evaluation scorer, with
no Godot type, no model and no socket. It depends on `cartalith-vault`.

## Reading order

**Start here** — the decisions and the rules that govern everything else:

| Document | Covers |
|---|---|
| `DECISIONS.md` | every choice, what it beat, and why — including §7d, the rule that behaviour is the contract and implementation is not |
| `ARCHITECTURE.md` | the Rust↔Godot split and the crate layout |
| `ROADMAP.md` | the phases (note: `archive/source-project-docs/ROADMAP.md` is a *different*, source-project document) |
| `PARITY_TESTING.md` | golden-value testing against the JS engine |
| `PROVENANCE.md` | academic sources and formats; what must be hand-ported |

**Then, as the work requires** — scope documents, each owning one subsystem:
what its milestones *are*, what the reference actually turned out to do, and
the design reasoning behind both. **They no longer carry status** — as of
2026-08-31 every status column and done/not-started marker moved to
`STATUS.md`, and a scope document that still claims one is a leftover to fix,
not to believe. **A name prefixed `archive/` below is history** (Ruling IG, 2026-11-29): read it for why
something was built, never for what is current.

`archive/MVP_SCOPE.md` · `archive/PHASE2_SCOPE.md` · `archive/JOURNEY_PLANNER_SCOPE.md` ·
`archive/ECONOMY_SCOPE.md` · `MILITARY_MANPOWER_SCOPE.md` (standing/field/emergency
armies and war duration, from five variables — carries the owner's supplied
specification verbatim, since the reference has no model to check it against) ·
`archive/RELIGION_DIFFUSION_SCOPE.md` (a quantitative religion-diffusion model scoped
from an owner-supplied paper, preserved verbatim for the same reason — new
scope, not a port) · `archive/TIMELINE_SCOPE.md` (the timeline / collapse-recovery
simulation, its reference function list re-verified line by line) ·
`archive/STORY_PLANNING_SCOPE.md` (settlement timelines, the conflict overlay and the
Journey entity over the Timeline's year cursor; carries the owner's three
2026-08-25 forks) ·
`archive/ASSET_LIBRARY_SCOPE.md` · `URBAN_MORPHOLOGY_SCOPE.md` ·
`archive/TERRAIN_APPEARANCE_SCOPE.md` · `archive/UNIFIED_TOOL_PLAN.md` ·
`archive/SCULPT_LIVE_SCOPE.md` (live sculpt manipulation, tiers L1-L3, owner ruling
2026-08-18 — replaces the reference's deliberately cheap draft overlay) ·
`archive/EROSION_GEOLOGICAL_TIME_SCOPE.md` (geological time as a forcing framework for
the erosion kernels; partial by its own account, and its §7 names what is
missing) ·
`GPU_LAYER_INTEGRATION_SCOPE.md` · `archive/GPU_COMPUTE_PILOT_SCOPE.md` ·
`GPU_STREAM_POWER_SCOPE.md` (stream-power erosion on the GPU as an algorithm
change, SP-G0 to SP-G6, opening with a measurement go/no-go) ·
`archive/CPU_MULTITHREADING_SCOPE.md` · `MEMORY_OPTIMIZATION_SCOPE.md` ·
`PERFORMANCE_BENCHMARKS.md` (measured CPU/per-GPU/split comparison at 2048²
and 8192², and what actually decides how the app feels) ·
`archive/LOD_TILING_BASE_SCOPE.md` · `archive/LOD_TILING_INTEGRATION_SCOPE.md` ·
`LOD_DETAIL_SCOPE.md` (scale-dependent terrain detail, LOD-D0 to D6) · `ANDROID_BUILD_SCOPE.md` ·
`MAP_CONTEXT_SCOPE.md` (right-click card, tool ring, touch forms — scheduled 2026-09-26) ·
`GEOLOGY_FIRST_SCOPE.md` (Ruling BH: a pre-erosion lithology model and caprock column that every landform process reads, GF-0 to GF-7, opening with a measurement harness) ·
`EXPORT_SCOPE.md` (16K/32K single-image export; shelved by the owner
2026-08-25, un-shelved 2026-09-06 and resumed by Ruling AP 2026-09-23 — its
header carries the current scope) ·
`archive/GUI_SHELL_SCOPE.md` (the superseded panel-browser shell; history only) ·
`GENERATION_PARAMETERS.md` · `SAVEFILE_COMPAT.md` · `TOOLCHAIN.md` ·
`REFERENCES.md` · `SKILLS.md` · `LANDMARK_GENERATION_SCOPE.md`
(causally-placed landmarks — the inventory of what this engine already had for
it, the binding Category A/B/C rule, nine milestones). *This entry read "no
code yet" until 2026-08-31, having survived `cartalith-civ/src/landmark.rs`
landing at 3 730 lines on 2026-08-30. It is the exact drift the single-source
rule above exists to stop.*

Later scope documents, proposals and research files (for example
`archive/RIVERS_IN_MAP_SCOPE.md`, `EDITING_TOOLS_SCOPE.md`, `COLOUR_PAINT_SCOPE.md`,
`3D_VIEWPORT_SCOPE.md`, `ASSET_PACK_TOOLS_PROPOSAL.md`, `STORY_MENUS_PROPOSAL.md`
and the dated findings files) are each described, one row apiece, in the
contents table of the root `CLAUDE.md`. That table is the index of every
root-level document; this list is not exhaustive.

**Reference and direction** — inputs, not plans: `archive/FUNCTIONAL_CONTRACT.md`
(what the HTML app does, capability by capability), `VISION.md`,
`UI_SHELL_DESIGN.md`, `DCC_SHELL_SCOPE.md`, `archive/GUI_FEATURE_PARITY_SCOPE.md`,
`archive/GUI_GAP_REGISTER.md` (every disconnected control in the shipped shell,
classified against the design; comparable-app research where no design
exists; the menu-naming audit),
`archive/MARKDOWN_VAULT_INTEGRATION.md`, `archive/REFERENCE_MAP_RECONSTRUCTION_RESEARCH.md`
(owner-requested 2026-09-13; a design with Ruling M’s answers, not scheduled),
`research/lod extra info.md` (owner-supplied 2026-09-12, the input to
`LOD_DETAIL_SCOPE.md`), and the four owner-supplied research
documents (`archive/TERRAIN_ARCHITECTURE_RESEARCH.md`,
`archive/HETEROGENEOUS_COMPUTE_RESEARCH.md`, `archive/TERRAIN_APPEARANCE_RESEARCH.md`,
`archive/LANDMARK_GENERATION_RESEARCH.md`), each annotated with how much of it
applies to this port today, and `MAP_STYLE_RESEARCH.md` (agent-produced,
2026-09-27 — a catalogue of real cartographic and illustrative graphic
styles, cited, mapped onto the render workspace's existing preset/look/ramp/
NPR vocabulary, and ranked into concrete preset proposals for the owner to
choose from; not a scope, no status column).

## Other directories

| Path | What it is |
|---|---|
| `cartalith-native/` | the Cargo workspace and the Godot project |
| `reference/` | two frozen snapshots: `Cartalith Gen1 v2.10.html` + `FUNCTION_INDEX.md` — since 2026-08-23 a full checklist: every user-facing control (with backing functions) and a one-line purpose for all 1094 functions — and, since 2026-09-02 (`45b368d`), `Cartalith Gen1 v2.11.html` + `FUNCTION_INDEX_v2.11.md`, a byte copy of the v2.11 still at this repository's root. Scope-document line ranges resolve against v2.10; `REFERENCE_DRIFT_v2.10_to_v2.11.md` maps between them. Since 2026-11-01 also `Cartalith v2.71 DCC test.html`, the DCC line's v2.71, copied byte for byte from `Cartalith_RC` (`ed6b3d9`); its function index and drift file are open work (`OUTSTANDING_WORK.md` §2.8) |
| `archive/` | documents that no longer describe the current app (Ruling IG, 2026-11-29), moved with `git mv`: dated audits, closed scopes and research, the source project's old `docs/` tree (`archive/source-project-docs/`), the retired port CHANGELOG, the drafts and superseded design rounds, and the frozen full texts of the core files. Nothing in it is read by default; `archive/README.md` maps every move |
| `research/` | `lod extra info.md`, the one source-project note kept as current (it targets this port's renderer) |
| `design/` | owner-supplied UI mockups and handoff specs, imported verbatim |
| `skills/` | the vendored Claude Code skills this project uses |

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
