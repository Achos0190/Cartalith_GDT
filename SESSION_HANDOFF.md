# Cartalith — session handoff prompt

Paste everything below the line into a new session working in
`C:\Users\Vincent\Cartalith_GDT`.

Written to stay true: it contains **no counts, no commit hash, no test total**.
Anything that moves is derived by a command in step 1. *(Trimmed 2026-11-29, Ruling IG: the 2026-10-19 in-flight
block, the backlog-count script for the retired OUTSTANDING layout and the 2026-10-26 resume pointers were removed.)*

---

## Your standing goal

**Keep working through the items on the outstanding work list
(`OUTSTANDING_WORK.md`). Verify each piece of work done. Every time a batch is
done, update `cartalith-native/docs/STATUS.md` (and the outstanding work file)
before starting the next. The goal is complete when the whole list has been
finished. GUI work is the leading priority; anything the owner reports on glass
comes first.**

*The goal text is the owner's (2026-09-12), with its agent count removed: the
count is set separately and changes often, so it lives in the next paragraph.*

**Agent cap, model and effort are set by the budget guard hook** (`.claude/hooks/guard.py` with
`.claude/hooks/budget_policy.json`, since 2026-11-29): it paces toward 92 % of each 5-hour window and refuses a launch
over its cap, so read its refusal rather than counting yourself. An owner message about the cap still wins. When more
than one agent runs, lanes must be **file-disjoint and measurement-disjoint** (a lane that moves a quantity another
lane is measuring corrupts that evidence with no file shared), and the verifier is never the thing cut. Builder briefs
carry the probes an independent verifier would write (real input, real zoom, text size 150 %, UI scale 1.5, every
form the row touches) — the 2026-12-07 Label manager passed its own probe and failed the verifier's.

**Model and effort per task are the guard's, not yours** (owner, 2026-11-29; supersedes the 2026-09-26 "Sonnet at max
effort" judgement). `budget_policy.json` picks them from the launch's short *description*: build work Opus medium, a
description containing "verify", "re-run" or "retry" Opus high, one containing "docs", "read-only", "list" or "tidy" Sonnet
high, `Explore` Haiku; Sonnet and Haiku are capped at high. Say `OPUS-REQUIRED` in a brief that must stay on Opus (the
guard otherwise falls back to Sonnet when the Opus slots are full), and pass `effort: "xhigh"` for the Opus-xhigh jobs the
owner named (rows marked "Opus xhigh" in `OUTSTANDING_WORK.md`, owner 2026-12-06). Fable is refused unless the brief carries
`FABLE-ALLOWED`, and the owner allows it only for the codebase refactor and world-scale terrain (2026-12-06), plus named
one-offs. Words in the description matter: a build lane whose description says "list" is routed to Sonnet.

**Whatever the model, write the proof requirement into the brief.** The code a
smaller lane writes has usually been right; the *proof* has been the weak half.
The sentence that works: *"mutate the code under test and prove the assertion
FAILS — a probe that passes its own mutant is a decoration."*

**Every agent brief's lane-specific rules are DERIVED FROM `MISTAKES.md`'s
preflight table, not written from memory** (owner, 2026-09-07). Take the rows
that match what the lane is about to do and paste them. The guard already appends
`.claude/hooks/agent_rules.md` to every brief (annotation rule, search scope, git and
push rules, the window lock, "report false prose in files you do not own"), so do not
retype it; change a standing rule there.

Set this with `/goal` so it persists across check-ins.

---

## Commit and push protocol

- **One commit per verified batch, after its verifier reports — never while a
  verifier is running** (a clean tree makes every "the diff is empty" check
  silently vacuous).
- **Explicit paths only.** Never `git add -A` / `-a` / `.`, never
  `git commit -- <paths>`. **Never stage `MISTAKES.md` or
  `cartalith-native/godot-project/project.godot`** unless the owner asks for that
  exact file — the main tree routinely carries uncommitted edits to both. (A
  session that is told to *add a MISTAKES.md entry* does so in its own commit
  of that file alone.) `git show --stat` the commit and check every file the
  message names is in it.
- **Trailers**, at the end of every commit message:

  ```
  Co-Authored-By: Claude <model> <noreply@anthropic.com>
  Claude-Session: <this session's URL>
  ```

  Use the model that actually wrote the change and the session URL the harness
  gives you.
- **Push to the working branch; main moves only after verification** (owner, 2026-12-19: *"we don't automatically
  push to main? Only when it's been verified"*). Never force (no `--force`, no `--force-with-lease`); two branches,
  never four (owner, 2026-11-12; the guard refuses any other). Builders and agents push only the working branch:

  ```bash
  git fetch origin
  git rebase origin/claude/cartalith-rust-godot-setup-lhgtgh
  git push origin HEAD:claude/cartalith-rust-godot-setup-lhgtgh
  ```

  The coordinator moves `main` once a change is verified (an independent verifier, or its own checks for docs),
  by fast-forward only: `git push origin <verified-commit>:main`. Every commit at or before that one must be
  verified too. If a push is rejected, rebase again; if it stays rejected, stop and report; do not rewrite history.
- **The codebase refactor has its own branch, `claude/codebase-refactor`**, and its plan is `REFACTOR_PLAN.md`. Its lanes
  branch from there and merge back there, never onto the working branch or `main`; the coordinator merges and pushes it.
  The branches a push may name are the guard's list (`allowed_push_branches` in `.claude/hooks/guard_rules.json`).
- **Work in a worktree with a short path** (`C:/cw/<short-name>`), not under
  the repository's own long path — Windows path-length limits bite deep
  `target/` and `.godot/` trees (a standing session rule; the reason is a
  labelled judgement, not a recorded incident).

  ```bash
  git worktree add C:/cw/<name> -b <topic-branch> origin/main
  ```

  Base a worktree on `origin/main` (the two branches are equal). **Give each worktree its own `CARGO_TARGET_DIR`** (for example
  `C:/cw/<name>-target`), so two builds never share or clobber one target
  directory, and run heavy cargo work (the full workspace, Android) only when no
  other build is running — memory pressure has killed full runs here.
- **Clean up with literal paths only**: `rm -rf C:/cw/<name>` spelled out in
  full — never a glob, a variable or a path built by a script — then
  `git worktree prune`, and delete the topic branch once it is pushed.

---

## Step 1 — establish the state before believing anything

Run these first. **Do not carry a number from this prompt, from a document, or
from an agent's report — every one of them has been wrong here.**

```bash
cd /c/Users/Vincent/Cartalith_GDT
git fetch origin
git log --oneline -5 && git rev-parse --abbrev-ref HEAD
git status --short | grep -v "__pycache__\|^?? nul"     # real uncommitted work
git worktree list                                      # leftovers from a killed session
git log --since="3 days ago" --format="%h %ad %s" --date=short
cd cartalith-native && CARGO_TARGET_DIR=<your target dir> python -I tools/par_test.py
# one line: passed / failed / ignored / binaries / doctests / wall; failures print only the failing tests' output.
# Plain cargo is the same suite, run serially (about 2.5x slower) -- the old one-liner, equal totals:
#   cargo test --workspace --no-fail-fast -j 2 2>&1 | grep -E "^test result:" \
#     | awk -F'[ ;]' '{p+=$4; f+=$6; i+=$8} END{print p" passed; "f" failed; "i" ignored"}'
```

`tools/par_test.py` (Ruling KH) is the quick way to run the whole workspace and an accepted way to declare green.

Then the backlog. `OUTSTANDING_WORK.md` was rebuilt lean on 2026-11-22: it holds only what is left, by area, one line
each, and never a "done" column, so there is no closed-row arithmetic to run. Read it for the list; count rows with
`grep -c '^- '` per section if a figure is needed, from one run, never from memory.

Finally, check for work still running (`/workflows`, or the task list). A verifier
may be mid-flight; **its refutations are work, not noise.**

---

## Step 2 — read these, in order

1. **`MISTAKES.md`** (repo root) — **preemptive, not a log.** Its preflight
   table is keyed to what you are *about to do*: read its trigger index at the
   top first, then open the full rows it points at and any whose left column
   matches, and apply each rule before you start. Each `×N` is the best available
   predictor of what will go wrong next.
2. **`CLAUDE.md`** — auto-loads. Constraints, the three naming hazards, the
   routing table.
3. **`cartalith-native/docs/STATUS.md`** — the single source of truth for
   progress. Read its *Orientation* and *Where to find things* first; the dated
   entries below them carry the measurements, and an entry a later commit
   changed carries a *superseded by* pointer.
4. **`OUTSTANDING_WORK.md`** — the routed backlog, a **router, not state**:
   every row names the document that owns the work. Where it and `STATUS.md`
   disagree, `STATUS.md` wins.
5. **`LARGE_ITEM_RULINGS.md`** — every owner ruling, dated, newest at the end.
   Cite a ruling rather than re-asking.

---

## Skills

Installed under `.claude/skills/`. Load per task.

| Skill | When |
|---|---|
| **`ponytail`** | Always. YAGNI ladder, shortest working diff. Default `full`. |
| **`cartalith-porting-discipline`** | Any port from the reference HTML — golden parity, crate placement. |
| **`cartalith-rust-conventions`** | Any Rust — match the original's precision, NaN policy, no panic across the gdext boundary. |
| **`godot-shell`** | Any `.gd` or scene work. Rust owns logic; Godot draws. |
| **`rust-craft`** | General Rust quality. |
| **`ui-ux-pro-max`** | **Any control, panel or visual change.** Search it before designing. |
| **`workflow-authoring`** | Before writing a Workflow script. |
| `godotprompter-*` | Export pipeline, GDExtension, mobile, multithreading — as needed. |

---

## The working method

A batch is **its build lanes + 1 adversarial verifier**, within the agent cap
above. With a cap of one, the build lane runs alone and the main loop verifies
inline — re-running the tests and probes itself, at the symbols — before it
commits.

- Every lane brief carries `MISTAKES.md`'s relevant preflight rows inline, the
  hard constraints, the verification bar, and the files it owns.
- The verifier is told to **try to refute**, to default to refuted when
  uncertain, **and to check the brief itself** — it has repeatedly found defects
  in the brief as well as in the work.
- After the batch: verify claims **at their symbols yourself**, fix what the
  verifier found, update `STATUS.md` and `OUTSTANDING_WORK.md`, commit, push,
  then dispatch the next.

**Serialize lanes that share a file** rather than forbidding the edit —
forbidding strands corrections. Tell every lane to **report** false prose in
files it does not own.

**Budget.** When the weekly budget is tight, cut work that does not need a lane
before cutting lanes: mechanical work already specified at its symbols belongs in
the main loop; prefer one lane on uncertain work over two on adjacent work;
**never cut or kill a verifier** (its lanes are already paid for). A batch killed
by the limit fails at dispatch — check `git status` for partial writes, then
relaunch.

---

## Non-negotiables

- **Never edit**: `reference/*.html` (both frozen snapshots), `.gitignore`,
  `project.godot`, any `Cargo.toml` without an owner ruling.
  `export_presets.cfg` is off limits except the owner's two scoped authorisations: the probe-scene `exclude_filter`, and
  the version fields `tools/bump_version.py` writes for a build the owner asked for (2026-11-17).
- **Declaring green needs both checks**: `cargo test --workspace` or `python -I tools/par_test.py` (never a crate
  subset) **and** `godot --headless --check-only --script` on every touched `.gd`
  plus `shell/app.gd`, graded on stderr containing "Parse Error" / "Failed to
  load script" — the exit code is unreliable. A visual change also needs its
  screenshots **opened and looked at, at every zoom it touches** (zoom gains
  detail is a hard requirement, owner 2026-10-17).
- **Probes are hermetic about settings.** Run each from a project copy with a
  unique `config/name` and a cleared user-data dir (Godot has no
  `--user-data-dir`), and a probe restores any persisted
  `cartalith_settings.cfg` setting it changes, at every exit path.
- **A golden re-baseline needs an owner ruling.** The golden numbers are our own records since `REFACTOR_PLAN.md` RR-4 (Ruling
  LE) and move only in a step meant to move them. Divergence ships `false` in
  `cartalith_engine::WorldParams::defaults()`, `true` in
  `cartalith_engine::params::defaults()`; new params need `PARAMS` + `JS_PATHS`
  rows. Prefer identity by **control flow** over identity by arithmetic. A
  deliberate engine improvement away from the legacy HTML is correct
  (`DECISIONS.md` §7p): fix the new pipeline, scrub the superseded approach,
  do not dual-path it.
- `OUTSTANDING_WORK.md`, `STATUS.md`, `MISTAKES.md`, `LARGE_ITEM_RULINGS.md` and
  this file are **main-loop owned**: a subagent edits them only as its brief says
  (the standing block has it close its own rows in `OUTSTANDING_WORK.md`, move their text to
  `archive/OUTSTANDING_DONE_LOG.md` and add its `STATUS.md` entry; the summary lines and neighbouring rows are the main
  loop's to correct on every hand-back), and **nobody writes them while a verifier is running** (verifiers fingerprint
  them).

---

## Owner priority for GUI work

**0. Anything the owner reported on glass, first.** Diagnose before fixing:
"it renders", "it can be operated" and "it can be FOUND" are three different
measurements.

**Then GUI conformance.** Done means 100 % parity with the Claude Design
reference canvases (PC, tablet, phone — `design/mcp-2026-09-07/` and the newer
canvases; the newer one wins). The owner waives the before/mid/after checks at
parity. Where a project document disagrees with a canvas, correct the document
in the same change.

Then the standing order: rows blocked on other work first, then unblocked rows,
then rows blocked on a design that does not exist, then rows blocked on the
owner (ask, with `AskUserQuestion`).

**The APK and the Windows exe** are built and dropped on the D: drive only when the owner asks (recipe in
`ANDROID_BUILD_SCOPE.md` §3.14, drop folder §3.15; verify the `.so` inside the APK is the one just built). Never install
a stale APK on the emulator — rebuild first. Never shut the PC down within 10 minutes of the last compile or export
(`MISTAKES.md` preflight, owner 2026-12-08: Syncthing uploads the build from D:).

---

## What is in flight, and what the owner still owes

Nothing here is state; derive it.

- **In flight:** `git worktree list` and `git status` first; a killed session leaves worktrees under `C:/cw/` and partial
  writes. Check `/workflows` or the task list for a running verifier: its refutations are work, not noise.
- **Open owner questions, held rows and blocked rows:** `OUTSTANDING_WORK.md` (Blocked, Held by the owner, and Owner
  questions still owed), plus each scope document's owner-question section.
- **Waiting on hardware:** the device passes are listed under "Device passes" in `OUTSTANDING_WORK.md`.
- **Next candidates:** the owner's next-in-order list at the top of `OUTSTANDING_WORK.md`; `STATUS.md` names the scope
  document for each subsystem.

A live source of real defects, productive every time it is opened: the contradictions in the project record
(`OUTSTANDING_WORK.md`).

## Environment recipes (re-checked 2026-12-12 against the repo; re-check before relying on one)

No hash or count here; derive them.

**Derive the state:** `git fetch; git log --oneline -30 origin/main`; `git worktree list`; `git status`; read
`cartalith-native/docs/STATUS.md` (Orientation) and `OUTSTANDING_WORK.md` (the owner's next-in-order list).

**Godot:** the editor is 4.8 with 4.8 export templates (Ruling KT), pinned outside WinGet. Call
`C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe`.

**Grey window after a pull:** rebuild the debug DLL (`cargo build -p cartalith-godot`) and run a headless `--import`.
The import strips the `;` comments from `project.godot`: back it up first and diff it afterwards. The owner has
uncommitted edits in `project.godot` and `MISTAKES.md`: never stage either.

**Windowed Godot and the phone: one windowed run, one phone install at a time (across agents).** Take the lock with `mkdir C:/cw/.win_lock` (fails if held),
release with `rmdir`. Run a probe's parse check first; a probe with a parse error hangs while holding the lock.
Never run two windowed instances, or two installs on the phone, at once.

**LM Studio (the local model server):** CLI `C:\Users\Vincent\.lmstudio\bin\lms.exe`, ROCm runtime
only, never Vulkan. The server listens on the LAN `0.0.0.0:1234` and is **left running by the owner's wish: never stop
or rebind it, and never stop Ollama by process name** (that leaves `llama-server` runners holding VRAM). Check `lms ps`
before loading: ask before switching a model the owner is using, and unload only what you loaded (owner, 2026-11-17).
Models: `qwen3.8-27b` UD-Q3_K_XL (with its vision `mmproj`) and `qwen3.5-0.8b`; `qwen3-14b` was removed 2026-11-29 and every live check now expects `qwen3.8-27b`. Best settings found: GPU offload max,
context 8192, parallel 1, flash attention on, MTP on, thinking off via `reasoning_effort` = `none`.

**APK recipe:** `ANDROID_BUILD_SCOPE.md` §3.14 (Gradle route, release preset, Godot's debug keystore supplied through the
environment, `tools/bump_version.py` first, a fresh `cargo ndk` `.so` under the shared `target`; the old
`android-dev` + `--export-debug` route is retired). Never a scene path on the export command line (it loops the splash).
`adb install -r` only. Drop folder and the Windows export's: §3.15. On the LineageOS phone check "Allow network access"
for the app.

**Rules to put in every brief (see `MISTAKES.md`, "Merged candidates"):** never `git checkout` a file with
uncommitted work; a mocked network test must use the product's real default URL; a fixture must be able to fail;
"new" actions reset every identity field including the project path.
