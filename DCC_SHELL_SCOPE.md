# DCC shell: supersedes archive/GUI_SHELL_SCOPE.md's target, real milestone plan

> **Lean since 2026-11-29 (Ruling IG).** The 2026-08-17/18 records (control index, design import, concurrent work, the three "as built" milestone sections) were cut; the original is frozen as `archive/DCC_SHELL_SCOPE_2026-11-29.md`. The lifted UI hold, the which-canvas-wins ruling, the structure of the replacement and the milestone plan are kept.

> **This document defines the DCC shell's milestones, its design rules and the
> decisions behind them. It does not track them.** Where the work stands is in
> **`cartalith-native/docs/STATUS.md`**, which is the only place progress is
> recorded. The dated "as built" sections below are records of the passes that
> ran, not a statement of the shell as it stands today.

> ## 📐 WHICH CANVAS WINS (owner, 2026-08-25) — read this before resolving any design conflict
>
> Owner's words, verbatim: *"In essence always follow the newer design or use
> the design principles from the DCC versions to fill in gaps."*
>
> Two rules, in order:
>
> 1. **The newer canvas wins.** Where two artboards disagree, the later one is
>    authoritative — not the more detailed one, not the one a scope document
>    happens to cite, and not the one already implemented.
> 2. **Where no canvas exists, derive from the DCC canvases' own vocabulary.**
>    Fill the gap by extending what they establish; do not invent a treatment,
>    and do not copy one in from outside this design system. Say in the pass's
>    write-up which surfaces were *designed* rather than *matched*.
>
> A third rule follows from the first and is worth stating because it has
> already caught a pass out: **an owner decision is newer than any canvas.**
> `Data ▸ Conversion` is still drawn in the canvas and was removed by owner
> decision on 2026-08-20; the canvas is stale there, and the shell is right.
>
> ### What this settles, as of 2026-08-25
>
> | Conflict | Resolution under the rule |
> |---|---|
> | Phone geometry: `DCC Shell.dc.html` §13 (393 dp) vs `Cartalith Android Phone.dc.html` (412 dp) | **412 dp** — already ruled separately the same day, and the rule agrees. The migration it implies is described below |
> | Phone bottom-nav **tab set**: the 412 canvas's five pre-v3 domains vs `Cartalith Menu Structure v3.dc.html` | **v3's domain set.** v3 is newer than the phone canvas. So the migration takes 412's *geometry* and v3's *content* — the one place the two authorities split. The tab set is `WORLD · CIVIL · CARTO · PANELS · MORE` in the canvas's glyph-over-caption treatment |
> | Tool options bar: `DCC shell 1920`'s one 34 px row vs `Cartalith Paint Toolbar.dc.html`'s two ruled 38 px rows | **Paint Toolbar** — it is the later artboard and draws a component `DCC shell 1920` does not. Measured 78 px: two 38 px rows with the rule between |
> | Dropdown check marks: canvas's typographic `●`/`○` vs Godot's stock radio icons | **The canvas.** No newer authority disagrees. Godot draws that column from theme *icons*, so the marks have to be drawn as a filled disc and a hairline ring rather than set as type |
> | Menus with no artboard at all (Edit, Window, Help, Preferences' bands, World Data's phone list) | Rule 2 — derive from the drawn menus, and disclose which |
>
> **Newer sources since this table was written.** Rule 1 applies to them too:
> `design/dcc-environment-2026-08-31/` (the replacement plan and its
> `spec/01…06` section specs — `06-phone.md` is a newer phone authority than
> the 412 canvas) and `design/mcp-2026-09-07/` (which governs corner radius,
> by owner ruling 2026-09-07 — `DCC_SHELL_SPEC.md` §11). Where the table above
> names a winner, check it against these before building.
>
> ### The 412 phone migration, 2026-08-25
>
> `DCC_SHELL_SPEC.md` §13's phone column is **superseded, not merely disagreed
> with**, and §13 now opens with the item-by-item table of what the 412 canvas
> changes: a 28 dp status row on a solid ground (no keep-clear reserve,
> scrim or centre lane), 56 dp app bar, 64 dp bottom nav (`14px` glyph over a
> `9.5px` caption), 20 dp gesture inset with a `112×4` handle, and the ☰ side
> drawer replaced by the canvas's `02 Domain` full-screen drill. The shell's
> constant is `DccTheme.PHONE_REF_SHORT`. The migration's record — before/after
> numbers at 1440×3168 and 1080×2400, the pass on the owner's OnePlus 6T, and
> the five surfaces *designed* rather than matched — is `archive/GUI_GAP_REGISTER.md`
> §53; its state is `STATUS.md`'s DCC-P412.
>
> Recorded here rather than only in `archive/GUI_GAP_REGISTER.md` §51 because it
> resolves conflicts that have not happened yet, and every future design pass
> needs it before it starts rather than after it has guessed.

> ## ✅ THE HOLD IS LIFTED — BUILD IT (owner, 2026-08-18, later same day)
>
> Owner's words, verbatim: *"Replace the current GUI and replace it in full by
> the DCC version including all it's wiring and functionality."* — issued
> alongside a design sync (2026-08-18T23:05Z) that made the spec definitive.
>
> This **supersedes the hold** recorded earlier the same day (*"im reworking
> the UI completely, so hold off on that work for now"*). The rework has
> landed; `DCC_SHELL_SPEC.md` is now a 13-section control-by-control spec with
> §5.2 rewritten from v2.10's real `SCULPT_FEATURES` registry and a new §12
> banning emoji in favour of drawn SVG glyphs.
>
> **Scope of the instruction**: full replacement, not an incremental reskin —
> the shell *and* its wiring and functionality. That puts tool-system milestone
> F (shell wiring) inside this work rather than beside it.
>
> `archive/DCC_CONTROL_INDEX.md` — the per-control audit this instruction was issued
> alongside — is described in the next section. Its largest finding, that the
> spec's ten-stage pipeline assumed **per-stage re-execution** the one-shot
> `generate_terrain` cannot offer, was settled the next day: verified against
> the reference under the owner's instruction, no version of the product runs
> a single stage, and the target is the reference's regenerate-on-release
> behaviour (`DCC_SHELL_SPEC.md` header correction #2).
>
> **Still true**: the Android measurements in `ANDROID_BUILD_SCOPE.md` (real
> per-region touch-target percentages, and the correction that the design's
> "44-52 px" must be read as *density-independent* pixels — ~86-102 physical
> on that device) are live input for the phone/tablet breakpoints in
> `DCC_SHELL_SPEC.md` §13.

## The control index comes first (2026-08-18)

The control index (`DCC_CONTROL_INDEX.md`, archived) was the first deliverable of the DCC shell replacement: every control of the HTML UI catalogued before any was moved. Cut 2026-11-29 (Ruling IG); the full text is in `archive/DCC_SHELL_SCOPE_2026-11-29.md` under the same heading.

## The design import this plan answers (2026-08-17)

The 2026-08-17 owner design import this plan answers (the DCC canvases and `UI_SHELL_DESIGN.md`). Cut 2026-11-29 (Ruling IG); the full text is in `archive/DCC_SHELL_SCOPE_2026-11-29.md` under the same heading.

## What actually changes, structurally

*This section and the milestone plan below were written against the
**2026-08-17** import (eight menus, a left tool rail, five workspace tabs). The
2026-08-18 revision restructured it — seven program-scope menus, a vertical
domain rail, and (2026-08-19) the tools moved into each left dock's TOOLS
block — and the domains later merged to three. The reasoning here still
holds; the region list is `DCC_SHELL_SPEC.md`'s.*

The prior shell was a **panel browser**: a left navigator whose subjects swap
a parameter panel and an inspector around a static viewport, closely modeled
on the reference HTML's own scrolling-form layout. This is a **DCC editor**:
a persistent menu bar (program-level only), workspace tabs (what the old
navigator's groups became — WORLD/CIVILIZATION/INFRASTRUCTURE/CARTOGRAPHY/
RENDER, now a single row instead of a permanent column), a **left tool rail**
of map-editing tools, a **tool options bar** for the active tool's live
parameters, a right dock (Layers/Properties/Sample/History/Assets), the
viewport, and a status bar. `UI_SHELL_DESIGN.md`'s own table is the governing
split; read it before touching layout code.

**The load-bearing new idea is the tool rail plus its editing model** — Select/
inspect, Pan, Point sample, Raise/lower, Smooth, Flatten/terrace, Stamp,
River/water, Biome & Terrain Paint, Place settlement, Draw route/way, Territory/faction,
Label, Icon stamp, Measure, Region select/export. A tool's stroke goes into a
**pass buffer**, visible immediately; **Commit pass** writes it to the field,
**Discard** drops the buffer; downstream stages are marked **stale** rather
than recomputed mid-stroke.

## Why this splits into two genuinely different tracks

*The inventory in this section is the state of the port on **2026-08-18**, and
it is the argument for the two-track split — the tracks are shaped by what
existed and what did not on that day. Read it for the reasoning; the tools it
calls absent are what Track 2's own milestones (`archive/UNIFIED_TOOL_PLAN.md` A-F)
were written to build.*

**Track 1 — shell restructure.** Layout, navigation, menu contents, visual
language. This is real UI/UX work of the same shape every prior GUI pass this
session has done: re-parent every currently-working control into its new
home, keep the golden path intact, verify with real screenshots. Buildable
now, independent of Track 2.

**Track 2 — the tool system.** Interactive brush-based editing of a
*generated* world (raise/lower terrain, paint biomes, draw rivers, place
settlements by hand) with a pass-buffer/commit/discard/staleness model is
**new engine capability that does not exist anywhere in this port today.**
This is not a UI gap the way an inert menu item is — the engine is a one-shot
static generator (`HARDWARE_ACCELERATION.md`'s own correction, reaffirmed
throughout this session). Two real things already exist that this would
build on:

- **`cartalith-spatial`** (`archive/LOD_TILING_BASE_SCOPE.md`) — `TiledField<T>`,
  `QuadTree<T>`, and critically `DirtyTracker` (per-tile dirty flag + version
  counter), built standalone and unintegrated *specifically* "for whenever...
  a real large-world need actually triggers... integration." A real
  interactive-editing pass buffer with staleness propagation is exactly that
  trigger. This is the first concrete reason to integrate it since it was
  built.
- **The reference app's own Sculpt editor** — `archive/MVP_SCOPE.md`'s "Out of scope"
  table lists it (`block 1`) but **nothing in this project has investigated
  it yet.** It is the one place in the whole codebase (JS or Rust) where
  "paint terrain directly" already has a real, shipped implementation to
  read from, rather than being invented fresh. Investigate before designing
  the pass-buffer/commit/discard model from scratch — the reference may
  already have solved parts of this (brush falloff, undo granularity, what a
  "stroke" actually mutates) with real, load-bearing decisions worth reusing.

`UI_SHELL_DESIGN.md` itself names the missing piece directly: *"`docs/
archive/UNIFIED_TOOL_PLAN.md` decides what a tool *is*; this document decides where
it appears."* That document does not exist yet, in this repo or the design
project. Writing it — grounded in the reference's real Sculpt editor, not
invented — is the real prerequisite for Track 2, the same way `JOURNEY_
PLANNER_SCOPE.md`/`archive/ASSET_LIBRARY_SCOPE.md` had to exist before those efforts
could be milestoned honestly.

## A concurrent piece of work, and how it was re-pointed (2026-08-18)

How the concurrent 2026-08-18 work was re-pointed at the new shell. Cut 2026-11-29 (Ruling IG); the full text is in `archive/DCC_SHELL_SCOPE_2026-11-29.md` under the same heading.

## Milestone plan

**Milestone 1** — shell restructure, desktop 1920×1080, dark
theme only (matching the existing shell's own sequencing: light theme/
responsive breakpoints were already deferred once, stay deferred here too).
Build the six regions per `UI_SHELL_DESIGN.md`'s table. Re-parent every
currently-real control (generation params, sea level, world shape, the four
experimental flags, load-save, credits, all map-overlay toggles, the
causal-chain Inspector data) into its new home — into menu items where the
control is a program-level action, into the right dock's Properties/Sample
where it's a live value. The left tool rail's ~17 tools are built and
visible, honestly inert (no pass-buffer/commit/discard exists yet) — same
"shell now, wire later" discipline `archive/GUI_SHELL_SCOPE.md` milestone 1 already
established successfully. Workspace tabs replace the old navigator groups.
Menu bar replaces the old top-bar's 7-menu set with the new 8-menu set
(File/Edit/Generate/Simulate/Render/Assets/View/Help) per `UI_SHELL_DESIGN.md`
§"Top menu bar" — note this is a real content change, not just a rename
(Edit and Help are new; Project/World/Map are restructured into File/Generate/
Render). *The 2026-08-18 revision then replaced that eight-menu set with seven
program-scope menus (File · Edit · Assets · Data · Preferences · Window · Help,
`DCC_SHELL_SPEC.md` §2); Generate, Simulate, Render and View became
workspaces.*

**Milestone 2 (parallel with milestone 1, no code)** — write `archive/UNIFIED_TOOL_PLAN.md`
for real: investigate the reference's Sculpt editor (`reference/Cartalith
Gen1 v2.10.html`, grep `reference/FUNCTION_INDEX.md`), determine what each of
the ~17 tool-rail tools actually needs to mutate at the engine level, which
already have a real reference implementation to port (Sculpt-editor-backed
tools) versus which are genuinely new interaction the reference never had
(likely: Draw route/way and Territory/faction as *manual* tools, since this
port's own road/territory generation is algorithmic, not hand-drawn — verify
rather than assume), and what the pass-buffer/commit/discard/staleness model
requires from `cartalith-spatial`'s existing `DirtyTracker`/`TiledField`.
This document is planning only — it does not implement the tool system, it
scopes it honestly, the same way `archive/JOURNEY_PLANNER_SCOPE.md` scoped Journey
Planner into six real milestones rather than attempting it whole.

**Milestone 3+** — the tool system itself, milestoned by whatever milestone 2
finds. Expect this to be large — potentially comparable
to Journey Planner or the Asset Library in scope, since it is genuinely new
engine capability, not a port of already-computed data.

**Read the two paragraphs above as the plan, not as open work.** Where
milestone 2 and milestone 3+ stand is `STATUS.md`'s DCC-T2 and DCC-T3 rows
(milestone 3+ *is* `archive/UNIFIED_TOOL_PLAN.md`'s A-F, rows UTP-A…UTP-F). The
deliverable of milestone 2 is the unified tool plan itself (at the repository root then,
`archive/UNIFIED_TOOL_PLAN.md` since 2026-11-29), with the tool-by-tool table and the A-F breakdown; its "Milestone F as
built (2026-09-01)" section is the tool-by-tool evidence for milestone 3+.
**The two did not happen on the same day** — milestone 2 ran on 2026-08-18,
milestone F closed on 2026-09-01 — and a 2026-09-06 correction here briefly
said otherwise before a verifier caught it. Collapsing two dates into one made
a fortnight of work look instantaneous, which is the kind of tidy-sounding
claim this document exists to stop.

## Hard constraint, unchanged from every GUI pass this session

The real, working golden path must not regress at any point: seed/resolution/
map width/sea level/world shape must reach generation; every real map-overlay
toggle, the causal-chain Inspector, load-save, and credits must keep working.
A beautiful new shell that breaks generation is a regression, not a redesign.

## Verification

Same bar as every prior shell milestone: `cargo build`/`cargo test
--workspace` (0 regressions), `godot4 --headless --quit` clean load, and real
windowed-app screenshot verification end-to-end through the new shell —
compared against `design/Cartalith DCC Shell.dc.html`'s own 1920×1080
reference for structural and visual fidelity — or, where a newer canvas
supersedes it, against that one (the rule at the top of this document).

## Done means (milestone 1)

The desktop dark-theme DCC shell exists as real Godot scenes/Control nodes
matching `UI_SHELL_DESIGN.md`'s six-region structure and the mockup's visual
language, every currently-real feature is reachable through it, the tool
rail is present and honest about what doesn't work yet, and the golden path
is screenshot-verified unbroken. Milestone 2's `archive/UNIFIED_TOOL_PLAN.md` gives
whoever picks up milestone 3 a real, scoped target instead of a green field.

## Milestone 1 as built (2026-08-18)

A dated as-built record (2026-08-18; `STATUS.md` row DCC-1). The files it cites (`main.gd`, `main.tscn`, the Generate menu) no longer exist: the shell boots `shell/app.tscn`, the stage dialogs live in the WORLD workspace's dock (`shell/workspaces/world_workspace.gd`) and the World Setup dialog is `shell/new_world_dialog.gd`. `STATUS.md` carries the re-pointed evidence. Cut 2026-11-29 (Ruling IG); the full text is in `archive/DCC_SHELL_SCOPE_2026-11-29.md` under the same heading.

## Milestone 2 (GUI track): the Generate menu's parameter dialogs — as built (2026-08-18)

A dated as-built record (2026-08-18; `STATUS.md` row DCC-2). The files it cites (`main.gd`, `main.tscn`, the Generate menu) no longer exist: the shell boots `shell/app.tscn`, the stage dialogs live in the WORLD workspace's dock (`shell/workspaces/world_workspace.gd`) and the World Setup dialog is `shell/new_world_dialog.gd`. `STATUS.md` carries the re-pointed evidence. Cut 2026-11-29 (Ruling IG); the full text is in `archive/DCC_SHELL_SCOPE_2026-11-29.md` under the same heading.

## Milestone 3 (GUI track): the World Setup dialog — as built (2026-08-18)

A dated as-built record (2026-08-18; `STATUS.md` row DCC-3). The files it cites (`main.gd`, `main.tscn`, the Generate menu) no longer exist: the shell boots `shell/app.tscn`, the stage dialogs live in the WORLD workspace's dock (`shell/workspaces/world_workspace.gd`) and the World Setup dialog is `shell/new_world_dialog.gd`. `STATUS.md` carries the re-pointed evidence. Cut 2026-11-29 (Ruling IG); the full text is in `archive/DCC_SHELL_SCOPE_2026-11-29.md` under the same heading.
