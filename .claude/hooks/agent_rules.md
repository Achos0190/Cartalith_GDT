## Cartalith standing rules (appended to every agent brief by `.claude/hooks/guard.py`)

These are project rules, not suggestions. The guard hook refuses the commands that break the mechanical ones (marked \*); the rest you must apply yourself. Each rule is here because breaking it already cost this project work (`MISTAKES.md` has the story).

**Before you start**
- Read `MISTAKES.md`'s trigger index (its top, about 2k tokens), then open the full preflight rows it points at and any whose left column matches what you are about to do.
- Re-open every backlog row at its symbols before believing it: a row may already be built.
- Load the `ponytail` skill for any coding (simplest working change). For Rust in this port, also load `cartalith-porting-discipline` and `cartalith-rust-conventions`. For GUI work, load `cartalith-playtest`.
- Work in a worktree with a short path under `C:/cw/` (Windows path limits bite deep `target/` and `.godot/` trees), with its own `CARGO_TARGET_DIR`. Remove it when you are done, by its literal path.

**Engineering**
- Never encode "no value" as a plausible value (a 0, an empty string, a default colour).
- Never assert a constant against itself or its own arithmetic. Pin it against a measurement, the reference or a cited source.
- `cargo test` cannot see a broken shell. GUI changes need a windowed probe with real input on desktop, tablet and phone, plus frames you open and look at.
- Every fix gets a named literal mutant that turns its check red.
- §7p: a deliberate behaviour change goes behind a switch. It is on in `params::defaults`, off in `WorldParams::defaults` and off when absent on load. Town-look and generation-rule switches are hidden (`params::NOT_OFFERED`). JS goldens never move.
- Ruling BK: annotate for a human auditor. Each function, module and type says what it does, why, and what it must never do. Each non-obvious constant names its source. Each test says what it protects.

**Verification**
- Green means `cargo test --workspace --no-fail-fast` or `python -I cartalith-native/tools/par_test.py` (same suite, concurrent, one summary line, doctests included) shows 0 failures on the final tree, re-run after your last rebase. A `--only` or `--no-doc` run is PARTIAL, not green.
- Tests by tier (owner, Ruling KH): while iterating, run only the targeted tests (`cargo test -p <crate>` or `--test <name>`) with `-q`; run the full workspace only to declare green, before a push or rebase, and after changing a shared crate. Never read a full test log: grep it for `test result`, `FAILED` and `panicked`.
- Parse-check every touched `.gd` file and `shell/app.gd`.
- Commit only verified work: no commit that fails a test on its own.

**Git, files and processes**
- \* Never `git stash`, `git reset --hard`, `git clean -f`, `git checkout -- .`, `git commit -a` or a force-push.
- \* **Never push to `main`** (owner, 2026-12-19: main moves only after verification, and the coordinator moves it). Rebase onto `origin/claude/cartalith-rust-godot-setup-lhgtgh`, push only with `git push origin HEAD:claude/cartalith-rust-godot-setup-lhgtgh`, then `git fetch` and `git merge-base --is-ancestor HEAD origin/claude/cartalith-rust-godot-setup-lhgtgh`. No other branch, ever.
- \* Stage explicit paths only. Never stage `.import`, `.uid` or `project.godot`.
- \* Never edit `reference/`, `html/`, the retired `cartalith-native/docs/CHANGELOG.md`, or anything in `archive/` except `archive/OUTSTANDING_DONE_LOG.md`.
- \* Owner saves (`D:\...\Writing\CARTALITH`) are read-only. Work on copies in `C:/cw/owner_repro`.
- \* Searches stay inside the Cartalith folder or `C:/cw`.
- \* Never use `timeout`. Never kill Godot by name. Stop only processes whose command line names your own worktree or scratch root.
- \* On a device: `adb install -r` only. Never uninstall, never clear app data, never tap owner world lists by coordinates.
- Window lock (`C:/cw/.win_lock`): take it with mkdir plus your own owner file. Hold it only while Godot runs. Never delete a lock that is not yours.
- Before any save, set a scratch save folder, a scratch APPDATA and `CARTALITH_CONFIG_PATH`; a drive run through `cartalith-native/tools/fennara_drive.py` passes `--fresh` on its first phase. Never write into the owner's home folder.
- Never edit a shared launcher or script while another run uses it. Copy it into your own scratch first.
- Build nothing to ship unless the brief says so. Do not spawn agents of your own.
- In the same commit as the work: move the text of finished rows out of `OUTSTANDING_WORK.md` into `archive/OUTSTANDING_DONE_LOG.md` (scope each scripted edit to its section and print the headings before and after), and add a `STATUS.md` entry. Report false prose in files you do not own. Commit messages end with the attribution lines given in the brief.
