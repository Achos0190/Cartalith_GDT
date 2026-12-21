# Codebase inventory and crate refactor: the proposal and the prompts (written 2026-11-16, for later)

**Not to be started now.** The owner's order (2026-11-16): finish the current outstanding list first; then *"a proper
inventory of the codebase and refractor the crates so all similar systems get to be optimised."* This document is the
ready-to-use plan: the phases, the rules, the verification gates, which agent does what, and the exact prompts.
It defines; it does not track (status goes to `cartalith-native/docs/STATUS.md`).

---

## 1. Goal and non-goals

**Goal.** One optimised implementation per kind of system. Today the same idea is often written several times across
crates (several flood fills, several distance transforms, several per-cell grids and samplers, several tile caches,
several noise and blur paths, several JSON document stores, GDScript widgets rebuilt per panel). After the refactor:
a shared, tested, annotated core per kind; callers use it; dead and duplicate code is gone; the crate graph is clean.

**Goal, added by Ruling KL (owner, 2026-12-14).** Every simulation layer informs the next correctly. R0 maps the whole
generation pipeline as a data-flow graph (each stage's reads and writes, and whether it derives from the layer below or adds
an independent term on top; the Ruling KK audit is the model); R1 orders the stages causally. A stage that ignores its
inputs or is undone by a later one is reported and routed with a ruling, and a re-ordering that changes worlds lands as its
own ruled change, not inside a refactor step.

**Non-goals.** No new features. **No behaviour change** -- every world, every golden, every save and every rendered
frame stays byte-identical unless an owner ruling says otherwise (a discovered bug is reported and routed, not fixed
inside a refactor step). No change to `reference/` or `html/`. No rewrite of the GDScript shell's design.

## 2. The rules every agent carries (put them in every brief)

1. Read `MISTAKES.md`'s preflight table first and again before declaring green; apply every matching row.
2. **Refactor = proven identical.** Each step lands only when its proof gate (section 5) passes. Never "looks the same".
3. **§7p** (`DECISIONS.md`): the reference baseline (`WorldParams::defaults`, `js_reference`) and the app defaults
   must both stay byte-identical; JS goldens never move. Moving a golden is a stop-and-report.
4. **JS semantics**: keep `cartalith-jsmath` (`js_hypot`, `js_exp`, `js_min/max`) wherever it is used; never "improve"
   float order or precision (`cartalith-rust-conventions`).
5. **GPU determinism**: generation kernels stay integer/exact (Ruling EZ item 3); never merge a float GPU path into a
   generation path.
6. **Ruling BK**: every new or moved function, type and constant is annotated (what, why, what it must never do,
   sources); fix prose a move makes stale.
7. Never `git stash`; never force-push; push only to `main` and `claude/cartalith-rust-godot-setup-lhgtgh`; explicit
   paths when committing; fresh worktrees under `C:/cw/` from `origin/main`; own `CARGO_TARGET_DIR`; remove both after.
8. Searches stay inside the Cartalith folder or `C:/cw`. Scratch APPDATA for windowed probes; the window lock
   (`mkdir C:/cw/.win_lock` + owner file; never delete another's).
9. Do not stage `project.godot`, `.import`, `.uid`, or `MISTAKES.md` unless the step is about them; a new `class_name`
   needs `godot --headless --import` and a check that `project.godot`'s `;` comments survived.
10. Agents do not spawn agents (the coordinator runs verifiers); the standing cap applies (up to 3 Sonnet, or 2 if any
    is Opus or Fable).

## 3. Skills to load

| Skill | When |
|---|---|
| `cartalith-porting-discipline` | any step touching ported reference code, crate boundaries, goldens, a new crate |
| `cartalith-rust-conventions` | every Rust step (float precision, op order, NaN, panics across the gdext boundary) |
| `rust-craft` | API design of the shared cores, error types, iterators, clippy/fmt |
| `godot-shell` | any GDScript, `.gdextension`, export or shell step |
| `ponytail` | the design review: the simplest shared core that serves all callers; refuse speculative generality |
| `engineering:tech-debt` / `engineering:architecture` | the inventory report and the ADR for the target crate graph |
| `code-review` (high) | the coordinator's review of each landed step (owner opts into max/ultra only explicitly) |

### 3.1 Owner-supplied Rust engineering standards (2026-12-19)

The owner supplied a general Rust standards document on 2026-12-19 ("Might be worth looking into"); it was pasted in chat and is summarised here, not copied. Read against this project, most of it is already a rule here (measure first; correctness before speed; no `unsafe` to dodge the borrow checker; determinism under Rayon; cache invalidation is correctness; never claim an optimisation without evidence; smallest coherent change). Where it conflicts, **this project wins**: JS parity overrides its "prefer the mathematically better expression" spirit (§2 rules 3-4), and §5's byte-identity proof gates are stricter than its "preserve behaviour". What it adds, for R0 to take up:

- **Baselines R0 should record:** the `cargo clippy --workspace --all-targets` warning count, so the refactor does not add any; `cargo deny check` (installed, `deny.toml` exists) and a RustSec advisory read (`cargo audit` is not installed).
- **Repeatable benchmarks for the hot paths** (generation stages, `lod_worker` tile synthesis), so a refactor step can show it did not get slower; the repo has none in Criterion form today.
- **Release profile:** `lto = "fat"`, `codegen-units = 1` today; the document suggests thin LTO as a baseline to measure against. Profile choice and PGO are measured trials, not R0 work.
- **Data layout and allocation in hot loops** (its sections 4-5) and FFI batching at the gdext boundary (16.3) are review criteria for the R1 design, judged with measurements.

### 3.2 Owner-supplied refactoring directive (2026-12-19): what this plan lacked

The owner supplied a general refactoring directive on 2026-12-19 and asked what it adds; summarised, not copied. Its phases match R0-R4 and its "preserve behaviour, evidence first, one subsystem at a time, approval before breaking changes" matches sections 1, 2 and 5. Taken up, as additions to the phases below:

1. **A functional baseline, not only output gates (R0).** A feature inventory per subsystem (start from `FEATURES.md`, re-verified at the symbols) and a behavioural contract for each critical component: inputs, outputs, side effects, state it owns, error cases. Section 5 proves outputs identical; this names *what* must keep working, including the critical **end-to-end workflows** (New world, generate, civilisation passes, save, reopen, export, the vault, the assistant) driven in the real app on desktop, tablet and phone forms before and after each family.
2. **Dead code by dynamic reference (R0, R2).** In this project a symbol is reached by name as well as by call: GDScript `has_method`/`call`/`connect` by string, `.tscn` script and node paths, `project.godot` autoloads and `class_name`s, `#[func]` names read from GDScript, the assistant's action catalogue (`evidence/assistant-actions-ac0-2026-10-31/tools/tasks.json`), probes and drives. `rg` for unused `pub` items is not enough; every deletion checks these.
3. **Data compatibility beyond saves (section 5).** Also user settings (`DccSettings`), the vault (notes, pins, timelines), frozen town layouts (`entities/town_layouts.json`), export formats and presets, and Android storage paths: each opened from an old copy and written back unchanged.
4. **Performance baseline before R2, not only in R3.** Generation stages and `lod_worker` tile synthesis timed (medians with spread, PC and 6T) on the tree R0 inventories, and every R2 step shown not slower; R3 still does the optimising.
5. **Per-migration rollback and acceptance (R1 ADRs).** Each family's ADR also states the alternatives considered, its acceptance criteria and its rollback (a step is one revertible commit series that leaves main green).
6. **Concurrency and reliability review (R1, R4).** Shared mutable state, worker-thread ownership (the generate worker, `lod_worker`, Rayon), panics at the gdext boundary, resource release; a refactor step must not widen any of them.
7. **Structure metrics (R0 baseline, R4 compare).** Dependency cycles, fan-in/fan-out per crate and module, duplication per family, largest modules; read as evidence, never as targets.
8. **Dependency upgrades are never part of a structural step;** each is its own change (as Ruling KT did for gdext).
9. **R0 ends with missing information and open questions** for the owner, and a stated strategy: targeted refactoring, subsystem restructuring, or both.

**Deliberately not adopted:** a separate `REFACTORING_STATUS.md`. Progress lives in `cartalith-native/docs/STATUS.md` (owner decision, 2026-08-31: one place holds state); the refactor gets its own section there, the technical-debt register is R0's inventory, and decisions go to ADRs and `DECISIONS.md`.

## 4. Phases

**R0 Inventory (read-only).** Census every crate and the shell: modules, public items, dependencies, LOC, test counts,
`#[ignore]` harnesses, dead code (`cargo udeps`-style and `rg` for unused pub items), duplicated algorithms
(near-identical function bodies, same algorithm under different names), hot paths (from `PERFORMANCE_BENCHMARKS.md` and
`device_stage_bench`). Output: `CODEBASE_INVENTORY.md` with a **similarity table** (family → every implementation →
callers → differences that matter: precision, tie-break, NaN, order) and a dependency graph.

**R1 Design (read-only).** For each family: the target shared core (crate, module, signature), which callers move,
which differences are real (must be parameters) and which are accidental (bugs to report, not fix), and the proof gate.
Output: an ADR per family plus `CRATE_GRAPH_TARGET.md`; owner questions for anything that would change behaviour.
**Owner approval before R2.**

**R2 Staged moves.** One family per step, smallest blast radius first. Each step: introduce the core with its own tests,
move callers one at a time, delete the duplicates, run the proof gate, land. No step mixes two families.

**R3 Optimise.** Only after a family is unified: profile its core, optimise once (parallelism, allocation, cache),
prove identical, measure the gain on PC and 6T.

**R4 Close-out.** Update `ARCHITECTURE.md`, `README.md`'s crate table, `STATUS.md`; retire stale docs; a final
independent review.

## 5. Proof gates (what "identical" means)

| Gate | Command / check |
|---|---|
| Workspace tests | `cargo test --workspace --no-fail-fast` -- same pass count, no new failure (known reds named) |
| JS goldens | every golden test byte-identical; a moved golden stops the step |
| World digests | `device_stage_bench` CPU digest identical (the current reference digest is the RR record, `REFACTOR_PLAN.md` §3.4, which replaces the stale example this row once carried); GPU-path digest identical |
| Baselines | `fh_r2_baseline`, `g1_baseline` (and other `#[ignore]` harnesses) pass unchanged |
| Saves | an old save opens and re-saves byte-identical (`SAVEFILE_COMPAT.md`) |
| Rendered frames | fixed-seed frame sets (desktop, phone) pixel-identical before/after (`_viewerframe_probe`, `_declutter_probe`, `cel_toon`/`export_raster` census) |
| Shell | the shell's probes green on desktop and phone forms; `--check-only` on touched scripts and `shell/app.gd` |
| Mutation | the shared core's constants and branches mutation-tested (literal mutants; survivors explained) |
| Performance | R3 only: before/after medians on PC and 6T (`MISTAKES.md` timing rules) |

## 6. Who does what

| Phase | Agent | Why |
|---|---|---|
| R0 census (mechanical counting, `rg` sweeps, dependency graph) | **Sonnet** ×2-3 in parallel, split by crate group | cheap, reliable, parallel |
| R0 similarity judgement and R1 design | **Fable** as lead architect, **Opus** as second opinion | deep cross-crate reasoning; Fable judges what is "the same system" |
| R2 moves | **Opus** for engine cores (erosion, hydrology, fill, grids, civ); **Sonnet** for shell/GDScript and mechanical caller moves | correctness-critical vs clear-spec |
| Verification of each step | a **fresh** Sonnet or Opus verifier, not the builder | independent eyes; MISTAKES rule |
| R3 optimise | **Opus** | measurement plus subtle determinism |
| Final review | **Fable** | owner's preferred judge |

### 6.1 Model, effort and cost per phase (owner, 2026-12-19; supersedes the table above where they differ)

Asked by the owner on 2026-12-19, from independent sources first (OpenRouter and price trackers; Artificial Analysis; Vals.ai; Braintrust; paddo.dev's 52 tasks on a 3 700-file codebase; Zapier AutomationBench; arXiv 2611.33893), each re-found by a verifier. Anthropic's own figures were used only as a cross-check. What they agree on: Fable 5.2 costs about 1.6-3.6x Opus 5.5 per task (2x per token, more tokens) for about +2 points on coding evals. At medium effort, on the largest real-codebase test, Opus matched or beat Fable on pass rate. Fable's measured edge is judgement: catching an unasked-for gap in review (4 of 4 against 1 of 4). Max effort is poor value on both, and Fable peaks at xhigh. Multi-agent teams of Opus cost 2.2-5.1x with no gain that held up. **Thin:** no independent test on Rust, Godot or a behaviour-preserving refactor, and no measured cost for Ultracode. This project has recorded no per-run cost of its own.

| Phase | Model and effort | Workflow? | Why |
|---|---|---|---|
| R0 inventory | Opus high; Sonnet high for plain listing; then one **Fable high** read of the finished inventory | A small workflow of readers is allowed, on Opus or Sonnet only | reading needs no premium model; Fable judges a small summary |
| R1 design | **Fable xhigh**, one run, plus an independent **Opus xhigh** second opinion; then to the owner | No, one agent each | highest-leverage step, done once; xhigh is Fable's best setting |
| R2 coding moves | **Opus high**; Opus xhigh for families with subtle float, order or cross-crate issues, or after a family fails its gate twice | No, one builder per family | the byte-identity gate (section 5) catches mistakes for free; Fable would cost about 3x per step for about +2 points |
| Verification per step | section 5's gates, then a fresh **Opus high** verifier | No | fresh context, not a stronger model |
| Phase-gate review (every few families, and R4) | **Fable high** on the combined diff and the design | No | where Fable's edge is measured; short, and can be parked on a 529 |
| R3 optimise | Opus xhigh; Fable high only to judge a risky design choice | No | |

**Never run Ultracode with Fable as the session model:** workflow agents inherit the parent's model and effort, so every helper would run as Fable at xhigh. That is the costliest setup, the one most exposed to 529 overloads, and at about 10x or more an all-Opus run it would reach the 97 % weekly stop before the refactor ends. If a workflow is used, its stages name Opus or Sonnet explicitly.

**Relative cost, rough (one Opus-high agent = 1, from tokens and list prices, not bills):** Opus xhigh about 1.7x; Fable high about 3.3x; Fable xhigh about 5.5x. For the whole refactor: this mix about 1.3-1.5x all-Opus-high; all coding on Fable 3-5x; Fable on Ultracode throughout 10x or more.

**Measure our own:** record the weekly and 5-hour meters before and after the first R2 family and the first Fable review, and adjust this table from those readings.

### 6.2 Efficiency changes (owner, 2026-12-20; supersedes 6.1 where they differ)

Re-read of 6.1 against the owner's Sonnet-first rule (2026-12-20: Sonnet where useful, Opus where Sonnet's work would need too much fixing) and this project's own per-agent token counts.

1. **R2 mechanical moves on Sonnet high.** Re-pointing callers at a shared core, deleting the duplicates and GDScript moves are clear-spec work, and section 5's byte-identity gates catch a Sonnet slip at no review cost. **Opus high** writes each shared core and takes any family with float, order, NaN or cross-crate subtleties; **Opus xhigh** after a family fails its gate twice, as before.
2. **Verifier matched to the step.** The gates are scripted and do the proof. A fresh **Sonnet high** verifier for mechanical steps; a fresh **Opus high** verifier for steps that introduce or change a shared core.
3. **One Fable xhigh run covers R0's judgement and R1's design.** They read the same material, so the separate Fable high read of the inventory is dropped (saves about 3 Opus-agent equivalents). The independent **Opus xhigh** second opinion on R1 stays; then the owner.
4. **Fable phase-gate reviews fixed at three:** after the first R2 family, at the midpoint of R2, and the final review in R4 (Fable high each; park on a 529).

**Own measurements, to log per family:** the `subagent_tokens` each agent reports. Readings on 2026-12-20 (other lanes, not the refactor): Opus builds 250k-350k, Opus verifiers 140k-280k, Sonnet fixes 90k-190k, Sonnet verifiers 120k-175k. Record the refactor's per family in its evidence folder and adjust 6.1/6.2 from them.

**Estimated effect (from 6.1's ratios, not measured):** about 0.9-1.1x an all-Opus-high refactor, against 6.1's 1.3-1.5x, at the same proof gates.

## 7. The prompts

### 7.1 Coordinator kick-off (paste to a fresh session when the time comes)

> Read `CLAUDE.md`, `MISTAKES.md`, `SESSION_HANDOFF.md`, `cartalith-native/docs/STATUS.md`, and
> `CODEBASE_REFACTOR_PROPOSAL.md`. Load the skills `cartalith-porting-discipline`, `cartalith-rust-conventions`,
> `rust-craft`, `godot-shell`, `ponytail`. Run phase R0 exactly as the proposal describes: launch the census agents
> per section 6 with the rules of section 2 in every brief, then hand the census to Fable for the similarity judgement.
> Change no code until the owner approves R1's design.

### 7.2 Fable: lead architect for R0 judgement and R1 design

> You are the lead architect for Cartalith's codebase refactor (the owner's world-building app: a Rust workspace in
> `cartalith-native/crates/` plus a Godot 4.8 GDScript shell in `cartalith-native/godot-project/`). **Read-only: change
> no code; write documents only.** Do not spawn agents.
>
> Read first: `CODEBASE_REFACTOR_PROPOSAL.md` (this plan; follow its rules in section 2), `CODEBASE_INVENTORY.md` (the
> census just produced), `ARCHITECTURE.md`, `DECISIONS.md` (especially §7p), `MISTAKES.md`, `JS_SEMANTICS_AUDIT.md`,
> `PERFORMANCE_BENCHMARKS.md`. Read code at the symbols, not from docs; prefer naming symbols over line numbers.
>
> Task:
> 1. **Judge similarity.** For every family in the census's similarity table, decide which implementations are truly
>    the same system, which differ for a real reason (precision, tie-break order, NaN handling, JS parity, GPU exactness,
>    reference fidelity) and which differ by accident. Evidence per claim: a symbol and the difference that matters.
> 2. **Design the target.** Per family: the one shared core (crate, module, public signature, parameters that carry
>    the real differences), the callers that move, what is deleted, and the proof gate that shows identity (section 5).
>    Apply `ponytail`: the simplest core that serves every real caller; no speculative generality.
> 3. **Order the work.** Rank families by (duplication removed + performance headroom) / (risk + blast radius); the
>    first steps must be low-risk and high-confidence.
> 4. **Flag behaviour changes.** Anything that cannot stay byte-identical becomes an owner question, not a step.
>
> Write `REFACTOR_DESIGN.md` (repo root): a verdict summary; one section per family (same-or-not with evidence, target
> core, callers, deletions, gate, risk); `CRATE_GRAPH_TARGET.md` (today's crate graph vs the target, with every move);
> the ordered step list; owner questions with defaults. Report the path, the top ten families by value, and the questions.

### 7.3 Builder brief template (R2, one family per agent)

> Refactor step R2-<n>: unify <family> into <target core> per `REFACTOR_DESIGN.md` §<x>. Fresh worktree from
> `origin/main` under `C:/cw/`, own `CARGO_TARGET_DIR`. Rules: `CODEBASE_REFACTOR_PROPOSAL.md` section 2 (paste them).
> Skills: `cartalith-rust-conventions`, `rust-craft` (+ `godot-shell` if GDScript). Steps: add the core with its own
> annotated tests; move callers one at a time, running the gate after each; delete the duplicates; run the full proof
> gate of section 5 and report every line of it (counts, digests, golden status, frame diffs). If anything is not
> byte-identical, stop, revert your change, and report the difference with symbols -- do not "fix" it. Commit by explicit
> paths with the session trailer; rebase; push to the two branches only. Do not spawn agents.

### 7.4 Verifier brief template

> Independently verify refactor step R2-<n> (`<commit>`). Do not trust its report. Re-run the section 5 gate from a fresh
> worktree; diff the deleted implementations against the core for any lost case (a tie-break, a NaN path, a JS helper
> dropped); mutation-test the core; check Ruling BK annotations and stale prose. Report confirmed / refuted per claim.

## 8. Families already visible (starting hypotheses for R0, not conclusions)

Depression filling and flow routing (several floods across erosion, hydrology, civ and the zoom-refine harness);
distance transforms and coast SDF; grid/cell samplers and bilinear/bicubic upsamplers; blur and box filters (CPU and
GPU mirrors); noise and octave sums (terrain amplify, render grain, zoom detail); tile caches and stores (atlas,
LOD RAM caches, plain-tile cache); JSON document stores in `annotations/` and `entities/` (POIs, landmarks, labels,
paint); pathfinding (Dijkstra/A* for roads, routes, planner, sea lanes); polygon and polyline utilities in urban and
civ; the GDScript widget builders (sliders, chips, dialogs) and the probe harness boilerplate (`_frames`, `_shot`,
`_ok`, window lock). Each needs R0's evidence before it is treated as one family.

**Routed here by Ruling FL item 3 (owner, 2026-11-16; added by the docs audit the same day):** parallelising the serial
generation floor (the priority floods, the in-place jump floods `assign_plates` and `jfa_dist`, the D8 accumulation;
`PERFORMANCE_BENCHMARKS.md` section 12.6) waits for this refactor, where the fills are unified anyway; an exact
parallel fill is a candidate (`TERRAIN_COMPUTE_METHODS_RESEARCH.md`). A change that moves generated output still needs
its own `DECISIONS.md` section 7p ruling and re-baseline; R3 does not grant one.

**Input from `RUSTGIS_STUDY.md` (2026-12-05):** the slope/gradient family needs a per-row ground cell size on the equirect world (section 4 there), the depression-fill family a fill-to-flow precision test (section 6), and R1's `CRATE_GRAPH_TARGET.md` a layering check in CI (section 8); richdem-rs is a GPL oracle for the fill, never a dependency.

## 9. Cost and pacing

R0 about a day of agent time (parallel Sonnet census + one Fable pass); R1 a Fable pass plus owner review; R2 one family
per batch with its verifier; R3 per family after unification. Run under the standing agent cap; budget checks per the
owner's usage readings.
