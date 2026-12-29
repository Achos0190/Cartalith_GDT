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
second time. It opens with a **trigger index** (about 2k tokens: one-line rules
grouped by the action you are about to take, each pointing at its full row),
then the full **preflight table keyed to what you are about to do**: read the
index, open the rows it points at and any whose left column matches your next
action, and apply their rules before you start. The entries beneath it exist only to explain why each
rule is there, and each is a mistake that actually shipped into this tree.
Several carry a `×N`, which is the best available guide to what will go wrong
next.

Three obligations, and they are cheap:

1. **Read the trigger index at the top of `MISTAKES.md` when the session starts,
   and again whenever you are about to schedule a row, pin a constant, quote a
   timing, change behaviour, or declare the work green; then open the full
   preflight rows that match.** The table has outgrown one screen (about 233
   rows), so the index is the finder and the rows are the rules; the index lists
   only the commonest, so for an action in one of its groups also scan the
   table's left column for your verbs — choosing rows from memory is its own
   entry, and it missed the rows that then bit.
2. **Put the rows that match the lane into its brief** (the guard already appends the standing block). The recurring ones — never encode "no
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

- **Hard rules are enforced, not just written** (owner, 2026-11-29). `.claude/settings.json` runs `.claude/hooks/guard.py`
  before every Bash, PowerShell, edit, write and agent call, against `.claude/hooks/guard_rules.json` and
  `.claude/hooks/budget_policy.json`. **Change a rule in those files, not in a brief.** The guard:
  - **refuses** git stash, force-push, pushes to any branch but `main`, `claude/cartalith-rust-godot-setup-lhgtgh`
    (owner, 2026-11-12) and, for the refactor, `claude/codebase-refactor` (owner, 2026-12-21), `reset --hard`, `clean -f`, `checkout -- .`, `commit -a`, bulk or `.import`/`.uid`/`project.godot`
    staging, edits in `reference/`, `html/`, the retired CHANGELOG or `archive/` (except `archive/OUTSTANDING_DONE_LOG.md`),
    anything that changes an owner save, `timeout`, killing Godot by name, a device uninstall or clear, and drive-wide
    searches;
  - **appends `.claude/hooks/agent_rules.md`** to every agent brief, so a brief carries only the lane's own rows from
    `MISTAKES.md`;
  - **sets each agent's cap, model and effort**: it paces toward 92 % of each 5-hour window (more agents when behind,
    fewer when ahead, one last Sonnet from 90 %, none from 95 %), tightens from 95 % weekly and stops at **97 %** (owner,
    2026-12-08). Model and effort come from the launch's short description (build Opus medium; verify or re-run Opus high;
    docs, read-only or small rows Sonnet high; searches Haiku; Sonnet and Haiku capped at high; `OPUS-REQUIRED` keeps
    Opus), from Anthropic's published coding data. A brief may pass `effort: "xhigh"` for the Opus-xhigh jobs the owner
    names. **Fable is refused unless the brief carries `FABLE-ALLOWED`**, and only for the codebase refactor and
    world-scale terrain (owner, 2026-12-06; everything else, including lake basins, multi-ridge belts and town placement,
    runs on Opus at xhigh or as an Ultracode workflow where it needs one).
  The status line (`status.py`) shows the reading, `ledger.py` counts running agents, and the reusable engine is
  `tools/budget-guard/`. An owner message about the agent count wins over the guard's cap; when several agents run, their
  lanes must be file- and measurement-disjoint.

- **`reference/` holds frozen snapshots. Do not edit any of them.** Re-freezing
  to a newer version is fine — regenerate the index in the same pass, so a
  snapshot and its index never drift. (The guard refuses every write there, so a
  re-freeze is a step the owner lifts the guard for, not one an agent takes.)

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
| `MISTAKES.md` | **read at session start**: every confirmed mistake, its root cause, the rule and how to verify. Owner instruction, 2026-09-03 |
| `SESSION_HANDOFF.md` | **paste this to start a new session**: the standing goal, the commit and push protocol, the commands that derive current state. Carries no counts, hash or test total |
| `README.md` | crates, reading order, discipline (status is `STATUS.md`'s) |
| `PROGRAM_OUTLINE.md` | a map of what the program is and where each part lives in the code: the generation stages, the civilisation pipeline, the editing subsystems, the save paths, the workflows and the name-reached surface, each at a named symbol, with its unchecked claims listed. Describes a fixed `main` commit (named in its header); not a status file |
| `OUTSTANDING_WORK.md` | **what is left, and only that**: the owner's next-in-order list, open work by area (one line each: what is left, owner, symbol), blocked, held, owner questions owed. A router, not state; it never grows a "done" column. A finished line is moved to `archive/OUTSTANDING_DONE_LOG.md` (owner, 2026-12-06) and recorded in `STATUS.md` |
| `LARGE_ITEM_RULINGS.md` | every owner ruling, dated, newest last: decisions, never status. Cite a ruling rather than re-asking the owner |
| `DECISIONS.md` | every architectural choice, what it beat, and why |
| `ARCHITECTURE.md` | the Rust-Godot split and crate layout |
| `ROADMAP.md` | the phases (0-6; Phase 6 is the story and tracking layer) and the render-target section |
| **Porting method and references** | |
| `PARITY_TESTING.md` | golden-value testing against our own records; the JS engine is no longer the standard (Ruling LE) |
| `JS_SEMANTICS_AUDIT.md` | **read before porting**: every place V8 and Rust disagree about a floating-point operation, and the `cartalith-jsmath` helper for each |
| `PROVENANCE.md` | sources, algorithms, formats; what must be hand-ported; third-party code |
| `SAVEFILE_COMPAT.md` | the `.zip` save format, verified against live code |
| `REFERENCE_DRIFT_v2.10_to_v2.11.md` | the line-offset map between the two frozen snapshots (see Constraints) |
| `PERFORMANCE_BENCHMARKS.md` | compute-configuration benchmarks at 2048² and 8192², judged on smoothness, not throughput |
| `TOOLCHAIN.md` | setup, in order |
| `REFERENCES.md` | external libraries and projects |
| `SKILLS.md` | which skills to install, vendored or not, and why |
| **Scope documents**: one per subsystem. They **define** milestones and hold the design reasoning | |
| `MILITARY_MANPOWER_SCOPE.md` | standing, field and emergency armies and war duration from five variables; carries the owner's specification **verbatim**, since the reference has no model to check it against |
| `ECOLOGICAL_ARMY_TERM_SCOPE.md` | why a faction whose land feeds more people than it holds pays a standing army larger than its field army (Ruling DE): failing readings, cited evidence, three candidate terms, milestones EA-0…EA-2 |
| `URBAN_MORPHOLOGY_SCOPE.md` | Phase 5: settlement layout, milestones 1-17 and their reasoning |
| `RIVER_REALISM_SCOPE.md` | what ships at the symbols (river width, colour, lakes, waterfalls), the cited hydraulic geometry, proposals RR-1…RR-8 marked render-only or §7p, milestones RR-0…RR-9. Frames in `cartalith-native/docs/evidence/river-realism-2026-11-12/` |
| `RIVER_LEG_CURRENT_SCOPE.md` | river-leg current from discharge and slope, distance along the drawn river (Ruling IM): milestones IM-0…IM-6, bars B1-B10 |
| `HULL_TABLE_SCOPE.md` | a rebalance of the planner's river-hull table (Ruling IO item 2): milestones HT-1…HT-5 |
| `EDITING_TOOLS_SCOPE.md` | the PhotoCraft/MapTiler-inspired editing tools in the owner's order D, C, E, F (Ruling BZ): brush engine, per-layer adjustment stacks, colour management, the Look control; ET-D1…ET-F3 |
| `COLOUR_PAINT_SCOPE.md` | Ruling CN's non-destructive colour paint in `CARTO ▸ Colours` (vector marks in map kilometres, Replace/Colour/Multiply before the light), CP-1…CP-7 |
| `GEOLOGY_FIRST_SCOPE.md` | Ruling BH: a pre-erosion lithology model, the reordered stage graph, rock-dependent landform formulas, the re-baseline plan, GF-0…GF-7 |
| `GPU_LAYER_INTEGRATION_SCOPE.md` | per-layer GPU work, 9 milestones |
| `GPU_STREAM_POWER_SCOPE.md` | stream-power erosion on the GPU as an algorithm change, not a port (Ruling AZ); SP-G0…SP-G6 |
| `MEMORY_OPTIMIZATION_SCOPE.md` | the measured memory pass |
| `LOD_DETAIL_SCOPE.md` | scale-dependent terrain detail toward the owner's Aletsch target (Ruling K); LOD-D0…D6 |
| `3D_VIEWPORT_SCOPE.md` | the navigable 3D view as a vertex mesh over the existing raster (Ruling CS; `DECISIONS.md` §4a); 3D-0…3D-8 |
| `ANDROID_BUILD_SCOPE.md` | Android toolchain, the Gradle build recipe (§3.14), the drop folders (§3.15) and the real device passes |
| `GENERATION_PARAMETERS.md` | every exposed generation parameter and its API |
| `HEIGHT_DISTRIBUTION_SCOPE.md` | land heights toward Earth's hypsometric curve by a monotone remap (Rulings IE, IH, II); HD-0…HD-5 |
| `LANDMARK_GENERATION_SCOPE.md` | causally placed landmarks, the Category A/B/C rule (binding), nine milestones |
| `MAP_CONTEXT_SCOPE.md` | the right-click context card, the 8-slot tool ring and their tablet and phone forms; five owner forks. Prototype in `design/map-context-2026-09-25/` |
| `CUSTOM_QUICK_BAR_SCOPE.md` | a user-adaptable top bar: pins as pointers into the command index, per-user storage, a ring dock; CQ-0…CQ-8 |
| `EXPORT_SCOPE.md` | 16K/32K single-image export: the measured gaps, the banded renderer prototype's findings, the codec survey. Its header carries the current scope |
| **UI and design** | |
| `DESIGN_HANDOFF.md` | **give this to a designer**: resolved tokens, frame geometry for all three shells, the widget inventory, what does not exist |
| `UI_SHELL_DESIGN.md` | the DCC shell's rule set (owner-supplied) |
| `DCC_SHELL_SCOPE.md` | how that shell maps onto the port; **carries the (lifted) UI hold notice and the which-canvas-wins ruling** |
| `DCC_SHELL_SPEC.md` | the DCC shell implementation spec imported from the owner's design project; records its conflicts with the real product |
| `ANDROID_UI_SPEC.md` | the phone's per-screen inventory against `design/Cartalith-Android-2026-09-07.dc.html` |
| `TABLET_UI_SPEC.md` | the tablet canvas inventoried against the shipped shell; read its 2026-09-07 correction first |
| `JOURNEY_PLANNER_SPEC.md` | the journey planner on the DCC shell: every v2.10 field kept, only layout changes |
| `TRAVEL_LIBRARY_SPEC.md` | `Data ▸ Travel library`, an addition to the DCC GUI not in v2.10 |
| `MENU_REORGANISATION_PROPOSAL.md` | Ruling IA/IK's menu and context-menu grouping; its mockup is `design/menu-reorg-2026-11-29/` (layout only, not styling) |
| `MENU_FUNCTION_AUDIT.md` | a dated cut (2026-11-29) of every user-facing function against every place it is reachable; read `menus.gd` for today's menus |
| **Direction and research**: inputs, not plans | |
| `RC_ENGINE_CHANGES.md` | **the source engine's changes after the freeze, v2.11 on, as a porting spec**: the function and constant each lives in, why, the harness that verified it. Claims nothing about port status. Read first its fork note, §7's calibration rules and §8's heading; it also names **defects a faithful port inherits** and **builds a port should not make** |
| `VISION.md` | the owner's target render, with an honest gap assessment |
| `RENDER_TARGET_GAP_ASSESSMENT_2026-10-17.md` | the second target (a photoreal map render) measured against the renderer at several zoom levels; carries the standing requirement that zoom gains detail at every level |
| `MOBILE_SHELL_PROPOSAL.md` | the phone and tablet shells re-laid out in dp, a domain tab switching WORLD · CIVIL · CARTO, MENU mirroring the desktop menus; MS-1…MS-11 (Rulings DT, DU, DX, DY). Mockup in `design/mobile-shell-2026-10-31/` |
| `MOBILE_SHELL_MS1_SPEC.md` | the build specification for MS-1 (Ruling DV): one classifier over the window's size in dp, live re-classification, UI scale, `--density` for probes; bars B1…B10 |
| `ASSISTANT_ACTIONS_PROPOSAL.md` | progressive disclosure over one generated action catalogue so the assistant can reach any action without burying the model in tokens (Ruling DW); AC-0…AC-7 |
| `VAULT_EDITOR_PROPOSAL.md` | the vault's note editor and links on all three forms (Ruling DY); VE-0…VE-9 |
| `STORY_MENUS_PROPOSAL.md` | the menu and rail restructure for story plotting and world tracking; SM-1…SM-7. Mock in `design/story-menus-2026-10-17/` |
| `ASSET_PACK_TOOLS_PROPOSAL.md` | tools for refining an existing asset pack, audited at the symbols; AP-1…AP-10 |
| `LLM_ASSISTANT_SCOPE.md` | the optional LLM assistant (Rulings DC, DD): off by default, never on the generation path, hybrid transport, security bars; LLM-0…LLM-10 |
| `RAG_KNOWLEDGE_BASE_RESEARCH.md` | retrieval over the Vault and the world's own data as the assistant's knowledge base (Ruling DM); RK-0…RK-11 |
| `POPOUT_WINDOWS_SCOPE.md` | popping the planner and civilisation screens out to a second monitor; PW-0…PW-6 |
| `SMALL_LLM_ADDON_RESEARCH.md` | a very small Cartalith-tailored model shipped as a separate add-on with no Ollama; SL-0…SL-7 with a go/no-go gate |
| `VOLCANO_APPEARANCE_RESEARCH.md` | what determines volcano shape, size and colour (cited), the engine's current model, VA-0…VA-7 |
| `STYLUS_HAPTICS_RESEARCH.md` | the OnePlus Pad 3's stylus and haptics at the Godot level, a relief design that ticks on the drawn contours; SH-0…SH-12 |
| `FH_R2_PLAN.md` | the research read and re-baseline plan for custom religions with real attributes (Ruling CF item 5) |
| `HARDWARE_ACCELERATION.md` | owner-supplied GPU architecture, annotated with a major scope correction |
| `research/lod extra info.md` | owner-supplied scale-dependent terrain detail research; **its crate names are not this workspace's**. `LOD_DETAIL_SCOPE.md` turns it into milestones: read that first |
| `MAP_STYLE_RESEARCH.md` | 19 real map styles mapped onto the render vocabulary, eight ranked preset proposals |
| `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` | the acceptance bar "always correctly detailed at any zoom"; EF-0…EF-9. **EF-7 is Ruling N**. Research and a proposed design, not a scope |
| `WORLD_SCALE_TERRAIN_PLAN.md` | the world-scale terrain plan: 16k-32k tiled design, storage, cut-out regeneration (Rulings FG, IS) |
| `WORLD_EMBOSS_FINDINGS_2026-11-15.md` | why a wide world's terrain detail embossed uniformly, with bars B1-B8 |
| `ZOOM_REFINEMENT_SCOPE.md` | per-tile zoom refinement generated once and cached; ZR milestones (its §8 records ZR-0's no-go) |
| `TERRAIN_COMPUTE_METHODS_RESEARCH.md` | sources for cheaper terrain computations at equal fidelity, with licences and exact-vs-§7p verdicts |
| `MOUNTAIN_BELT_REALISM_STUDY.md` | real collisional belts measured on DEMs (Zagros, Valley and Ridge, Himalaya, Alps, Andes, Rockies) against the port's belts, the causes found by ablation, and a km-based belt design (BR-1…BR-6) with bars and owner decisions (Ruling KB item 2). Evidence in `cartalith-native/docs/evidence/mountain-belt-study-2026-12-13/` |
| `CODEBASE_REFACTOR_PROPOSAL.md` | the refactor's agent rules (§2), proof gates (§5) and model choices (§6.2); its order of work is superseded by `REFACTOR_PLAN.md` |
| `REFACTOR_PLAN.md` | **the refactor's plan of record** (2026-12-21): phases R2-0, T8, R1.5, RR, R2-R4, every step with its gate, model and rollback; owner decisions are Ruling LC. It supersedes the step lists in the three design documents below |
| `REFACTOR_DESIGN.md`, `REFACTOR_DESIGN_REVIEW.md`, `CRATE_GRAPH_TARGET.md` | the R1 design reasoning (Fable), its Opus review, the crate-graph target; R0's census is `cartalith-native/docs/evidence/refactor-r0-2026-12-21/`, the duplicate audit and its Fable review `cartalith-native/docs/evidence/refactor-dup-audit-2026-12-21/` |
| `POST_REFACTOR_DECISIONS.md` | the owner decisions parked until the refactor lands, each with its evidence and an assumed answer |
| `CAUSAL_ORDER_DESIGN.md` | the generation pipeline's target causal order (Ruling LC items 8-11): every stage, why it sits where it does, the stage-graph invariants |
| `CODEBASE_INVENTORY.md` | a dated inventory (2026-11-16): crate graph, modules, §7p switches read, harnesses, the shell's scripts and menus. The refactor uses the R0 census instead (the `REFACTOR_DESIGN.md` row) |
| `STYLO2_PEN_PROPOSAL.md` | the OnePlus Stylo 2 pen integration (the Kotlin plugin design behind Ruling EK) |
| `DELTA_GEOMETRY_RESEARCH.md` | river delta geometry for the river realism work |
| `CHRONOS_TIMELINE_DESIGN.md` | Ruling GD's design: one `TimelineItem` read model feeding the year strip, vault timelines, saves; CT-0…CT-9 |
| `TOWN_LAYOUT_SAVE_SCOPE.md` | Ruling GZ: what a town layout depends on, the four pieces (recipe, fingerprint, frozen geometry, pin anchors), the `entities/town_layouts.json` save rules; TL-0…TL-8 |
| `COASTAL_SETBACK_RESEARCH.md` | why coastal towns sat back from the shore and a layout-only setback rule; CS-0…CS-7 |
| `CULTURAL_LANDMARKS_DESIGN.md` | Ruling IU item 10's design for the four cultural landmark kinds (Temple, Tomb, Monument, Pilgrimage site); CL-0…CL-5 |
| `FEATURES.md` | a user-facing feature list of the native app by domain, with an appendix of the symbols each feature was checked at. A dated cut: `STATUS.md` wins |
| `RUSTGIS_STUDY.md` | `opengeos/RustGIS` (Apache-2.0) and `richdem-rs` (GPL-3.0, an oracle only) read against our symbols, with reuse / learn / skip verdicts |
| `LABEL_MANAGER_SCOPE.md` | one window listing every label by category and faction, per-category style stored per world; LM-0…LM-8. Mockup in `design/label-manager-2026-12-07/` |
| `PERFORMANCE_TECHNIQUES_RESEARCH.md` | a catalogue of low-level performance techniques checked against this codebase's symbols, marked exact or §7p. Evidence in `cartalith-native/docs/evidence/perf-techniques-2026-12-07/` |
| `rust_performance_repository_audit.md` | the Rust library catalogue with licences, a source reading of google/vrooom, and an Android/Windows architecture study (owner, 2026-12-26). Research: its Cartalith ideas are input for the refactor's R3 |
| **Directories** | |
| `cartalith-native/` | the Cargo workspace and the Godot project (`ls cartalith-native/crates` for the crates; `ARCHITECTURE.md` for what each is) |
| `cartalith-native/docs/` | **`STATUS.md`**, the single source of truth for progress, plus `3D_TERRAIN_RENDER_RESEARCH.md` and `evidence/` (5 000+ files; tests read `evidence/assistant-actions-ac0-2026-10-31/tools/tasks.json`, so it never moves) |
| `reference/` | the frozen HTML snapshots and their function indexes (see Constraints) |
| `archive/` | **nothing in it is read by default, and nothing in it is current** (Ruling IG, 2026-11-29): dated audits, closed scopes, the source project's `docs/` tree (`archive/source-project-docs/`), the retired port CHANGELOG, the frozen full texts of STATUS, the rulings, DECISIONS, MISTAKES and this file (`*_2026-11-29.md`). **A document name that is not at the root is in `archive/`**; `archive/README.md` maps every move |
| `html/` | a working copy of the source HTML's DCC line, **on hold: no HTML work until the owner says otherwise** (owner, 2026-11-08; the guard refuses edits). Not a frozen snapshot and not this port's code; its `README.md` says how it is staged |
| `design/` | owner-supplied UI mockups and design canvases, imported verbatim: the ones the GUI documents cite as the target, plus the pin-icon and landmark source art. Superseded rounds are in `archive/design/` |
| `.claude/skills/` | the project's skills (vendored and third-party), the only copy; the root `skills/` folder was removed 2026-12-12 |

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
