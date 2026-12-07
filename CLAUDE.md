# Cartalith native port — directory instructions

This repository **is** the new repository `DECISIONS.md` §8 describes. It holds
both the port's documentation and its code: `cartalith-native/` is the Cargo
workspace plus the Godot project.

`Cartalith_RC`'s own root `CLAUDE.md` governs `Cartalith Gen1 v*.html` there and
is unrelated to this effort except as the source being ported.

## One place holds state: `cartalith-native/docs/STATUS.md`

Owner decision, 2026-08-31. **`cartalith-native/docs/STATUS.md` is the single
source of truth for progress.** Read it before starting work. Not this file —
which is a map, not a state — and not the document that happens to be open.

| If you want to know | Read | Not |
|---|---|---|
| Is this built? How far along is it? | **`STATUS.md`** | anything else, ever |
| What is left, and where do I go to do it? | **`OUTSTANDING_WORK.md`** — a router, not state. Where it and `STATUS.md` disagree about a status, `STATUS.md` wins | a scope document's own to-do list |
| What did the owner decide? | `DECISIONS.md` (architecture) and `LARGE_ITEM_RULINGS.md` (owner rulings) | re-asking the owner |
| What is this milestone, and why is it shaped that way? | the owning `*_SCOPE.md` | `STATUS.md`, which carries no design |
| What happened, in what order? | **`git log`** | `CHANGELOG.md` |
| Why is this line of Rust written this way? | the retired `archive/CHANGELOG_native_retired.md`, for anything before 2026-08-26 | — |
| **What am I about to get wrong?** (before scheduling a row, pinning a constant, quoting a timing, changing behaviour, declaring green) | **`MISTAKES.md`**'s preflight table | rediscovering it at cost — each `×N` there counts how often this project already has |
| How do I hand this to a fresh session? | **`SESSION_HANDOFF.md`** | a summary written from memory, which is how a stale number enters a new context |

Three rules follow from that, and they are the point of this section:

1. **Scope documents define milestones; they do not track them.** Their status
   columns and done/not-started markers were removed on 2026-08-31 and replaced
   with a pointer here. If you find one that still claims a status, it is a
   leftover — treat it as stale and fix it rather than believe it.
2. **The port's `CHANGELOG.md` is retired** — frozen and marked, not
   deleted (formerly in `cartalith-native/docs/`, archived 2026-11-29 as `archive/CHANGELOG_native_retired.md`). Its last entry is 2026-08-26; it was retired 2026-08-31. Append
   nothing to it; trust nothing in it as current. Its own header says the rest.
3. **Update `STATUS.md` in the same change that changes its answer.** Recording
   a status anywhere else is the regression this decision exists to prevent.

**A document's claim about itself is a claim, not evidence.** This is not
theoretical here: the audit behind this decision found `STATUS.md` asserting
landmark generation was unbuilt on the day a 3 730-line implementation of it
shipped, and `ROADMAP.md` filing the same subsystem as "not scheduled, no code
written". **Verify status against the code and say what you opened.** Prefer
naming a symbol to citing a line number — line numbers in this repository have
drifted inside a single day.

**This file is not exempt, and it is the worst possible place to keep a moving
number**: it auto-loads into every session, so a stale figure here reaches every
context at once. It has been caught carrying stale state again and again — the
UI hold asserted for five days after it was lifted (caught by `archive/PARITY_AUDIT.md`),
the DCC shell replacement described as "underway" through several more stages,
the crate count wrong, urban morphology called *"the project's largest block of
unbuilt work"* for nine days after its milestones closed (`9e79e52`,
2026-09-03), and `EXPORT_SCOPE.md` described as shelved for seventeen days after
the owner un-shelved it. So its rows route; they do not report progress.
Standing decisions belong here; how far anything has got does not.

## Read `MISTAKES.md` at the start of every session

**Owner instruction, 2026-09-03.** `MISTAKES.md` at the repository root is a
**preemptive** file, not a log — its point is that the mistake is not made a
second time. It opens with a **preflight table keyed to what you are about to
do**: scan the left column, and if a row matches your next action, apply its
rule before you start. The entries beneath it exist only to explain why each
rule is there, and each is a mistake that actually shipped into this tree.
Several carry a `×N`, which is the best available guide to what will go wrong
next.

Three obligations, and they are cheap:

1. **Read the preflight table when the session starts, and again whenever you
   are about to schedule a row, pin a constant, quote a timing, change
   behaviour, or declare the work green.** It has outgrown one screen; scan the
   whole left column against what you are about to do anyway — choosing rows
   from memory is its own entry, and it missed the rows that then bit.
2. **Put its rules in every agent brief.** The recurring ones — never encode "no
   value" as a plausible value; never assert a constant against itself; re-open
   a backlog row at its symbol before believing it; `cargo test` cannot see a
   broken shell — are the ones that keep recurring precisely because a fresh
   agent does not know them.
3. **Add an entry after a confirmed mistake or a user correction**, merging into
   an existing entry rather than duplicating it. Do not record transient tool
   failures or unverified guesses.

`STATUS.md` answers *what state is this in*; `OUTSTANDING_WORK.md` answers *what
is left*; **`MISTAKES.md` answers *what goes wrong here, and how to not do it
again*.** It is the cheapest of the three to read and the most expensive to
have skipped.

## Read `README.md` next

It carries the crate layout, the reading order and the working discipline. This
file exists to load automatically and state the constraints below; it does not
replace reading `README.md`, `DECISIONS.md` and `ARCHITECTURE.md` properly.

## Constraints

- **Hard rules are enforced, not just written** (owner, 2026-11-29). `.claude/settings.json` runs `.claude/hooks/guard.py` before every Bash, PowerShell, edit and agent call: it refuses git stash, force-push, pushes to other branches, bulk or `.import`/`.uid`/`project.godot` staging, edits in `reference/`, `html/` or the retired CHANGELOG, changes to owner saves, `timeout`, killing Godot by name, device uninstall or clear, and drive-wide searches. It appends `.claude/hooks/agent_rules.md` to every agent brief, and it sets each agent's cap, model and effort from `.claude/hooks/budget_policy.json`: it paces toward 92 % of each 5-hour window (more agents when behind, fewer when ahead, one last Sonnet from 90 %, none from 95 %), tightens the weekly figure from 95 % (stop at 98 %), picks model and effort per task kind from Anthropic's published coding data (build work Opus medium, verify or re-run Opus high, small, docs or read-only rows Sonnet high, searches Haiku; Sonnet capped at high; `OPUS-REQUIRED` keeps Opus), and refuses new Fable agents unless the brief carries `FABLE-ALLOWED` (owner, 2026-11-30: only for the codebase refactor and world-scale terrain, owner 2026-12-06; everything else, including lake basins, multi-ridge belts and town placement, runs on Opus at xhigh effort or as an Ultracode workflow where it needs one). Hard rules live in `.claude/hooks/guard_rules.json`; the status line (`status.py`) shows the reading; `ledger.py` counts running agents. The engine is the reusable pack in `tools/budget-guard/` (also installed for every project in `~/.claude/budget-guard/`); this project carries its own copy, so the global one steps aside. Change a rule in those files, not in a brief.

- **`reference/` holds frozen snapshots. Do not edit any of them.** Re-freezing
  to a newer version is fine — regenerate the index in the same pass, so a
  snapshot and its index never drift.

  - **`Cartalith Gen1 v2.10.html`**, indexed by `FUNCTION_INDEX.md`. **Every
    line range in every scope document resolves against this file.** Do not
    delete it: that is why the v2.11 freeze added a file instead of replacing
    one.
  - **`Cartalith Gen1 v2.11.html`**, indexed by `FUNCTION_INDEX_v2.11.md` —
    read this one when you are reading the reference. It is a byte copy of the
    v2.11 the owner committed at this repository's root on 2026-08-26
    (`4b2c95a`, `b576d56`), which stays there too.
  - **`Cartalith v2.71 DCC test.html`** — the DCC line's v2.71, which the port
    follows (Ruling AP), copied byte for byte from `Cartalith_RC` (`ed6b3d9`) on
    2026-11-01 at the owner's request (*"Just copy it into the reference
    folder"*). Its function index and its drift file are open lines in
    `OUTSTANDING_WORK.md` (Discipline); until they exist, follow line ranges into v2.10 as above.
  - **`REFERENCE_DRIFT_v2.10_to_v2.11.md`** — at the repository root, not in
    `reference/` — maps between them: the exact line-offset segments, the 14
    functions added, and the changes that carry porting consequences. Follow a
    scope document's citation into v2.10, or offset it with that table — do not
    guess which file a line number means.

- **The source has moved far past both snapshots, and the line to follow is
  decided.** `Cartalith_RC` forked at v2.22 into a mainline and a DCC line;
  every engine change from v2.25 on exists only on the DCC line. **The port
  follows the DCC line** (owner, Ruling AP, 2026-09-23, `LARGE_ITEM_RULINGS.md`).
  `RC_ENGINE_CHANGES.md` specifies the interval change by change; it was routed
  as §2.9 of `archive/OUTSTANDING_WORK_ARCHIVE_2026-11-22.md`, the re-freeze as §2.8 there; the
  open lines are in `OUTSTANDING_WORK.md`. How far
  behind the snapshots are, and how much of the interval is already ported, are
  moving answers — read them there and in `STATUS.md`, do not assume either way,
  and **do not record them in this file**; that is exactly the second-source
  habit the section above forbids.
- **Do not deviate from `DECISIONS.md` silently.** Architecture decided before
  code exists sometimes needs revision. Raise it, then record the new reasoning —
  the same way the *HTML project's own* CHANGELOG — a different file, in
  `Cartalith_RC`, not the retired one here — discloses every re-baseline.
  §7a through §7q were all added that way.
- **Expect these documents — this one included — to age, and say so when they
  have.** Godot versions, gdext maturity and crate specifics all move. Re-verify
  rather than trusting a version number or a count written here.
- **The UI hold is lifted** (owner, 2026-08-18, later the same day it was
  called — see the top of `DCC_SHELL_SCOPE.md` for the exact wording and
  scope). That is a standing decision, so it belongs here. **How far the DCC
  shell replacement has actually got does not — read `STATUS.md`.**

## Three naming hazards

1. **`docs/` was the *source project's* documentation, not this port's.** It is archived whole as
   `archive/source-project-docs/` (2026-11-29). Its unified tool plan and roadmap
   (`archive/source-project-docs/UNIFIED_TOOL_PLAN.md`, `archive/source-project-docs/ROADMAP.md`) collide by name with
   the port's documents of the same name and entirely different content (the port's tool plan is archived too, as
   `archive/UNIFIED_TOOL_PLAN.md`). An unqualified `ROADMAP.md` means **the one at the repository root**; an
   old citation of `docs/X` means `archive/source-project-docs/X`. See `archive/source-project-docs/README.md`.
2. **Three locations were called "docs"**: the source project's `docs/` (now `archive/source-project-docs/`),
   `cartalith-native/docs/` (this port's `STATUS.md` and `evidence/`), and the design project's own `docs/`-rooted
   convention that `UI_SHELL_DESIGN.md` was imported with (`docs/ANDROID_UI_SPEC.md`, `docs/DCC_SHELL_SPEC.md` name
   files in the owner's design project, not this repository).
3. **Two files are called `CHANGELOG.md`**, and they retired differently. The source project's, in `Cartalith_RC`, is
   live and is what most citations in the archived source docs and in the porting-discipline skill mean. This port's,
   formerly in `cartalith-native/docs/`, is retired and archived as `archive/CHANGELOG_native_retired.md`. A
   bare "CHANGELOG" in a Rust source comment here almost always means the second, cited for a historical disclosure —
   which is still a valid thing to cite.

## Contents

A routing table: each row says what a document *is*, never how far its work has
got. Status for everything below is in `STATUS.md`. **Since 2026-11-29 (Ruling IG) it lists only documents that describe the
current app**; everything else is in `archive/` (one row below), and a name that is not at the root is there.

| Path | What it is |
|---|---|
| **Start here** | |
| `MISTAKES.md` | **read at session start** — every confirmed mistake, its root cause, the rule, and how to verify. Owner instruction, 2026-09-03 |
| `SESSION_HANDOFF.md` | **paste this to start a new session** — the standing goal, the skills, the lanes-plus-a-verifier method, and the commands that derive current state. Deliberately carries no counts, hash or test total |
| `README.md` | crates, reading order, discipline (status is `STATUS.md`'s) |
| `OUTSTANDING_WORK.md` | **what is left, and only that** — rebuilt lean 2026-11-22: the owner's next-in-order list, open work by area (one line each: what is left, owner, symbol), blocked, held by the owner, and owner questions still owed. A router, not state; it must never grow a "done" column — a finished line is deleted and recorded in `STATUS.md` |
| `LARGE_ITEM_RULINGS.md` | every owner ruling, dated — decisions, never status. Cite a ruling rather than re-asking the owner |
| `DECISIONS.md` | every architectural choice, what it beat, and why |
| `ARCHITECTURE.md` | the Rust↔Godot split and crate layout |
| `ROADMAP.md` | the phases (0-6; Phase 6 is the story and tracking layer) and the render-target section |
| **Porting method and references** | |
| `PARITY_TESTING.md` | golden-value testing against the JS engine |
| `JS_SEMANTICS_AUDIT.md` | **read before porting** — every place V8 and Rust disagree about a floating-point operation, and the `cartalith-jsmath` helper that answers each |
| `PROVENANCE.md` | sources, algorithms, formats; what must be hand-ported |
| `SAVEFILE_COMPAT.md` | the `.zip` format, verified against live code |
| `REFERENCE_DRIFT_v2.10_to_v2.11.md` | the line-offset map between the two frozen snapshots (see Constraints) |
| `PERFORMANCE_BENCHMARKS.md` | compute-configuration benchmarks at 2048² and 8192², measured on this machine and judged on smoothness, not throughput |
| `TOOLCHAIN.md` | setup, in order |
| `REFERENCES.md` | external libraries and projects |
| `SKILLS.md` | which skills to install, vendored or not, and why |
| **Scope documents** — one per subsystem. They **define** milestones and hold the design reasoning | |
| `MILITARY_MANPOWER_SCOPE.md` | standing/field/emergency armies and war duration, from five variables — carries the owner's supplied specification **verbatim**, since the reference has no model to check it against |
| `ECOLOGICAL_ARMY_TERM_SCOPE.md` | **a scope of 2026-10-25 for the owner**: why a faction whose land feeds more people than it holds pays a standing army larger than its field army (the military manpower model's budget was linear in `ecological_factor`, and the levy and field army never read it; the owner's answer is Ruling DE). It reproduces the failing readings on the 20 FH-R2 harness worlds and names the factions, reviews the cited evidence on how food, foraging and supply bounded pre-modern armies, and proposes three candidate terms (realised-surplus budget, forage term on the field army, restated bar), each measured. Also: the `DECISIONS.md` §7p re-baseline plan, milestones EA-0…EA-2 with numeric bars, and owner questions with defaults. It records a separate industrial-levy defect as out of scope. No status column |
| `URBAN_MORPHOLOGY_SCOPE.md` | Phase 5 — settlement layout, milestones 1-17 and their reasoning |
| `RIVER_REALISM_SCOPE.md` | **research and a scope of 2026-11-12**, from the owner's request that rivers look more realistic and subtle, with a width that matches volume, waterfalls, where rivers start and water that accumulates for a lake: what ships read at the symbols (on a whole-world map every river draws at `channel_disc`'s 0.5-cell floor; colour is a Strahler palette; lakes fill to the spill with no budget; waterfalls are a landmark pick whose lithology term is gated on `geology_processes`, off in the app), the cited hydraulic geometry (`w ∝ Q^0.5`), channel-head, lake-balance and knickpoint literature with evidence tags, eight proposals RR-1…RR-8 each marked render-only or §7p generation with bars at x1/x4/x16/x64, milestones RR-0…RR-9, risks and six owner questions with defaults. Frames in `cartalith-native/docs/evidence/river-realism-2026-11-12/`. No status column |
| `EDITING_TOOLS_SCOPE.md` | the PhotoCraft/MapTiler-inspired editing tools in the owner's order D, C, E, F (Ruling BZ): the brush engine, per-layer adjustment stacks, colour management and the Look control, as milestones ET-D1 to ET-F3 with acceptance and owner questions |
| `COLOUR_PAINT_SCOPE.md` | Ruling CN's non-destructive colour paint in `CARTO ▸ Colours`: vector marks in map kilometres (strokes and filled areas), Replace / Colour / Multiply applied to the material colour before the light so relief survives, per-mark land-only (crater lakes), composited in screen, tiles and export, the `appearance_paint.json` slot, undo, phone forms and the click-seeded fill helper, as milestones CP-1…CP-7 with measured bars and owner questions; primary case "paint the inside of a volcano red" |
| `GEOLOGY_FIRST_SCOPE.md` | Ruling BH: a pre-erosion lithology model (rock types from tectonic setting, volcanism and deposition, each with a cited or labelled strength, erodibility, critical slope, glacial erodibility, cliff retreat, solubility, permeability and jointing), an explicit caprock-over-substrate column, the reordered stage graph, each landform process's rock-dependent formula, a two-arm measurement with numeric bars, the re-baseline plan (RV-1's pin precedent), milestones GF-0…GF-7, owner questions, and the inputs Ruling BG's landslips take from it |
| `GPU_LAYER_INTEGRATION_SCOPE.md` | per-layer GPU work, 9 milestones |
| `GPU_STREAM_POWER_SCOPE.md` | stream-power erosion on the GPU as an algorithm change, not a port (Ruling AZ): the kernel's phases read at their symbols, the finding that fill order is only a topological order, a candidate parallel algorithm per serial phase with citations, the principled-equivalence bar and how it is measured, milestones SP-G0-SP-G6 opening with a measurement go/no-go, and owner questions |
| `MEMORY_OPTIMIZATION_SCOPE.md` | the measured memory pass |
| `LOD_DETAIL_SCOPE.md` | scale-dependent terrain detail toward the owner's Aletsch target (Ruling K): milestones LOD-D0 to D6 — zoom-sweep harness, the `renderBiomeTileRGBA` port, colour tiles, no-popping morph, ice and snow from existing fields, scale-aware shading and hydrology, off-main-thread synthesis — and its owner questions with defaults |
| `3D_VIEWPORT_SCOPE.md` | the navigable 3D view as a vertex mesh over the existing raster (owner, 2026-10-18: *"Maybe 3D should be done with vertices"*): the interpretations considered, the research's three questions answered against the code and new measurements, the design (heights from the 2D tile builder, a CDLOD quadtree morphed by EF-9's `L(x)`, the colour drape, picking, camera-relative precision), a measured capability gate with named tiers, milestones 3D-0 to 3D-8 with numeric bars, and owner questions. Approved by the owner (Ruling CS, 2026-10-19), recorded as `DECISIONS.md` §4a beside §4 |
| `ANDROID_BUILD_SCOPE.md` | Android toolchain and the real device passes |
| `GENERATION_PARAMETERS.md` | every exposed generation parameter and its API |
| `HEIGHT_DISTRIBUTION_SCOPE.md` | the height-distribution scope behind Rulings IH and II: land heights toward Earth's hypsometric curve by a monotone remap (H1), plateaus in orogen belts protected, measurements, milestones HD-0 to HD-4 and owner questions. Defines, does not track |
| `LANDMARK_GENERATION_SCOPE.md` | causally-placed landmarks: the inventory of what this engine already had for it (a golden-verified mountain-pass corridor detector, a TPI-equivalent buried inside the 2D renderer's AO, 15 mineral resources), the Category A/B/C rule carried forward as binding, nine milestones, and its owner questions |
| `MAP_CONTEXT_SCOPE.md` | **a proposal of 2026-09-25, scheduled by the owner 2026-09-26** (`archive/OUTSTANDING_WORK_ARCHIVE_2026-11-22.md` §2.12): the right-click context card, an 8-slot tool ring per domain, and their tablet and phone forms. Five owner forks; F1 settles a gesture collision between `spec/06-phone.md` (long-press = sample pin) and the shipped code (long-press = context menu). Interactive prototype in `design/map-context-2026-09-25/` |
| `CUSTOM_QUICK_BAR_SCOPE.md` | **a proposal of 2026-10-25** from the owner's request for a user-adaptable top bar (*"a quick button to access the planner, or the vault"*, and *"an llm button under the cartwheel as soon as an api/llm has been added"*): what the measurement quick buttons, brush strip, `CommandIndex`, `DccSettings` and the 8-slot ring are at their symbols, a pin as a pointer into the command index (`pin_key`, never a second implementation), per-user `[quick_bar]` storage kept out of world saves, a customise window, a ring dock under the cartwheel plus shared sub-rings (compass untouched), the conditional Assistant chip, desktop/tablet/phone forms with 44 px floors and overflow, milestones CQ-0 to CQ-8 with numeric bars, risks and eleven owner questions with defaults. Delivers part of `MAP_CONTEXT_SCOPE.md` fork F5 if the owner agrees. No status column |
| `EXPORT_SCOPE.md` | 16K/32K single-image export. Shelved by the owner 2026-08-25, un-shelved 2026-09-06 (ruling 15; PNG by ruling 26) and resumed by Ruling AP 2026-09-23 — its header carries the current scope. Keeps the findings: the reference's own bake draws terrain and nothing else, the measured gaps in today's export, a banded renderer prototyped and measured byte-identical before being reverted (the prose is its only surviving artefact), and the codec survey |
| **UI and design** | |
| `DESIGN_HANDOFF.md` | **give this to a designer.** Everything needed to produce a buildable GUI: the resolved tokens, the frame geometry for all three shells, the widget inventory a design must map onto, what does not exist, and the six rules learned expensively |
| `UI_SHELL_DESIGN.md` | the DCC shell's rule set (owner-supplied) |
| `DCC_SHELL_SCOPE.md` | how that shell maps onto the port — **carries the (lifted) UI hold notice and the which-canvas-wins ruling** |
| `DCC_SHELL_SPEC.md` | the DCC shell implementation spec, imported from the owner's design project; records its conflicts with the real product rather than resolving them silently |
| `ANDROID_UI_SPEC.md` | the phone's per-screen inventory against `design/Cartalith-Android-2026-09-07.dc.html` |
| `TABLET_UI_SPEC.md` | the tablet canvas inventoried against the shipped shell — read its 2026-09-07 correction first: its original "inventory only, adoption undecided" framing was wrong |
| `JOURNEY_PLANNER_SPEC.md` | the journey planner rebuilt on the DCC shell — every v2.10 field and computation kept, only layout changes |
| `TRAVEL_LIBRARY_SPEC.md` | `Data ▸ Travel library` — an addition to the DCC GUI, not in v2.10 |
| **Direction and research** — inputs, not plans | |
| `RC_ENGINE_CHANGES.md` | **the source engine's simulation/generation changes after the freeze, from v2.11 on, as a porting spec** — the function and constant each change lives in, why each number is that number, which harness verified it. Claims nothing about port status. Read first: its fork note; §7's cross-cutting calibration rules; and §8's heading before appending to it (§8.1 moves generated output, §8.2 is adjacent). It names **defects a faithful port inherits** — among them §6s.4's corner-only water test, §6r.5's unbounded retry loop, and v2.68's never-drawn `field`/`pasture` details — and **builds a port should not make**, such as §6m.4's reverted digging pass and v2.68's furrow hatching. Read those sections whatever you decide about the feature |
| `VISION.md` | the owner's target render, with an honest gap assessment |
| `RENDER_TARGET_GAP_ASSESSMENT_2026-10-17.md` | the second target (a photoreal map render, 2026-10-17) measured against the shipped renderer at several zoom levels: gaps, root causes, ten ranked gaps and owner questions. Findings only; carries the standing requirement that zoom gains detail at every level |
| `MOBILE_SHELL_PROPOSAL.md` | **a proposal of 2026-10-31** (interactive mockup in `design/mobile-shell-2026-10-31/`, live as a claude.ai Design canvas): the phone and tablet shells re-laid out in dp from the window size, from a 360 dp phone to 4K. It covers the faults read at the symbols (CIVIL has no phone tab; CARTO and most of WORLD's dock have one door; the form factor is decided once at boot from aspect ratio, and the phone UI is scaled by short side ÷ 412), a domain tab that switches WORLD · CIVIL · CARTO on hold or swipe, MENU mirroring the eight desktop menus row for row (the PC bar keeps its eight menus; Ruling DY renamed World to Records), STORY, the tool strip, the context card, the 520 dp tablet docking rule, UI scale, New World kept as shipped plus auto-populate, the input table, measured touch targets and contrast, a code mapping, the adaptable quick bar and the tablet cartwheel per form factor (§2.4, a phone side drawer added), milestones MS-1…MS-11 and owner questions Q1–Q13, all answered (Rulings DT, DU, DX, DY). Code inventories in `cartalith-native/docs/evidence/mobile-shell-2026-10-31/`. No status column |
| `MOBILE_SHELL_MS1_SPEC.md` | **the build specification for the mobile shell's MS-1** (Ruling DV, 2026-10-31, documentation only): one classifier over the window's size in dp; the density source, measured first on the 6T (the tree carries three figures for it); the phone keeping its own multiplier while the tablet takes the viewport's content scale; live re-classification with hysteresis; a class change without a restart through one mount path shared with boot; UI scale; `--density` for probes. Stages S0…S5, numeric bars B1…B10, risks, and owner questions MQ-1…MQ-5, all answered by Ruling DY (MQ-5: open windows are re-presented in place). It records that the owner's 900 dp phone/tablet line (`design/dcc-environment-2026-08-31/BUILD_ANSWERS.md` §2.3) was missing from `LARGE_ITEM_RULINGS.md`; Ruling EG later made that line the rule. Defines, does not track |
| `ASSISTANT_ACTIONS_PROPOSAL.md` | **a proposal of 2026-10-31**, from the owner's question how to make "any and all available actions" reachable by the assistant without burying the model in tokens: what the assistant has today read at the symbols (13 Rust-declared tools, a per-turn router with `MAX_TURNS` 5, scoped buttons choosing the tool list, a Commands worst case near the 8 192 local window, no request-size guard), the cited field evidence (Anthropic and OpenAI deferral are hosted-only; local servers have none; RAG-MCP), and the answer: progressive disclosure over one generated action catalogue (`list_actions` to browse by type, `search_actions`, `describe_action`, `propose_actions`, a ~200-token capability map, the scoped buttons as action packs, pre-retrieval for local models), executed through the click paths with grouped undo. Consistent with Ruling DI P4. Milestones AC-0…AC-7 and owner questions AQ1–AQ6; the design approved and every question answered by Ruling DW. AC-0's measurement tools, tasks and report are in `cartalith-native/docs/evidence/assistant-actions-ac0-2026-10-31/`. No status column |
| `VAULT_EDITOR_PROPOSAL.md` | **a proposal of 2026-10-31** for the vault's note editor and its links on desktop, tablet and phone, from the owner's request that it "comes close to any regular markdown editor": what ships read at the symbols (no rendered link can be followed, the `[[ ]]` picker is unfiltered, no rename, no autosave, the phone toolbar is not docked to the keyboard), the baseline of nine regular editors with sources, the design (notes open in Write, with Preview a toggle, per Ruling DY; coloured Write, Split, three kinds of link, `[[` suggestions over notes, headings and map entities, peek, backlinks with one-click linking, rename with link rewriting, autosave with a conflict banner and a session undo back to the note as first opened, chronos blocks as a timeline that moves the map's), the Godot mapping, the Rust crate upgrade, milestones VE-0…VE-9 and owner questions VQ1…VQ7, all answered by Ruling DY. Built into the mobile mockup. No status column |
| `STORY_MENUS_PROPOSAL.md` | **a proposal of 2026-10-17** (mock in `design/story-menus-2026-10-17/`): the menu and rail restructure for story plotting and world tracking (Data → World, a Story menu, Export presets, Session mode), audited against what the engine really backs; milestones SM-1…SM-7 and owner questions. Routed from `ROADMAP.md` Phase 6; no status column |
| `ASSET_PACK_TOOLS_PROPOSAL.md` | **a proposal of 2026-10-18** (captures in `cartalith-native/docs/evidence/asset-library-2026-10-18/`): tools for refining an existing asset pack. It audits at the symbols what the library, slicer, menus and map draw today, ranks the refinement gaps, compares Dungeondraft's and Wonderdraft's published pack layouts, and proposes milestones AP-1…AP-9 and owner questions. Routed from `ROADMAP.md` Phase 4; no status column. Its §9 adds line-art conversion (AP-10) |
| `LLM_ASSISTANT_SCOPE.md` | **the scope for the optional LLM assistant** (Rulings DC and DD, 2026-10-25): off by default and never on the generation path; hybrid transport (Rust protocol crate over Godot `HTTPClient`); milestones LLM-0 to LLM-10 with numeric bars, grouped undo ahead of any command or edit action, security bars (zero sockets when off, key never in save/log/export, hostile-string corpus), desktop/tablet/phone forms, the settings list and risks. Defines, does not track |
| `RAG_KNOWLEDGE_BASE_RESEARCH.md` | **retrieval (RAG) over the Vault and the world's own data as a knowledge base for the assistant** (Ruling DM, 2026-10-26, build decided): a taxonomy of fourteen RAG types with the verdict for this corpus of many invented names, evidence-tagged (Anthropic's contextual-retrieval figures checked, vendor evidence marked); what the Vault code provides at its symbols; world entities rendered as documents from the engine's getters; local building blocks with licences; the staged design (step 1 BM25 over both sources with free contextual headers, link and relation expansion, `search_knowledge`/`read_source`/`related_sources` tools plus app-side pre-retrieval, source-labelled citations, authority rule), privacy, determinism and exclusion rules, an evaluation plan, milestones RK-0 to RK-11 with numeric bars and owner questions K1-K10. Defines, does not track |
| `POPOUT_WINDOWS_SCOPE.md` | **research and scope, 2026-10-26**, from the owner question about popping the planner and civilisation screens out to a second monitor: how the shell builds its windows (embedded `AcceptDialog`s; the planner swaps the main view), verified Godot multi-window facts (`force_native`, `current_screen`, `FEATURE_SUBWINDOWS`), the busy-overlay and accelerator hazards, a default-off setting with a roster pilot then the planner, milestones PW-0 to PW-6 with numeric bars and owner questions. No status column; routed from `archive/OUTSTANDING_WORK_ARCHIVE_2026-11-22.md` §2.10 |
| `SMALL_LLM_ADDON_RESEARCH.md` | **research and proposal, 2026-10-26**, from the owner idea of a very small Cartalith-tailored model shipped as a separate add-on with no Ollama: embedded runtimes compared (llama.cpp sidecar or binding, candle, mistral.rs), 1-4B base models and their licences, a synthetic-data fine-tuning plan using the LLM-6c report, size and speed estimates for the owner's machine and phones, packaging against the parameter catalogue, milestones SL-0 to SL-7 with a go/no-go gate and owner questions. Licences are cited or recalled, to be confirmed. No status column; routed from `OUTSTANDING_WORK.md` |
| `VOLCANO_APPEARANCE_RESEARCH.md` | **agent-produced 2026-10-19**, from the owner note above: what determines volcano shape, size and colour (cited sources, evidence-tagged), what the engine models today read at its symbols, a type x age x activity x climate classification with a palette table, milestones VA-0 to VA-7 with bars at x1/x4/x16/x64 and nine owner questions with defaults. Research, not a scope; no status column |
| `STYLUS_HAPTICS_RESEARCH.md` | **agent-produced 2026-11-01; fact-checked, and a second copy's supplement verified and merged, 2026-11-02**, from the owner's request that the OnePlus Pad 3's stylus and its haptics be "fully utilised" so the terrain's relief can be "felt", scoped by the owner to the Godot version: the Pad 3's panel and its layout class at any density; whether its body has a vibration motor at all (§1.4, unresolved; one `adb` command settles it); the OnePlus Stylo 2 (no barrel button, a motor only OnePlus's service drives, whether its double-tap sends a key unmeasured); Android's input and haptic APIs by level; what Godot 4.7.2's Android port passes to scripts and drops (source read); the Android preset's missing VIBRATE permission, which silences every shipped haptic; app practice (Krita, Infinite Painter, Procreate, Drawpile); a relief design that ticks on the drawn contours, with a fallback ladder; milestones SH-0…SH-12 and owner questions Q1–Q13 with defaults. AI-written sources are named and not used as evidence. Research, not a scope; no status column |
| `FH_R2_PLAN.md` | the research read and re-baseline plan for custom religions with real attributes (Ruling CF item 5); later pointers inside it route to `STATUS.md`. No status column |
| `HARDWARE_ACCELERATION.md` | owner-supplied GPU architecture, annotated with a major scope correction |
| `research/lod extra info.md` | owner-supplied 2026-09-12 — moved 2026-11-29 from the source project's `docs/research/` (archived) to `research/`, since it targets this port's Rust renderer. Scale-dependent terrain detail: a multiresolution pyramid, LOD by physical scale rather than GUI zoom, no popping, terrain-derived snow/rock/glacier/hydrology, citing the clipmap/CDLOD literature. **Its crate names are not this workspace's** (`cartalith-grid`, `-compute`, `-worldgen`, `-cartograph`, `-render`, `-logistics`, `-project`, `-types` do not exist). `LOD_DETAIL_SCOPE.md` turns it into milestones — read that first |
| `MAP_STYLE_RESEARCH.md` | agent-produced 2026-09-27, from the owner's "research map graphic styles" request — the render workspace's full style/look/ramp/NPR vocabulary read at its symbols, 19 real cartographic and illustrative styles catalogued with citations, each mapped onto that vocabulary as buildable today / needs a small addition / needs a new technique, eight ranked concrete preset proposals, and owner questions with defaults. Research, not a scope; carries no status column |
| `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` | owner-requested 2026-09-20 — a hard, numbered acceptance bar ("always correctly detailed, no pixelated/square artifacts, no matter the zoom") for real river and mountain detail on zoom without upsampling; raster stays the simulation substrate, deliberately not a vertex/TIN replacement. EF-0…EF-9 propose a multi-resolution refinement primitive, local hydrology re-accumulation for real tributaries, a generalised vector layer and a tile structure. **EF-7 is Ruling N** (`LARGE_ITEM_RULINGS.md`): settlement siting may change to use real river/coast geometry, gated on staying a term inside the existing suitability ranking, not a bypass. Research and a proposed design, **not a scope** |
| **Added 2026-11-16 and later (routing only)** | |
| `WORLD_SCALE_TERRAIN_PLAN.md` | the world-scale terrain plan: the emboss diagnosis, Ruling FG, the ZR-0 no-go, 16k-32k tiled two-level design, storage, two save types, cut-out regeneration, cheaper methods, GPU rule. Parked behind the refactor by the owner |
| `WORLD_EMBOSS_FINDINGS_2026-11-15.md` | findings: why a wide world's terrain detail embossed uniformly (render terms tied to the base grid), with bars B1-B8 |
| `ZOOM_REFINEMENT_SCOPE.md` | per-tile zoom refinement generated once and cached: inventory, design, ZR milestones; ZR-0 measured no-go (its §8) |
| `TERRAIN_COMPUTE_METHODS_RESEARCH.md` | sources for cheaper terrain computations at equal fidelity (erosion, fills, climate, amplification, storage, GPU determinism), with licences and exact-vs-§7p verdicts |
| `CODEBASE_REFACTOR_PROPOSAL.md` | the inventory-and-refactor plan: rules, proof gates, agent roles and ready prompts; scheduled after the current list |
| `CODEBASE_INVENTORY.md` | the refactor's R0 inventory: crate graph, per-crate modules, §7p switches read, harnesses, the similarity table, the shell's scripts and menus |
| `STYLO2_PEN_PROPOSAL.md` | the OnePlus Stylo 2 pen integration proposal (the Kotlin plugin design behind Ruling EK) |
| `DELTA_GEOMETRY_RESEARCH.md` | research on river delta geometry for the river realism work |
| `CHRONOS_TIMELINE_DESIGN.md` | the design for Ruling GD (2026-11-17): the inventory of every dated item, one `TimelineItem` read model feeding the year strip with Item/Kind/Faction filters, a consolidated view compared against the chronos timeline as the primary timeline (recommends the view), recognising vault timelines and the per-timeline prompt (link, import, keep, ignore), saves, forms, milestones CT-0…CT-9, owner questions. Defines, does not track |
| `TOWN_LAYOUT_SAVE_SCOPE.md` | Ruling GZ's scope (2026-11-22): what a town layout is and every input it depends on (read at the symbols, including the world's rasters and roads and the generator's code), measured encoded sizes on 64 census towns, the four pieces (recipe with `URBAN_RULES_VERSION` and a fixture-hash guard, fingerprint, 0.1 m delta-coded frozen geometry, pin anchors with re-attach), triggers including the timeline question, the `entities/town_layouts.json` save rules, desktop/tablet/phone forms, milestones TL-0…TL-8 with numeric bars, risks, owner questions Q1-Q11 with defaults. Defines, does not track |
| `COASTAL_SETBACK_RESEARCH.md` | research and a proposed rule (2026-11-23, from the owner's answer to the Ruling FK leftovers row): why coastal towns sat back from the shore (raiding, storms, cliffs, marsh, silting) and the paired port-plus-town pattern with cited, tagged examples and distances, walking-distance limits, when towns sit on the water; rivers set back only from a floodplain (the HG/HM/HN bank rule stays the default); the engine's siting, harbour and bank-site symbols and data; a layout-only setback (core on hazard-free ground, quay or landing at the water), the restated FK bar, bars at x1/x4/x16, two §7p switches, milestones CS-0…CS-7 and owner questions. Defines, does not track |
| `CULTURAL_LANDMARKS_DESIGN.md` | Ruling IU item 10's design for the four cultural landmark kinds still `buildable: false` (2026-12-05, for the owner's approval): what the civ data holds at the symbols and the five small additions needed (settlement tier, faction, founding year; faction culture and a custom religion's axes; a battle's sides and who held the field; the placements-so-far handed to one kind; one pin icon), then per kind who raises it and why there, how many, spacing, how it is told apart, its name, what it records, its icon and defaults: Temple (an extra-urban sanctuary per patron city, three siting modes), Tomb (a generated founder, flagged, beside a road out of a city), Monument (a past drawn battle with a recorded holder of the field, never an outcome model), Pilgrimage site (a sacred landmark promoted per faith by pilgrim gravity). Milestones CL-0…CL-5 with bars and owner questions Q1-Q11 with defaults. Defines, does not track |
| `HEIGHT_DISTRIBUTION_SCOPE.md` | Ruling IE item 2's scope (2026-11-29): why raising the peak lifts all land (`peak_m` scales every land metre), today's hypsometry measured against Earth's (recalled, labelled), where the distribution comes from at its symbols, six candidate methods (a monotone land remap, histogram specification, metres-only, source-level plains, more erosion, a plateau-warmth climate term) with what each moves, milestones HD-0…HD-5 with bars, risks and owner questions with defaults. Defines, does not track |
| `FEATURES.md` | a user-facing feature list of the native app (2026-11-23, owner request), by domain (WORLD, CIVIL, CARTO, Records and Vault, the Assistant, Platform), with platform tags, what sets it apart, an unverified list, a short "Not yet" and an appendix of the symbols each feature was checked at. A dated cut: `STATUS.md` wins |
| `RUSTGIS_STUDY.md` | research of 2026-12-05 (owner request): `opengeos/RustGIS` (Apache-2.0, reusable with attribution) and `opengeos/richdem-rs` (GPL-3.0-only, an oracle only) read against our symbols, each capability with a reuse / learn / skip verdict, effort and the refactor family or row it belongs to: line-following labels and placement, latitude-aware slope cell size (our `cell_m` is isotropic), the f32 fill-to-flow bug (cannot occur as built), block-at-a-time rasters, PDF and SVG export, crate layering, richdem-rs against our priority flood. Evidence-tagged (read at source vs inferred). No status column; the follow-up rows are in `OUTSTANDING_WORK.md` |
| `LABEL_MANAGER_SCOPE.md` | scope of 2026-12-07 for the owner's approval (the owner's request for a Label manager window): one window listing every label by category (settlement, region, continent, lake, river, range, landmark, hand-placed) and by faction, with Locate / Edit / Hide / Reset-or-Delete per row, multi-select and bulk steps; global and per-category style (font, size, colour, halo, case, spacing, italic) stored per world in `annotations/labels.json` with one resolver in Rust; what exists read at the symbols (no single label list, no stable hand-label id, class typography not in the save); exactly what Delete means per kind; five RustGIS Labeling-pane ideas each marked included or later (ten-place grid, line offset, try other places, per-category Lock, two-line wrapping); desktop, tablet and phone forms, a virtualised list, switch-off digests; milestones LM-0…LM-8 with numeric bars, risks, owner questions Q1-Q13 with defaults. Mockup: `design/label-manager-2026-12-07/label-manager.html`. Defines, does not track |
| `PERFORMANCE_TECHNIQUES_RESEARCH.md` | research of 2026-12-07 (owner request, after the cache-padding note): a catalogue of low-level performance techniques with sources, each checked against this codebase at its symbols and marked exact or §7p; a ranked table of the sites where one applies, with effort and before-or-inside the refactor; the ones that do not apply and why; micro and stage measurements on the PC (scratch builds only, no code changed); and the owner-supplied ChatGPT note checked point by point. Evidence in `cartalith-native/docs/evidence/perf-techniques-2026-12-07/`. No status column |
| **Directories** | |
| `cartalith-native/` | the Cargo workspace and the Godot project (`ls cartalith-native/crates` for the crates; `ARCHITECTURE.md` for what each is) |
| `cartalith-native/docs/` | **`STATUS.md`** — the single source of truth for progress, lean since 2026-11-29 (its full old text is `archive/STATUS_2026-11-29.md`). Also `3D_TERRAIN_RENDER_RESEARCH.md` and `evidence/` (5 000+ files; tests read `evidence/assistant-actions-ac0-2026-10-31/tools/tasks.json`, so it never moves) |
| `reference/` | the frozen HTML snapshots: v2.10 and v2.11 with their function indexes, and the DCC line's v2.71 (`Cartalith v2.71 DCC test.html`, copied 2026-11-01; its index is §2.8's) |
| `archive/` | **nothing in it is read by default, and nothing in it is current** (Ruling IG, 2026-11-29). Documents that no longer describe the current app, moved with `git mv` so `git log --follow` keeps their history: dated audits and cuts, closed scopes, proposals and research, the source project's `docs/` tree (`archive/source-project-docs/`), the retired port CHANGELOG (`archive/CHANGELOG_native_retired.md`), `cartalith-native/drafts/` (`archive/drafts/`), superseded design rounds (`archive/design/`), and the frozen full texts of STATUS, the rulings, DECISIONS, MISTAKES and this file (`*_2026-11-29.md`). **A document name that is not at the root is in `archive/`**; `archive/README.md` maps every move |
| `html/` | **a working copy of the source HTML's DCC line**, upgraded in stages to the new shell design at the owner's request (2026-11-01: *"Can we upgrade the layout in the html with the new design?"*, then "A working copy in this repo" and "Everything, staged"): the desktop shell, then the phone and tablet, then the Context modules and the planner window. Each stage is a new `Cartalith v2.NN DCC test.html`, as Cartalith_RC names them, for the owner to move there; its `README.md` says how. Not a frozen snapshot (that is `reference/`), and not this port's code. How far it has got is `STATUS.md`'s answer |
| `design/` | owner-supplied UI mockups and design canvases, imported verbatim: the ones the GUI documents cite as the target, plus the pin-icon and landmark source art (owner answer, Ruling IG). Superseded rounds are in `archive/design/` |
| `skills/` | vendored project skills (installed, with third-party ones, under `.claude/skills/`) |

## Code is annotated for a human auditor (Ruling BK, owner, 2026-09-27)

A standing rule for every change. Every function, module and type gets a doc
comment covering what it does, why, and what it must never do. Every
non-obvious constant names its source: a measurement, a citation, the
reference, or a labelled judgement. Every non-obvious branch or divergence
says why and cites its ruling or commit. Every test says what it protects.
Comments match the code, and a change fixes the prose it makes stale. Put this
in every agent brief, and check it when verifying. Annotating existing code is
its own backlog row (`OUTSTANDING_WORK.md`); it is not part of unrelated
lanes.

## Working rules this port learned the hard way

Recorded here because they are cheap to state and expensive to rediscover; each
came from a real failure, and every one is detailed in the scope document that
found it.

- **When two design canvases disagree, the newer one wins; where none exists,
  derive from the DCC canvases' own vocabulary.** Owner ruling, 2026-08-25 —
  the full statement, and the conflicts it already settles, are at the top of
  `DCC_SHELL_SCOPE.md`. An owner decision is newer than any canvas: `Data ▸
  Conversion` is still drawn in the canvas and was removed by decision on
  2026-08-20, so the canvas is the stale party there, not the shell.
- **Verify a scope document's line ranges against the real reference before
  slicing.** Four consecutive urban milestones found theirs wrong — twice at
  both ends. A start that is too *late* does not fail to parse; it silently
  omits a definition.
- **Golden-matching is necessary and not sufficient.** Mutation-test the
  constants. Shape fixtures to reach the code: quantised where a tie-break hides
  in continuous values, just-below-a-boundary where rounding hides a constant,
  and built from the geometry under test.
- **Watch for silently-empty golden output.** Four subsystems were bitten: a
  slice missing a constant whose consumer swallowed its own exception; host-side
  assignment shadowing `let`-declared reference globals (lexical bindings, not
  `vm` context properties, twice); and an apostrophe in prose defeating a
  comment scanner. Assert non-emptiness and shape explicitly.
- **V8's libm is not Rust's.** `Math.hypot` and `Math.exp` both diverge, and
  both changed real results. Use `cartalith-jsmath`'s `js_hypot` and `js_exp`
  (re-exported as `geom::js_*` in `cartalith-urban`), and `js_min`/`js_max`
  because JS propagates NaN where Rust absorbs it. `JS_SEMANTICS_AUDIT.md` has
  the full catalogue.
- **A stale binary reports a healthy `N passed`.** Re-run every mutation
  survivor in isolation.
- **Only `;` starts a comment in `project.godot`.** A `#`/`##` line is parsed as
  data, and a quote or apostrophe inside one silently swallows every key below
  it to the end of the section. **`godot --headless --import` silently strips
  the file's `;` comments** — including the block that warns about exactly
  this. Registering a new `class_name` needs that import pass — diff
  `project.godot` after running it and restore the comment block if it's gone,
  every time, not just once.
