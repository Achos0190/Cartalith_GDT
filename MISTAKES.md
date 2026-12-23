# MISTAKES.md

**This file is preemptive. Read the preflight table before you act, not after
something breaks.** The entries below it exist to explain *why* each rule is
there — every one is a mistake that actually shipped into this tree and was
caught by measurement, a verifier, or the owner. The `×N` is how many separate
times it has been made, which is the best available guide to what will go wrong
next.

Add an entry after a confirmed mistake or a user correction. Keep entries short,
specific, and project-related. Merge repeated mistakes rather than duplicating
them — raise the `×N` and add the new instance to the evidence. Do not record
transient tool failures or unverified guesses.

Compacted 2026-10-04 and again 2026-11-29 (Ruling IG): the preflight table is whole; each entry keeps its rule,
its cause, its check and its `×N`; session narratives are in `archive/MISTAKES_2026-11-29.md` and in `git log -p`.

---

## Trigger index — read this at session start and before the actions below

Grouped by the action you are about to take; `×N` is how often it has been repeated. Each item opens with the exact words of its row's left column in the table below (`grep -n '<those words>' MISTAKES.md`); open that row before you act. This index is a finder, not a substitute: the rows carry the cause and the check, and rows with no entry here are narrower variants, so when your action sits in a group still scan the table for its verbs.

**Scheduling, closing or filing a row**
- *Schedule or act on a backlog row* — re-open it at its cited symbol first; rows go stale in a day (×16)
- *Act on a summary's bucket* — re-read the row's full text; "ready" / "no decision needed" buckets were wrong (×16)
- *Write a diagnosis into a backlog row* — a row is a router, not a finding; a named cause propagates into every brief (×3)
- *Report that a feature does not exist* — one grep is not an absence proof; search the concept (×3)
- *Declare a list, a backlog* — read it end to end once before saying exhausted

**Pinning a constant, writing a test, mutating**
- *Write a test that pins a constant* — assert a literal or the independent thing it must equal, never the constant itself (×2)
- *Fit a constant (an exponent, a gain) against a measurement* — say which switches were on while you fitted it, and re-fit when the model starts covering one of them
- *Return, marshal or default a value that can be absent* — omit the key or dash it with its reason; never a plausible 0/""/default (×5)
- *Mutation-test* — Python only: exact literal, occurs-once assert, restore in `finally`; never sed; after any stop, compare the copy with the source (×4)
- *Write a backward-compatibility test* — a fixture of empty collections proves nothing about the installed base
- *Write a digest that answers* — the consumer must read exactly what the digest covers
- *Write a guard test whose expected file the test can rewrite* — keep the rules in a hand-written part it never rewrites, and fail on whatever its scan does not understand
- *Test code that restores, turns or replays the user's state* — run it from a world where that state was never made, not only from one the test filled
- *Gate a keep, carry-over or merge path with a digest* — seed the kept state so it differs from a fresh one, or a dropped carry-over is invisible
- *Put a check behind `#[ignore]`* — name the step that runs it, and run every ignored harness that reads what you changed (×3)
- *Write a script that proves a list or a copy complete* — match whole items, both ways, and take one out to see it fail
- *Add a probe in the same commit* — a probe earns authority by failing on the state before the change

**Quoting a number, a timing, "measured"**
- *Quote a timing or a benchmark* — median with min..max, harness alone, no point estimates in comments; on a busy PC compare processor time, not the clock (×4)
- *Write "measured" anywhere* — only for a number you just produced; elsewhere cite
- *Quote a count of call sites* — measure it in the same edit and paste the command
- *Report a census as the enumeration of a hazard* — a walk or a grep is a lower bound; "reachable" needs the input that fires it (×2)
- *Report a `cargo test --workspace` total* — count result lines against the floor; it fail-fasts (×3)
- *Attribute a number to a cause* — measuring the number is not measuring the cause
- *Read outlets, catchments or CB-R2 on a surface* — drain it first, or report the share that drains into pits

**Changing behaviour, output, formats, caches**
- *Change behaviour* — hunt the prose describing the old behaviour and re-run every drive naming it (×54)
- *Change generated output* — §7p: ships false in `WorldParams::defaults()`, true in `params::defaults()`; goldens never move
- *Add a switch that ships off for now* — no saved `PARAMS` row until it goes on; a row writes an explicit `false` into every project saved meanwhile
- *Add a capability, or write a staleness* — derive the list from the definition: every consumer path and arm
- *Change a file format's codec* — grep every reader in every language, probes included (the shell's `ZIPReader` is deflate only) (×2)
- *Upgrade a library that reads files people already have* — run old and new over the same sound and damaged files; pin what the library checks for you with your own test
- *Fix a stale cache or an invalidation bug* — enumerate every writer of what the cache depends on (×2)
- *Persist a per-user setting from a shell script* — go through `DccSettings`, never a second `ConfigFile` save
- *Write a loop whose size is in metres* — clip the window to the raster; time the worst case at 40 075 km
- *Fill, drain or breach hollows in a surface* — ask along how many directions its valleys were cut and its rivers run
- *Move where a thing is drawn* — re-measure every layer that pointed at the old point, at every zoom
- *Remove or merge a "duplicate" call, pass or function* — same code on different inputs or at a different point in the causal order is not a duplicate; equal outputs on test worlds prove nothing

**Declaring green and verifying**
- *Declare the work green* — `cargo test --workspace` in full and parse-check every `.gd` touched plus `shell/app.gd` (×3)
- *Land a ratchet, a pinned count or an allow-list while other lanes run* — re-run it on the merged tree; a sibling's test-only lines trip it
- *Reuse a `CARGO_TARGET_DIR` after moving to a new worktree path* — own target dir per path, or clean; stale `CARGO_MANIFEST_DIR` fails fixture tests with os error 3 (×2)
- *Test behaviour a unit test cannot reach* — `cargo test` cannot see a broken shell; windowed probe with real input
- *Grade a Godot probe as evidence for a Rust change* — `cargo test` does not rebuild the dll the probes load
- *Verify a visual change before committing* — open the screenshots at every zoom touched, and judge everything the change moves, not only its target
- *Declare a generated town right* — plot buildings, streets and wall in one picture
- *Measure a shape defect (a staircase, a jag) with a metric* — run it on the frame that showed the defect first; count what falls through each fallback of the fix

**Probes, drives, windowed runs**
- *Classify functions as safe to call* — read the callees too, not only the body
- *Build a mask or tolerance from sample runs* — judge it on a run it was not built from
- *Run a pixel probe* — `--headless` is not a rasteriser; every pixel comparison passes vacuously
- *Call a probe "only long", or write a wait in a probe that can time out* — find where the time goes first; a timed-out wait must print or fail
- *Let a drive or probe press Save* — scratch APPDATA does not make the save dialog scratch
- *Reproduce an owner's world in the app* — generate through the engine call, not `EngineBridge.generate` (×3)
- *Run the shell from a copy of a fresh worktree's* — copy the untracked `*.import` files
- *Run `godot --headless --import`* — strips `project.godot` `;` comments: diff and restore
- *Boot a windowed pass as the "tablet" or "phone" form* — size and `--force-touch` decide the form
- *Write a probe that PRESSES a control* — press its edges, not its centre
- *Read a value back through the framebuffer, or click at a pixel chosen from an earlier frame* — calibrate the 8-bit readback with a ramp and keep values off the dark end; re-read the frame after anything that re-lays-out the view

**GUI, form factors, touch**
- *Take the focus out of a text field in code* — the next keys are the shell's commands; one pair of them deleted a town
- *Raise a touch target to the 44 dp floor* — ask what the enlarged control now intercepts
- *Verify anything phone-shaped* — `--force-touch` on desktop is not the phone
- *Claim a screen "works" on a phone* — separate renders, can be operated, can be found
- *Add a control to a tool bar or options row* — check a thumb can reach the bar
- *Pass a stroke floor, line width or badge size* — a camera-scaled overlay needs a screen-px gate (×2)
- *Override a virtual* — grep the base for the same name and call `super` first
- *Call Java from GDScript* — a failed call is silent in a release APK; never pass `null`
- *Change anything an Android vault reads through* — a desktop vault never reaches the SAF handler; count its calls per action
- *Tell the owner (or a doc) which `adb logcat`* — run the exact command on a device first
- *Tap a device by coordinates after Back, an exit or a wait* — confirm Cartalith is still the top activity (×3)

**Agents, briefs, lanes, budget**
- *Let two worktrees build in one cargo target dir* — their workspace crates overwrite each other; one dir per lane, or a wrapper path per lane
- *Launch an agent whose model the owner named* — put `OPUS-REQUIRED` in the brief
- *Dispatch agent lanes* — one brief per lane, checked first; serialize lanes sharing a file
- *Write a stop-and-report gate into a brief* — a required output field: each gate HIT or NOT HIT (×2)
- *Work around an action the permission system denied* — stop and report
- *Edit a main-loop-owned doc while a verifier* — say so in the verifier's brief (×4)
- *Put a question, or a factual premise, to the owner* — verify the premise at the symbol and search the rulings; a list of what changed, and a study's claim, are premises too (×4)
- *Explain to the owner how a feature works* — trace the call path the live feature takes

**Git, files, processes, builds**
- *Shut the PC down after a build* — owner hard rule: not before 10 minutes after the last compile/export
- *Stop a process* — only by the PID you recorded at its launch; a file name or a start time also matches another lane's (×3)
- *`git stash` to compare against HEAD* — never; scratch copies or a detached worktree (also "Compare against HEAD while other lanes run" ×2)
- *Stage a verified-marker change* — apply the same edit to the working file (×3)
- *Commit a "clean" subset* — an intermediate commit may not build
- *Take or release the shared window lock* — release only a lock your own acquire created
- *Search for a file or symbol* — stay inside the Cartalith folder, never a drive root
- *Edit or mutate a source file from Python on Windows* — text mode writes CRLF, `sed -i` in Git Bash writes LF; write the endings back (×6)

**Rust/JS parity, ported code, docs and engine facts**
- *Write an oracle for a ported function* — the reference's errors are part of the contract
- *Build engine code from a Python prototype* — read the prototype against its specification's text; its bars carry its faults
- *Write a golden-risk item into a brief* — name the crate the goldens live in and check the change reaches it
- *Cite a line as evidence* — read the block that brackets it, not two lines
- *Write "it matches the design"* — quote the departures table
- *Name a biome from* — `classify_biome` is 1-based; `BIOME_KEYS[k - 1]`
- *Measure a footprint* — sample the lines, not the vertices
- *Place something "at the sea"* — the raster's sea is not the map's drawn sea
- *Gate a render stage on "km per output pixel"* — ask what the pixel is at each call site

---

## Preflight — find your trigger, apply the rule

This is the full table. Read the trigger index above first, then scan the left column
for what you are **about to do**. If a row matches, apply its rule before you start.

| About to… | Rule | Verify with |
|---|---|---|
| **Let two worktrees build in one cargo target dir** (to save disk or compile time) | **Do not, unless each lane sets `RUSTC_WORKSPACE_WRAPPER` to a pass-through exe at a path of its own.** Cargo names a workspace crate's output by its path inside the workspace, so `C:/cw/a` and `C:/cw/b` share one name and one overwrites the other. A changed signature then fails to build; a changed function body passes silently, and a gate tests the other lane's code. The wrapper's path is hashed into workspace crates only, so third-party crates stay shared; clippy sets that variable itself. (2026-12-22: the coordinator gave four lanes `C:/cw/merge-target`; the C-5 lane found it, and their gates were rerun.) | The crate file names in `target/*/deps` differ per lane, and a marker string put in one tree is found in that lane's test binary |
| **Remove or merge a "duplicate" call, pass or function** (refactor X1, T2, T7, M1, any similarity family) | Before calling two things duplicates, trace each one's **inputs and its place in the causal order**. The same function called twice on data that changed in between (settlements appended, a field eroded, a stage run) is two passes, not one. Equal outputs on the baseline worlds are not proof: they show only that today's fixtures do not exercise the difference. Ask what each copy is *for*; if the answer differs, keep both and say so in the code. (Owner correction 2026-12-21, Ruling LC item 15: FX-05 proposed dropping the second `consolidate` in `compute_civilisation`, but the first builds the base network's ways and the second runs after the junction hamlets and village pass add the settlement network around larger places.) | For each pair: name the data each copy reads and what writes it between them (a `git grep` of the writers, or the stage trace); state the purpose of each in one line. A "same output" claim cites the inputs proved equal, not a test-world run. |
| **Upgrade a library that reads files people already have (zip, zstd, a font or image reader)** | **Run the old and the new version over the same archives through the product's own readers, damaged ones included, and pin every check the library makes for you with a test of your own.** 2026-12-22, refactor FX-09 (zip 8.6.0 to 9.9.0): the lane's list of reading differences missed two shapes (an end record with a bad disk number or member count, a very long member name), and three mutants survived our tests, because "a wrong CRC is refused" and "a non-ASCII member is carried" were only ever the library's behaviour | A differential run over real, hand-made and randomly damaged files; a mutant that switches each check off goes red |
| **Reserve memory by a size read from a file** | **Cap it, or let the buffer grow.** 2026-12-22: `cartalith-io`'s `read_entry_bytes` calls `Vec::with_capacity(entry.size())`, so one damaged ZIP64 size aborts the whole process ("memory allocation of 2251799813685388 bytes failed"), which no error path can catch (step NQ-5 caps it) | Open an archive that declares an absurd size: an error, not an abort |
| **Classify functions as safe to call, side-effect-free or read-only (a dump, a probe's call list, an assistant tool)** | **Follow the callees, not only the body.** 2026-12-21, refactor G0-e2: a list of 271 `#[func]` readouts "chosen by reading each body" held `market_table_ready` and `get_roads_live`, whose callees start the markers' job thread (`market_points_ready` to `market_job_start`), and `vault_all_links`, whose callee reads the bound vault's files. The verifier found those three; a two-hop trace then found `vault_info` | Trace each listed function's calls two hops across every crate and read every hit (`refactor-r2-0-2026-12-21/lane-c/tools/reach_callees.py`); read a job counter before and after one call |
| **Build a mask, a tolerance or an "expected noise" set from sample runs** | **Judge it on a run it was not built from.** 2026-12-21, refactor G0-f2: frame masks made from two runs of one build left 3 140 px of `exportdialog` and 122 042 px of `factionhub` tablet outside on the third run, and masks from every earlier run still failed 7 of 18 cells on a fresh one. Agreement with the runs that made the mask proves nothing. A cell that cannot hold is reported, not gated | Leave one out: rebuild without each run in turn and count what leaks; 0 leaks in at least 4 held-out runs before it may gate |
| **Add a switch that ships off for now and will be turned on later** | **Add the struct field only. The `PARAMS` row comes in the commit that turns it on.** 2026-12-22, refactor C-2 preparation: `save_state` writes every row and `apply_saved_state` honours an explicit `false`, so a row that ships off keeps every project saved meanwhile on the old behaviour for good, and `rules_behind` does not offer the update, because it lists absent keys only. The plan's own rule had a second hole: opening a project never resets the live table, so one save holding `false` turns the fix off for every later project and new world until a restart (`REFACTOR_PLAN.md` D-2, corrected) | Open a save with `false`, then one without the key, then make a new world: all three must read on |
| **Write a guard test whose expected file the test itself can rewrite (a graph, a golden, an allow-list)** | **Keep the reasons in a part the test never rewrites, and make the scan fail on anything it does not understand.** 2026-12-22, refactor T8-c: `stage_graph.rs` compared the stage order with a file that `STAGE_GRAPH_WRITE=1` regenerates, and rewriting it is what every step that moves a stage does, so a wrong order regenerated the same way looks like a right one. Its scan also skipped what it did not know: 9 of the verifier's 18 edits passed unseen. Fixed with hand-written order rules (`A < B`, with the reason) and a list of every plain statement in a driver; a later reading still found an `else if` and work inside an argument passing | Make the wrong change, regenerate the file, run the test: still red. Then feed it forms it was not written for |
| **Test code that restores, turns, replays or merges the user's state** | **Also run it from a world where that state was never made.** 2026-12-22, refactor FX-08a: turning the map ("Center landmasses") indexed the painted-borders grid, which is empty until a border is painted, and panicked; the towns were lost. 197 checks were green, because the lane's case always painted a border first. The same turn forgot what the user had removed, because no case removed anything before it | For each optional thing the code touches: one case without it, one with it, one with it removed again |
| **Gate a keep, carry-over or merge path with a digest** | **Seed the kept state so that it differs from what a rebuild makes.** 2026-12-21, refactor G0-b: GT-world's keep route digested six carried fields (roster, religions, timeline, year, `place_extras`, `names_tracked`) that all equalled fresh ones, so a mutant dropping `civ_merge`'s roster line moved 0 lines while the gate read green (`world_digest.rs::seed_carried_state` fixes it) | Comment out each carry-over line in turn; each must move exactly its own field |
| **Take the focus out of a text field in code** (a save that commits typed text, a rebuilt panel, a closing dialog) | **Do not, unless the user pressed something that ends the typing.** Without the field, the next keys go to the shell as commands. 2026-12-23, the close button lane: to save half-typed text, every save released the field's focus. Type in a town's name, Ctrl+S, Delete to mend a letter, Enter: Delete opened "Delete place?" and Enter said yes, 220 towns became 219, with no undo. Now only "Save and …" in the exit question takes typed text over (`confirm_unsaved_world`) | A probe leg that saves in the middle of typing, by each way of saving, and then presses Delete and Enter: the text changes and nothing else (`_closebutton_probe.gd`, leg `typing`) |
| **Write a script that proves a list or a copy complete** (texts old and new, records, an inventory) | **Match whole items, in both directions, and say what counts as an item.** 2026-12-23: the GUI texts' script accepted a text when its pieces stood anywhere in the list, and printed EQUAL while three texts were missing | Take one item out of the list, then put a wrong one in: the script must fail both times |
| **Put a check behind `#[ignore]`, or change something an ignored harness reads** | **Nobody sees an ignored check fail.** Name the step that runs it, and when you change a stage, run every ignored harness that replays it, not only the 12 baselines. 2026-12-23: `gf0_bars` had panicked on its first world since about 2026-12-01 (its replay of the ice likely lacks the snowline in metres), three weeks unseen, until SW-1's join ran it. Earlier cases: "A 'no-op' generation change shipped without running the ignored baselines" below | `grep -rn '#\[ignore' crates --include=*.rs` for harnesses that name the stage; the run's result line, not its presence in the file |
| **Land a ratchet, a pinned count or an allow-list while other lanes run** | **Re-run it on the merged tree, and expect a sibling lane's test-only code to trip it.** 2026-12-21: the layering ratchet (`layering.rs`, `GODOT_FREE_CEILING`) was green on its lane and lane A's world digest green on its own; merged, two layering tests went red on lane A's `#[cfg(test)]` lines. Neither lane could see it alone | Merge the siblings and run the ratchet before calling either lane done; a raised pin names the step and says the lines are test-only |
| **Shut the PC down after a build** | **Owner hard rule (2026-12-08): shut down no earlier than 10 minutes after the last compile/export finished**, so Syncthing can upload the new APK and exe from the D: folder. 2026-12-08 morning: the build agent finished at 04:40 and `shutdown /s /t 60` ran at 04:41; Syncthing did not finish uploading the build (owner: "it prevented syncthing to upload it correctly") | Note the build's finish time; issue `shutdown /s /t 600` (or wait) so the PC goes down at least 10 min later, and never later than the owner's latest shutdown time |
| **Override a virtual (`_input`, `_gui_input`, `_unhandled_key_input`, `_ready`) in a class that extends a shell base (`shell/app.gd` extends `DccShell`)** | **Grep the base for the same name and call `super` first, or say in a comment why not.** `app.gd::_input` (2026-11-17, ring clicks over dock panels) replaced `DccShell._input` with no `super._input(event)`: for 19 days a press on the map no longer closed a floating dock (Ruling DU Q8) and a tap no longer dismissed the first-run coach tips, and `_coachtip_probe` leg L1 sat red as "red on main" (OUTSTANDING_WORK, 2026-12-05) until the 2026-12-06 pass read the two `_input`s side by side. A probe that is red on main is a finding to diagnose, not a baseline | `grep -n "func _input" shell/*.gd` lists every override of one name; `_coachtip_probe` L1 on the phone, and a mutant that turns `super._input(event)` into `pass` turns it red |
| **Read a drawn magnification from `get_screen_transform()` on the tablet (a glyph's raster, a hairline, an oversample), or capture a frame through Fennara** | **The tablet's dp unit is the root window's `content_scale_factor` in mode DISABLED, and `get_screen_transform()` does not carry it**: it read 1.000 under a root factor of 1.1 in the real shell (2026-12-05, `tools/menu_visual_drive.gd` ICON and OVS lines); it carries only a sub-window's own CANVAS_ITEMS factor (the phone's windows). Read `DccIcons.canvas_unit`. Shipped until 2026-12-05: every `DccIcons` glyph, the popup marks, slider dots, switches and the window ✕ were rasterised at layout size and magnified 2.225x on the Pad 3 (owner: "symbols quickly unsharp"). Two harness traps from the same check: Fennara's `ctx.capture(label)` downscales to 1 280 px unless given a max resolution (a 1600 x 900 frame came back 1280 x 720, so no 1:1 crop was possible), and a popup's `Window` rect includes its shadow margin (Theme's ended 43 px past a 900 px screen while its panel and last row sat on screen): measure the drawn panel, its first child. **The same gap bit `DriveCtx.rect_of`** (2026-12-07, Ruling JJ): it clicked `get_screen_transform()` rects, which are root units, while the root's `push_input` takes window px, so at the PC's UI scale 150 % every click landed at two thirds of the target and missed the menu bar; it now multiplies by the root's `content_scale_factor`. **And `DriveCtx.dump_ui`** (2026-12-08): its on-screen filter stayed in root canvas units against `rect_of`'s window px, so at the tablet's UI scale 1.5 the worlds grid's "Continue without a world" (x = 1413 px of a 1123-unit canvas) was never listed; `jr_lock_drive.gd` read the missing tap as "the click missed", blamed `rect_of` and emitted the button's signal instead. It now uses the root window's size; a real click at `rect_of` had pressed it all along. `menu_visual_drive.gd`'s OFFSCREEN and ACCEL checks still mix the two at a root scale other than 1. | `tools/tabsharp_probe.gd --factor 2.225` exits 1 when a 15 px glyph is not 33 texels; `ctx.capture(name, 4000)` |
| **Tell the owner (or a doc) which `adb logcat` tag or filter to read** | **Run the exact command on a device and see it print the lines before writing it down.** 2026-12-01: STATUS, OUTSTANDING and MISTAKES told the owner to run `adb logcat -s cartalith-gen` (the `tracing` target `gen_watch::TARGET`); on the 6T, build v.26.12.01-001, the Android logger tags each line with the Rust module path (`cartalith_godot::gen_watch`, `cartalith_godot::progress_bridge`, `cartalith_godot::bank_site`), so `-s cartalith-gen` prints nothing. The tag was quoted from the source, never from a device. The Rust comments now carry the working filter (`gen_watch.rs`, `progress_bridge.rs`, and the last one in `lib.rs`'s generate, fixed 2026-12-09) | `adb logcat -v time \| grep cartalith_godot` during a generate shows `generate` and `absorb` steps; quote only a filter you have seen match |
| **Write a loop whose size is in metres over a raster whose cell size is not fixed (a town's water band, a setback, a stamp)** | **Clip the window to the raster before walking it, and time the worst case at 40 075 km, not at 800 km.** 2026-11-30 (the 004 "hang at stage 10" report): `finish_water_ctx`' river-band stamp walked a `(2r+1)^2` window per step and tested each cell against the 77 x 57 raster inside the loop; at 800 km a river is metres wide, at 40 075 km it is kilometres, and one town's context took 28 to 40 s (seed 123). Also: **a progress readout that stops before the work does is a hang report waiting to happen**; the engine's stage 10 is ticked at the end of `generate_terrain`, and the civilisation layer, the render warm-up and the markers' table that follow report nothing (`gen_watch`) | Count the cells the loop visits against the raster's size (`a_river_band_wider_than_the_raster_costs_no_more_than_the_raster_a_step`); sweep seeds at world scale and read the slowest single town (`CARTALITH_SLOW_TOWN_MS`), not the mean |
| **Explain to the owner how a feature works from one function you grepped** | **Trace the call path that the live feature actually takes, not the first function whose name matches.** 2026-11-29: I told the owner the planner's river current came only from slope (`jp_river_condition`); on channels it already comes from discharge (`JpWorld::channel_score` + `condition_from_score`, Ruling CD), and `jp_river_condition` is only the fallback. Ruling IM was scoped on that wrong premise (`RIVER_LEG_CURRENT_SCOPE.md` corrects it) | Name the caller chain from the UI or bridge entry point down to the function before stating the behaviour |
| **Launch an agent whose model the owner named (a verifier "on Opus high", a reviewer)** | **Put `OPUS-REQUIRED` in the brief.** The guard hook falls back to Sonnet high when the Opus slots are full, and says so only in its reason line. 2026-11-29: queue item 5's verifier, owner-named Opus high with a Fable advisor, ran as Sonnet 5.5 because two Opus builders held the slots | The agent's first line or report names its model; if it differs, re-run the owner-named pass |
| **Reproduce an owner's world in the app from its parameter list** | **Generate it by the engine call** (`WorldGen.set_params` then `generate_sized`, then hand it to the shell as `EngineBridge._finish` does). `EngineBridge.generate` restores the current rules for a new seed and sets the sea level and four experimental flags from its request's defaults, so the world it makes from the same list is another world. ×2, 2026-11-23 (Ruling HM: two windowed runs on seed 532187 framed nothing, there was no settlement at the owner's cell) | Before measuring, assert a settlement at the cell the owner named (`tools/town_bank_drive.gd`, `HM_PARAMS` with `HM_CELLS`). **×3, 2026-11-23 (Ruling HQ):** not only for an owner's list: frames of census towns by index (`HM_TOWNS`) made through `EngineBridge.generate` framed a hamlet where the census's index was a capital. Pass `HM_PARAMS` (an empty file does) so the shell makes the world by the engine call, as the census does |
| **Measure a footprint (a town, a wall, a road) against a region** | **Sample the lines, not the vertices, and say which line is drawn.** A wall or street with an end on each bank and no vertex in the water scores 0 on a vertex count. 2026-11-23 (Ruling HN): the HM census read "wall ring vertices 1-32 over a stroke" while walls ran 400 to 1 300 m into the river as spikes, and "0 buildings over the river" on a town whose houses stood up to 160 m **outside its own box** over a river the town had no water for | `town_measures::footprint_over` (4 m samples, ends included); a unit test with a line that crosses and has no vertex inside |
| **Place something "at the sea" from a town's water raster (`SetbackCtx` `SEA` bits, `open_water`)** | **The raster's sea is not the map's drawn sea**: the map draws a river mouth's open water as sea under the river's stroke, and a box's sea can lie across the town's river. 2026-12-06 (Ruling JA): the first sea quay build laid seed 483920 #7's "sea" quay on its river bank 125 m from the drawn sea, the owner's 532187 #5's inside its 385 m wide river, and #21's across its river; the counts (quays laid, works distance from the market) looked right | Plot the town with the dump's drawn lattice and read the works' gap to drawn sea (`ja_table.py`, `evidence/coastal-setback-ja-2026-12-06/`); exclude cells under the centreline band and `GenOpts::drawn_rivers`, and require a dry line to the market |
| **Keep one drawn line clear of another (a wall behind a street, a label off a road)** ×2 | **Measure against the drawn strokes, not the centrelines, in every look that draws them.** Each stroke takes up half its drawn width (plus any casing) on each side, so the clearance is the sum of both half-widths, read from the drawing code of the widest look (the City Viewer has two: the default map look, `urban_layout_look.gd`, draws wider than the ink plan, `urban_layout_draw.gd`). Round 2 took the ink plan's widths and still left 147 m of #3's quay under the wall in the default look (second verifier, 2026-12-20). Measure the overlap on the finished geometry. The straight-shore wall (`76208600`) kept a taper clear of street centrelines and still covered 163 m of quay on 483920 #3; its constant's doc claimed "never simplified onto the street", which was false (verifier 2026-12-20). Fix: `wallhug::ShoreStreet`'s band from the shell's `WALL_W` / `W_FILL`. | Test: a stroke-overlap assertion on the result, with a mutant that drops the band. Check: `vover.py` in `cartalith-native/docs/evidence/straight-shore-wall-2026-12-19/tools/` |
| **Move a wall, road or boundary past lots or houses, or frame the result** | **Judge each lot by its footprint, not its centre, and frame the whole changed stretch.** Houses are built to a lot's edges after the line, so a lot whose centre is spared can still put houses under or outside the line. Round 3 of the straight-shore wall spared lots by their centres and put about ten houses for 140 m under the wall on 483920 #7, north of the crop the frames were centred on (third verifier, 2026-12-20). Fix: `wallhug::lot_under_stroke`. | Measure houses under the line and newly outside for every changed town, before and after (`covered.py` in `cartalith-native/docs/evidence/straight-shore-wall-2026-12-19/tools/`); frame every changed town at x1 |
| **Resolve a rebase or merge conflict with a script, then `git add` and continue** | **Chain the script, the marker check, the add and the continue with `&&`, so a failed resolve stops there.** A Python resolve that crashed (its regex expected LF in a CRLF file) left the markers in; the next `git add` staged them, `rebase --continue` committed them, and they were pushed (straight-shore wall round 4, 2026-12-20, fixed in `bfe6ebe5`) | `git grep -l "^<<<<<<< " HEAD` is empty before every push |
| **Declare a generated town right from its counts** | **Plot it and look: buildings AND streets AND wall in one picture.** 2026-11-23: Ruling HM shipped the owner's own town (seed 532187, cell 1478, 1159) with 1 993 houses and **no street** on its market's bank (a sweep kept only the largest street component, which was the far bank's), and reported it as "0 corners over the river, houses 90 %". Counts cannot see a missing layer | `_towncensus_probe.gd --dump` then `plot_town.py` for every town named in a report, before the report is written |
| **Measure a shape defect (a staircase, a jag) with a metric** | **Run the metric on the frame that showed the defect before trusting it on others, and count what falls through each fallback of the fix.** 2026-12-20: Ruling IB's shore-wall fix (`774e2eb3`, `wallhug::settle_on_shore`) was judged on ten towns by `shore_metric.py`, whose `stairs` needed all three sides of a step at 50 m or less and whose shore was the sea and lake boundary or the viewer's open-water shore. On a river drawn 796 m wide along a shallow diagonal (483920 #3 at 384 x 288, the owner's "That wall should be straight") the 22 m raster's steps have 108 m treads and the shore is the river channel, so both modes read `shore_m 0`, `stairs 0` on a wall with 23 right-angle turns. The settle itself was intact; the run fell through its last fallback (one offset behind the furthest waterfront street left 22 to 40 lots outside), a case none of the ten towns had | `docs/evidence/straight-shore-wall-2026-12-19/tools/stair_metric.py.txt` (every water class, no tread cap) over every walled town of two worlds; for a fix with fallbacks, print per run which candidate stood (`SWALL_DBG` in that README) |
| **Run the shell from a copy of a fresh worktree's `godot-project`** | **Copy the owner's `*.import` files into it** (they are untracked). Without `fonts/*.ttf.import` a preload fails, `urban_layout_draw.gd` does not compile, and the run goes on: the City Viewer and the map's town layer draw nothing and the checks that do not look at pixels still pass. 2026-11-23 (Ruling HN): a whole set of before frames showed pins on an empty plate. **Do not copy the owner's `.godot/` into an older commit's copy**: its class cache names classes that commit lacks, `app.gd` fails to parse and a windowed probe hangs holding the window lock (2026-12-08, the September tree); delete `global_script_class_cache.cfg` and run `--import` in the scratch copy | `grep -c "SCRIPT ERROR"` on the run's log is 0, and one frame opened before the rest are taken |
| **Let a drive or probe press Save in the real shell** | **A scratch APPDATA does not make the save dialog scratch.** `DccBrowseDialog.home_dir()` answers USERPROFILE, which runs must never override, so 2026-12-09 `generated_labels_drive.gd` G7 saved `world_<seed>.ctl` into the owner's home folder (deleted; older `world_*.ctl` there from 2026-12-08 runs may be the same leak). Call `DriveCtx.scratch_save_dir(ctx)` before Save and refuse to press Save when it moved no dialog (or set `[storage_roots] projects` in the scratch config, as the `*_mutants.py` do); run a drive's first phase with `fennara_drive.py --fresh` | `ls ~/world_*.ctl` before and after the run: no new file; the drive's saved path begins with the scratch root |
| **Move where a thing is drawn (a marker, a town's origin, a quay)** | **Measure every layer that pointed at the old point against the new one, in the frame each is drawn in, at every zoom.** Rulings HG and HM moved the markers and the towns to the bank and gated them against the rivers; no gate compared the roads, which still ended at the cell, so they ended in the river, beside the town or short of the marker (owner, 2026-11-23: *"routes seem to miss settlements and connect to points they no longer sit"*). Measuring it found the roads had always been drawn half a cell off (at the cell's corner, `p / gw`, while markers, towns and rivers stand at `x + 0.5`): 2 px at the opening view, 126 px at x64 on a 384 grid | `_roadattach_probe.gd` (road end to the town's street and marker at x1/x4/x16/x64, crossings the attach made) and `tools/road_attach_drive.gd` in the real shell; a frame of the town at x64 opened and looked at |
| **Bind a town (or anything) to "the nearest" of several lines at a junction** | Two runs share the junction's own vertex, so "nearest" is a coin toss. Say which is meant (here: the one the map draws wider through the box) and test it with the two at the same distance. 2026-11-23 (Ruling HN): towns stood on the trunk's bank were bound to the tributary that ends there, and the layout split the land past that end into two "banks" (capitals at 29 to 35 % of their target) | A fixture with both candidates within the bind distance, the wanted one farther |
| **Stage a verified-marker change into the index by patch while the working copy keeps the old text** | Apply the same edit to the **working file** too, or the next `git add` of it commits the stale "pending" back. ×3, 2026-09-28 (`d71824e`, `593df62`, one caught) | `git show HEAD -- STATUS.md \| grep '^-.*verified by the main'` empty after every commit touching STATUS.md |
| **Call Java from GDScript (`JavaClassWrapper`, `AndroidRuntime`)** | **A failed call is silent in a release APK and answers `null`.** Never pass `null` where Java takes a `String` or `String[]` (only object parameters accept it; pick an overload whose nullable parameters are objects); never call a Java method whose name `Object` also has (`get`, `set`, `call`, `connect`), because the Godot method answers first; and print the failing step yourself, because the wrapper only stores Java exceptions (`JavaClassWrapper.get_exception()`). 2026-11-23: the vault's SAF driver called `query(uri, cols, null, null, null)` and `perms.get(i)`, and connecting a vault failed on the Pad and the 6T with no log line (read at Godot 4.7.2's `java_class_wrapper.cpp`, `JavaObject::callp`, `binder_common.h`) | A fake that applies the wrapper's argument rule (`_vaultpadsaf_probe.gd`), and a logcat line per attempt on the device |
| **Change anything an Android vault reads through (the SAF handler, a vault window rebuild, a whole-vault bridge call)** | **A desktop vault is an `FsVault` in Rust and never reaches `vault_saf_handler.gd`, so every desktop run, probe and drive was blind to what an action costs on Android.** 2026-12-12: each vault action on the owner's 203-note vault froze the Pad 1 to 2.5 min; counted off-device on 2026-12-13, one note open asked the provider for about 700 folder listings (every op re-walked its path) and up to 800 note reads (the private badges cleared on every open, unlinked mentions confirmed three times). The backlog row named "a stale SAF document id" as a candidate for the "Save refused" line; it was a status line never replaced. Count, do not guess: run the action in the real shell over `tools/saf_fs_driver.gd` and read its per-op counts (`tools/vault_io_count_drive.gd`) | `vault_io_count_drive.gd` (a bar on listings and reads per action) and `_vsafcache_probe.gd` |
| **Schedule or act on a backlog row** | Re-open it at its **cited symbol** first. Rows go stale within a day; "already done" is a valuable finding | Name the symbol you opened, not the row's text |
| **Return, marshal or default a value that can be absent** | **Omit the key**; callers use `has()`. In UI, dash the field **with its reason** | Render over real data; count rows showing a bare `0`, `1.0`, `"none"` or empty |
| **Write a test that pins a constant** | Assert a **literal**, or the independent thing it must equal. `assert_eq!(x, THE_CONSTANT)` holds for every value | Mutate the constant; the test must go red |
| **Change behaviour** | Hunt the prose describing the old behaviour: comments, tooltips, `_todo` reasons, the row's own cited location. **And re-run every drive that names the node you moved, not only the one written for the change**: the desktop's L2 table moved into the Context panel on 2026-11-29 and `ladder_drive.gd` was updated, but `ladder_fix_drive.gd` still looked for `LadderTable` under the strip and stopped on a null for two weeks, unseen until the 2026-12-12 timeline pass ran it **A version number is behaviour too (2026-12-22, ×54):** FX-10c raised `URBAN_RULES_VERSION` to 31 and left a save fixture with a town frozen under 30, so `_damagedsave_probe.gd` went red, rightly, and the next lane had to prove it was not its own fault. Grep the fixtures for the old version. | Grep touched files for the old behaviour's vocabulary; `grep -l "<NodeName>" godot-project/tools/*.gd godot-project/_*probe.gd` and run each hit on the form that changed |
| **Write a digest that answers "same inputs" (a fingerprint, a cache key over rounded values)** | **The consumer must read exactly what the digest covers.** Round the inputs to the digest's quantum before they are used, or hash their exact bits. 2026-11-30, TL-5: `site_hash` rounds river paths to 0.1 m while the town generator read them unrounded, and one ulp on a river path re-lays 18 of 36 towns; an arm64 phone's recomputed river drew a town differently with its digest agreeing (`town_freeze::snap_world_inputs`) | Move each covered input by one ulp; the consumer's output must not move |
| **Add a capability, or write a staleness/cache key** | Derive the list from the **definition**: every consumer path, `match` arm, **every argument of the function you guard**. **Attaching a capability to a context is not the consumer reading it** (2026-09-24: `with_lakes` attached to both export paths moved 0 bytes; `BakeFields::pixel` had no lake branch); **marking a key hidden is not every surface hiding it** (2026-12-21, CB-9: `params::NOT_OFFERED` was documented as "no surface offers it", but only the command index read `offered`; the WORLD workspace drew every hidden row since Ruling IB, found by a windowed probe, `_cb9_probe.gd` C2) | Change each input, confirm the dependent reacts; **measure the bytes that move** |
| **Quote a timing or a benchmark** | Median with min..max. Run the harness **alone**, never under a parallel suite. No point estimates in doc comments. **A per-frame counter may report an earlier frame:** `viewport_get_measured_render_time_cpu` lags 6 frames on this desktop (GLES3), and `Performance` monitors refresh about once a second, so neither can be set beside the same frame's wall time as read. 2026-12-08: "11 ms outside rendering" was the lag; aligned, the render time accounted for it **×4, 2026-12-23: a "slower" from a busy PC.** The look lane timed five pairs by the clock while other lanes compiled, found the whole map 6 to 11 % slower and named a likely cause. Its check used the processor time of the process, base and tip in turn, a new sun for every draw (a second draw under the same sun reuses the first one's light), and found 0.4 %; one tree run twice differed by 5 to 10 % (`refactor-r1.5-look-verify-2026-12-23/README.md` section 2). Before writing "slower", run one tree against itself: a difference inside that spread is no finding, and it gets no cause. | Re-run independently; beyond the stated spread = not a measurement. For a per-frame counter, find its lag first (correlate it against wall time at offsets 0..8) |
| **Time a cache's cold path through the app** | **Find who called first.** The shell may already have paid it: 2026-11-17 a probe timed `urban_layout_boxes`' "cold" call at 41 ms because `ViewportHost.refresh_urban_boxes` had judged every town at world apply; with fresh keys through `WorldGen.set_params` it was 4.9-13.3 s on the main thread, and the design was changed | Force new keys on the engine directly (not through the bridge's setter, which re-asks inside its own call) and time that |
| **Write "measured" anywhere** | Only for a number you **just produced**; elsewhere-figures are cited | Reproduce it from the command shown before it enters a decision record |
| **Declare the work green** | `cargo test --workspace` (never a crate subset) **and** parse-check every `.gd` touched plus `shell/app.gd` | The Rust suite cannot see a broken shell; both required |
| **Reuse a `CARGO_TARGET_DIR` after moving to a new worktree path** | **Give each worktree path its own target dir, or `cargo clean` it first.** Cargo does not rebuild when the workspace moves (path crates fingerprint workspace-relative; a fresh checkout's sources are older than the artifacts), so `env!("CARGO_MANIFEST_DIR")` keeps the removed worktree's path. 2026-12-13 (BR-2): a debug dir built in `wt_br2_lb1` and reused in `wt_br2` failed 54 workspace tests with os error 3 (every fixture read), and earlier gave "cannot find `belt` in `cartalith_terrain`" from a stale rlib (×2). A test that skips when its fixture is missing would have passed vacuously | Before the workspace run, read the path baked into one test binary, or clean; a fixture test failing with os error 3 means this, not the code |
| **Change a file format's codec, names or layout** | **Grep every reader outside the crate that owns it**, in every language: the shell reads archives itself with Godot's `ZIPReader` (minizip, deflate only: it cannot decode Zstandard), and tools **and probes** read them too (×2: `_factionhub_probe.gd::_strip_entries` rebuilt a project through `ZIPReader`, wrote every raster back empty, and its FH9 red read as "the engine refused the save" until 2026-12-21). Route what they read through the engine's reader | Open a saved file in the real shell on the gallery path, and make a mutant of the new path turn the check red |
| **Test behaviour a unit test cannot reach** | Probe scene: `godot --headless <probe>.tscn`. `WorldGen` is a cdylib `GodotClass`, not constructible in a unit test | The probe runs and asserts, not just parses |
| **Run `godot --headless --import`** | It strips `project.godot`'s `;` comments. Avoid if you can | `git diff …/project.godot` empty; `git checkout --` if deletions only |
| **Save a patch, then restore files to move a worktree** | **Write the patch in its own call and check it (`ls -la`, non-empty) before any restore.** A chain `git diff > p && git checkout ... && git apply p` that the guard hook refuses writes nothing; re-sent without the diff step, it restored the files and the apply found no patch. 2026-11-29 (Ruling IL): a whole build's edits were lost and redone from the transcript | The patch file's size, printed, before the restore runs |
| **Mutation-test** | Python only: exact literal replace, occurs-exactly-once assert, BUILD_ERROR separate from SURVIVED, **restore in a `finally`**. Never `sed`, never a whole-file backup. **Grade a mutant against a control that is green**: 2026-11-30 the landscape control of the phone audit already had the defect, so two mutants of its fix read KILLED for the wrong reason. **Never sync the scratch copy while a mutant is running in it** (the sync overwrites the mutated file). **Never mutate a tree another cargo run is building or testing from, even with its own `CARGO_TARGET_DIR`, and a `--no-run` first does not protect it** (2026-12-07, Ruling JN: a measurement's `cargo test` re-checked the sources as the first mutant landed, compiled it in, and printed the fill rule's totals equal to the margin rule's on every world; a second target dir separates the binaries, not the sources). Mutants run alone, after every measurement in that tree. **Re-run a guard's mutants when a change moves the quantity it reads** (2026-12-15, CB-3b): lowering the causal ground left CB-3's 80 m bound over its `old_site_again` mutant's 76 m (survived; bound now 30 m), and made CB-0's mean-change guard cancel (-554.9 m against -553.1 m), so it now reads the raised share. **A forced stop skips the `finally`** (2026-12-22, FX-08b's check): the harness was stopped from outside, the mutant stayed in the project copy, and every later run on that copy was void. After any stop, compare the whole copy with its source before believing a later row | Zero MUTANT residue; hash file against pre-run value; the control's own BAD count is 0 before any mutant is believed |
| **Call a shell helper** | Grep `func <name>` first. `menus.gd` vocabulary: `_todo` / `_readout` / `_signpost` / `_live`; the wrong one has consequences | `godot --headless --check-only` on the file |
| **Change generated output** | Divergence ships `false` in `cartalith_engine::WorldParams::defaults()`, `true` in `cartalith_godot::params::defaults()`; new params need `PARAMS` + `JS_PATHS` rows. **A golden re-baseline needs an owner ruling.** A change that calls itself "a no-op where..." must **run the 12 ignored baseline tests** (`cargo test --release -p cartalith-godot --lib -- --ignored fh_r2_baseline:: g1_baseline:: --test-threads=1`) on a world the claim does not cover (40 075 km), not only its own test | Hash the same render before and after; identity by control flow beats identity by arithmetic |
| **Re-base a shared token / constant set** | Every *relationship* built on the old values is unverified: recommended pairs, hover lifts, contrast | Recompute deltas and contrast ratios; no test sees it |
| **Edit a main-loop-owned doc while a verifier is running** | The **baseline** is the point: a mid-run diff the verifier cannot attribute is reported as unexplained. **×4, 2026-09-13, main loop itself:** a "dry run" of a backlog normaliser wrote the LIVE `OUTSTANDING_WORK.md` because a `sed` path substitution silently failed. A script editing a guarded doc takes its target as a required argument, and the dry run asserts the path first | Hold doc edits until verdicts are in, or tell the verifier what the main loop will write and when |
| **Commit while a verifier is running** | Don't. A clean tree makes `git diff` empty for **everything** | If you must, `git diff <base> HEAD -- <path>`, never a working-tree diff |
| **Write a Workflow script** | **Escape every backtick inside the template literal**, including those in prose like `(1080, 2400)`; an unescaped pair makes JS call the preceding string as a tagged template | `node --check <script>` before dispatching (two dispatches lost) |
| **Read any shared file while lanes are running** | Any read, not only probe failures: a mid-batch grep of `export_presets.cfg` saw a lane's in-progress edit and wrongly told the owner no authorisation was needed | `git show HEAD:<path>` for any claim about what was true *before* a batch |
| **Read a probe failure while other lanes are running** | A concurrent lane's in-progress save can give a spurious *"Function X not found"*. **Re-run once** before concluding the code broke | A failure that does not reproduce was not a failure |
| **Assert on pixels** | A threshold is **palette-bound**; naming the palette in prose does not select it. The harness must **force** it and refuse otherwise (this machine boots light). **Measure a control state.** A dark-theme `> 23` test on a light capture makes every background pixel 251 | Assert the palette, or use a palette-agnostic measure (uniform-row / distinct-colour count) |
| **Read a layout that overflows the screen** | A `ScrollContainer` with an axis **DISABLED folds its child's minimum size into its own**, so overflow reaches every ancestor with no scrollbar. Three instances | Walk the tree for `get_combined_minimum_size().x` above screen width; find which ancestor it reached |
| **Add `clip_text` / ellipsis to a Label** | Collapses `get_minimum_size().x` to **1**; beside a `SIZE_EXPAND_FILL` sibling the label vanishes | Confirm the text still renders |
| **Pass a stroke floor, line width or badge size to a draw call on a camera-scaled overlay (`map_overlay.gd` is one)** | **×2, 2026-11-30:** `urban_layout_look.gd`'s map title judged a screen-px gate (`TITLE_MIN_BOX_PX` 480) and a 22-72 px size in local units, so it never drew on the live map (box 8 local px at x64) until `layout["title_k"]` carried the zoom. A literal like `1.0` or `maxf(px_floor, 1.2)` is LOCAL units: it is `zoom` screen pixels. Floors are `1 / _camera_zoom` (`_pin_line_floor()`, or the `px_floor` argument). 2026-11-17: landmark/POI pin outlines and wall-gate outlines were 38-180 px wide at x38-x150, read as the town layer's "dark teardrop smudge"; the probe that found it had itself placed the POI that drew it | Measure floor x camera zoom == 1 (a literal), and compare the region's mean luminance with the layer off; a near-black pixel count cannot see a brown mass |
| **Judge a pipeline stage on a dump named after it** (`S3`, `L`, an envelope) | **List what else is switched on when it is written.** 2026-12-15: CB-5's second run blamed stage 3 for 148/194/292 closed basins; the dump also held BR-3's folds (`tect.belt_folds`, on in every arm), and stage 3 alone held 45/93/93. The study, STATUS and an owner question carried the wrong number | Switch each later stage's field off in turn and re-count before naming the stage; a rebuild of the stage from its inputs must equal the dump |
| **Generate rows where each is derived from the one before** (gaps against middles, a staggered pattern) | **Check that the last row still covers the ground.** 2026-12-15: CB-5's whaleback rows lost one whaleback each, stopped inside the belt, and the bare part read as "1 closed basin". **And check that the spread survives**: each row was built from the middles of the last, so every length was an average of two, and the spread of lengths fell from 0.56 to 0.22 of the mean in 20 rows (a field of equal pills, seen by eye) | An assert that every row spans its extent; print the first and the last row's 10th and 90th percentile |
| **Read a frame as the engine's state** ("the stretched town loses its water") | A frame is the renderer's answer. Dump the data the frame claims to show before naming a cause. 2026-11-17: Ruling FQ's "246371 #11 loses its open water" blocked a switch for a day; the engine raster held no water in either layout, and the lake was a self-crossing river band filled by a triangle fan (Ruling FS). 2026-12-08: the planet-look frames of 2026-11-30 and 12-01 jumped straight to the target zoom, so a pyramid level drew with no parent set loaded and its smooth base wash was read as the engine's lowland ("4.8x short on texture"); with a gradual zoom the same camera reads 2.05x (`docs/evidence/planet-look-jq3-2026-12-08/`) | Dump the layout (`_viewerframe_probe.gd --dump`) and compare the field (`water_mask_runs`) with what is drawn |
| **Claim something covered is now visible** | The scene graph proves nothing under an opaque overlay. **Flip the flag and diff the framebuffer** | 0 pixels moved = inert; do not write the rationale into a comment before that test |
| **Change a widget's ink** | The contrast pair's *second* term is what is behind it. If one call restyles several widgets and only some get a background, the un-backed one is a **separate relationship** | Compute its pair too |
| **Grade a Godot probe as evidence for a Rust change** | `cargo test` does **not** rebuild `target/debug/cartalith_godot.dll`, which every `.tscn` probe loads. A probe after a `.rs` edit and before `cargo build` tests the *previous* engine | Compare `.dll` mtime against the `.rs` mtime and **state both** (once 11:35 vs 18:42: a batch proved nothing) |
| **Read `sample_cell()`'s (or any multi-valued optional field's) key with `Dictionary.has(key)`** | `has(key)` means "computed at all", not "the notable value". `s.water_body: Option<u8>` is `Some(0)` for **land**, so `d.has("water")` is true almost everywhere | Check the **value** (`d.get(key) != "land"`) for any field whose doc lists more than one non-missing outcome |
| **Cite a test file in a doc comment** | A `pub(crate)` justified by a named test depends on that name; `render.rs` cited `tests/geology_micro_and_sky_fields.rs` twice and it did not exist | `ls` every test path named in a doc comment you touched |
| **Write an oracle for a ported function** | The reference's *errors* are part of the contract: a brute-force exact Euclidean transform failed a correct jump-flood port (exact from one seed, approximate beyond) | Assert the reference's behaviour including approximations |
| **Build engine code from a Python prototype** (not the JS reference: a design, not a contract) | **Port the specification's text, and test each formula it states on a synthetic case; do not copy the prototype's arithmetic.** CB-6's round-4 prototype (`k6._place2`, `folds._place`) numbered each fold's axis `T = (total - 0.5 - e) / total` in storage order (middle, forward half, backward half), so the forward half ran backwards: every whaleback dipped just past its middle and ended blunt at one tip, where the text says `sin(pi t)^0.7` tip to tip. Its bars (ridge length, B3) were read on that surface, and the README carried them (2026-12-20, `cartalith-native/docs/evidence/causal-belts-cb6-rust-2026-12-20/README.md` section 2) | One straight fold on a synthetic grid, its profile printed (`tools/tfault.py`); the prototype re-run with only the fault fixed beside the committed one, and which bars move reported; a test and a named mutant on the rule in the port |
| **Build a fixture for a grid the app also fills** | Encode every "none" sentinel **as the live producer writes it**. `-1`-for-unclaimed let `jp_claimed_at`'s `>= 0` pass while the live grid (`0` = unowned) read every cell claimed | One test driven by the real producer's output; mutate the sentinel test, both it and the golden go red |
| **Re-resolve a citation late in a long pass** | A line number can drift (**148 and 241 lines** in files other lanes were editing; untouched files held) | Grep the quoted string; never jump to the line |
| **Conclude a thing does not exist from a directory listing** | `crates/cartalith-urban` has no `tests/` because fixtures live at `src/<module>/tests/golden.rs` (the milestone-16 golden: 3 139 lines), and a brief scheduled it as unbuilt | Grep the **symbol or content**: `grep -rn golden crates/<crate>/src` |
| **Write prose about another lane's subsystem in the same batch** | One lane removed a hardcode, the other shipped a note saying the hardcode was why a control was inert: true at dispatch, **false on arrival** | State the other lane's file as *of this batch* or re-verify after it lands; a cross-lane claim lives one wave |
| **Convert a replacing UI context into an appended one** | The **arm-another-tool path** gets missed: a single-answer `match` over the armed tool reaches its ordinary arms before any draft clause, so a live draft loses Commit/Discard and the new tool draws *its* Commit in the same slot | Enumerate every transition INTO the new state; probe each armed tool against a live draft |
| **Write a parent-type guard** | Ask *"does a sibling compete for my width"*, not *"which class is my parent"*. A `BoxContainer`/`HFlowContainer` list missed `GridContainer` | Enumerate every container that distributes the axis; assert one child of each |
| **Persist a per-user setting from a shell script** | **Go through `DccSettings`**, never a second `ConfigFile` load-and-save on `CONFIG_PATH`: `DccSettings` caches the file once and writes its whole cache on every setter, so a direct write is lost at the next unrelated setting save. 2026-11-29: the timeline ladder's per-device level read back "unset" after a session opened the vault and the Context panel | Save the setting, change an unrelated setting, read the file: the first is still there (`tools/ladder_drive.gd`, "the remembered level stayed 1 through L2") |
| **Gate a write on "is there anything to save"** | Ask the **whole** aggregate. A `vault.json` write gated on `links.is_empty()` dropped a map snapshot (the store also holds `vaults` and `snapshots`) | Assert a save holding **only** each member in turn survives a round trip |
| **Report a layout measurement** | One world is one sample; panel widths are content-dependent: an empty plan measured 190 px, three worlds 351 / 385 / 441 against a 280 px dock | At least three seeds; say which |
| **Convert a replacing context to an appended one** | A conversion is more than the artefacts the record names: Journey had a **fourth in another file**, a `build_results()` that cleared the shared body itself | Grep every file writing into the container; `queue_free()` on a shared parent is the tell |
| **Write a diagnosis into a backlog row** | A row is a **router, not a finding**; a named cause propagates into every brief ("the panel is dropdowns whose minimum is their widest item": there are no dropdowns). **×2, 2026-12-06:** the Ruling IY row and `COASTAL_SETBACK_RESEARCH.md` 9.8 said the four harbours still over B-FK1 were "the cases item 2 addresses"; their boxes hold over 2 % sea, so the under-2 % rule never reaches them (9.9). **×3, 2026-12-13:** the desktop `town_title` T2 row pointed at "the drive's `_drag` on a mouse form" first; the cause was the shell (a 2 px viewport resize slid the map 108 px at x64, `ViewportHost._keep_view_centre_on_resize`) | State the **symptom and measurement**; mark any suspicion as one |
| **Measure an effect inside a subset of pixels** | **Never pick the subset by the value under test.** 2026-09-24: LOD-D4's bar 1b correlated snow with northness only where `0.1 < snow < 0.9`, and an aspect term pushing shaded ground to full snow moves exactly those pixels OUT of the band | Select by an INPUT (the temperature the term reads); prefer an on/off comparison of the same pixels; if the effect survives term-off, it was never the term's |
| **Attribute a number to a cause** | Measuring the number is not measuring the *cause*: a fallback dab claimed in "the after column's maximum" measures **15.3 ms** vs a quoted **2.55 ms**. **A timing probe must not perturb the thing it times (2026-11-24):** a `print()` per overlay chunk (24 per refresh, to a piped console) made `set_camera_zoom` read **5.4 ms** against 0.94 ms, and a fix for the "cost" was built, then dropped when its own mutant showed no change. **A timer's start must be the call's own (2026-12-01):** `hang_repro.gd` printed `get_roads_live ms=t3 - t2` with `t2` taken before `urban_layout_boxes` and `build_color_texture`, and STATUS carried "1.3 to 2.7 s in the first `get_roads_live`" after a generate for a call that took 10 to 20 ms **Two things in the same frames are not cause and effect (2026-12-13):** step 1 of Ruling JY item 1 put notch 7's 30-42 ms frames on drawing the LOD tile nodes because they ran exactly while the tiles filled, and the next brief was built on it; per-frame traces showed the frames start when the roads layer swaps in, and ablations (tiles never drawn, no tiles at all) kept them. The cost was nine canvas primitives per road dash. Ablate the suspect before naming it. **A cause written beside a number is a claim too (2026-12-20):** CB-6 round 4 wrote that the erosion stand-in "counts in cells, so it cuts half as far" at finer cells. The number was right, 0.53 as deep at half the cell size, but at m = 0.5 the cell size cancels out of the coefficient. The cause is the area a router gives a cell on unconverged slopes (D8 and multiple flow directions alike), and km-scaled erosions show the same effect (`causal-belts-cb8-erosion-2026-12-20/cells.py`). **That correction was half a cause too (2026-12-20, ×2):** a floor on the area a cell drains cures a plane (1.005 as deep at half the cell) but not the noisy flank that failed (0.70): there the flow gathers into channels one cell wide, the other half (`causal-belts-cb8-cells-2026-12-20/README.md` section 2). Test a cause by curing it on the case that failed, not only on the simplest one. **A shared trait of the failures is not their cause (2026-12-20):** CB-8's four failing bare flanks were all 117-239 km wide, so O11 went to the owner as a width question and thrust sheets were advised for it. Three bare flanks as wide passed, and the sheets round found that two of the four fail for other reasons: a front on seas enclosed by land, and drainage inherited from the erosion's start (`causal-belts-cb6-sheets-2026-12-20/README.md`). Check the trait against the passing cases, and trace each failure, before a question is put on it. **A guessed path through later stages, when the stage itself did it (2026-12-20):** CB-8's README section 5 put 800 km 4242's far change (115 407 cells, 29-127 km from every zone) on "the late erosion" through the climate, with "patch edges [that] follow straight lines" read as rock or climate units, and "D1 is tested" as proof CB-8 stayed on its ground. Reading stage 5 against CB-8's own surface, before any later stage, showed CB-8 moved 108 444 of those cells itself: D1's ground (`E` over 10 m) reached 175 km out, and the straight lines were the envelope's toe. Read the suspect stage's own input and output first; a test that a stage keeps to its ground says nothing about how wide that ground is (`causal-belts-cb8-rust-2026-12-20/README.md` sections 5 and 12) **The cause a row names is not the only one (2026-12-23):** the plan gave one likely cause for the cliff at the date line, the crust's age, by reading. Every stage's output was then measured on both sides of the line, and each cure run alone: the noise in the crust's make-up was the larger half, and the age alone would have left most of the cliff (`refactor-r1.5-lc32-2026-12-23/README.md` section 1). The same week a three-pixel difference was put down to the glyph store, and a lane that varied one thing at a time refuted it (`refactor-r1.5-shell-finds-verify-2026-12-23/README.md` section 1). Trace the whole chain and run each cure alone before writing "the cause". | Measure the cause separately, or say the number and stop. Time with `Time.get_ticks_usec` pairs and print once, after the span; run the fix's **mutant** before keeping it |
| **Fill, drain or breach hollows in a surface** | **Ask along how many directions the valleys were cut and the rivers run.** A flood over four neighbours reads every canyon with one diagonal step as a closed hollow. The belt breach (`cartalith_terrain::orogen::breach_belt_pits`) filled such canyons to 50 m under their rims, and the river was then carved through the fill: three quarters of what it filled on 18 wide maps (LC-31, 2026-12-22). Today's order hid it, because the rivers had opened those steps before the breach ran | A canyon that runs over corners keeps its bed; a true hollow is still filled; count the cells raised by more than 50 m before and after |
| **Read a drainage measure (outlets, catchments, CB-R2, river counts) on a terrain surface** | **Drain the surface first (a priority flood with a small epsilon, the stand-in for the engine's late breach), or report the share of the ground that drains into a pit.** Plain D8 with no fill gives a cell in a closed basin no outlet, so that ground silently drops out of the count. CB-6 round 4 (2026-12-19) read CB-R2 on undrained stage-5 surfaces and after the erosion stand-in. There, 2-55 % of a belt drained into pits (`stuck` in `causal-belts-cb8-erosion-2026-12-20/results/`). The folded verdict held once drained, but 1 600 km 12345 `0+` on the bare belt read 1.60 and 3.28 where the drained surface reads 0.66 and 0.90. A rule written to protect a reader must cover the surfaces it reads, including an erosion's output | `cb8.py run` prints `stuck` beside every reading; a reading on an undrained surface with `stuck` over a few per cent is not a reading |
| **Send a gesture to the app from a probe (`InputEventMagnifyGesture`, `InputEventPanGesture`)** | **`Input.parse_input_event` delivers a gesture twice in one frame** (Godot 4.7.2: a bare node's `_input` counts 2; a motion or key counts 1), so a factor-1.3 pinch zoomed x1.69 and the labels-cull lane sent its square root instead of asking why. `Viewport.push_input` delivers once. `ViewportHost._input` now drops the repeat of a magnify. Measure the ratio before compensating in a probe. 2026-11-28 | `tools/pinch_drive.gd` (its DIAG lines count deliveries per event kind) |
| **Send a finger from a probe through `push_input` (a touch and its mouse twin)** | **Copy the engine's pair exactly: the twin first, stamped `device = InputEvent.DEVICE_ID_EMULATION`, then the touch.** Device 0 and the reverse order passed on 4.7, then read as three false 4.8 regressions (a swipe selecting text, strokes ignored, a dropdown without its coast). Where the main window is the host, `Input.parse_input_event` with a touch makes the twin itself. 2026-12-15 | `Input::_parse_input_event_impl` in the engine's source; `_flingscroll_probe.gd::_down`. 2026-12-20: `_ve3_probe.gd`'s `_mouse` pushed the twin ALONE on the touch forms; a plain `Button` in a SubViewport with no app gets 0 `button_down` from it and 1 from twin plus touch on 4.8, so the phone leg's "Open to edit" did nothing and the leg returned at 78 of 145 checks (a red check hid 67 unrun ones). 2026-12-20 sweep: the same twin-alone helper was copied into 15 more probes (`_ve0` to `_ve10`, `_cmp`, `_notefolder`, ...; `_ve4` ran 4 of 79 checks, `_ve5` 3 of 90, `_ve7` red 37 of 44) and the touch-then-twin order into 39 (`_edfc` red 5 of 154, green 185 after); `_finger_helper.gd::push_twin` is the one shared helper now |
| **Rely on a tool that a package manager installed (Godot, a JDK, Gradle)** | **Pin the version you export with outside the package manager, and check `--version` before a build.** WinGet replaced Godot 4.7.2 with 4.8 in its own folder, and an editor without templates of its exact version cannot export; the JDK folder was renamed the same way twice. 2026-12-15 | `TOOLCHAIN.md` "Godot"; `ANDROID_BUILD_SCOPE.md` §3.14 step 2 |
| **Put a non-ASCII symbol in user-visible text (a chip, a menu title, a tooltip, an icon table)** | **Check it against the font that draws it, not against the Windows frame.** Windows falls back to Segoe UI Symbol for any codepoint the bundled faces (Fira Sans, Plex Mono) lack, so the frame looks right; on Android only a font the device really carries rescues it, and Godot's Android fallback does not reach Noto Sans CJK. 2026-11-29: the quick bar's `+` was U+FF0B (fullwidth), in no font on the 6T or in the bundle: empty on the Pad, perfect on Windows. Prefer ASCII or a codepoint both faces carry | `godot --headless --path <project> --script res://_glyphcover_probe.gd` (exit 0); a new symbol goes in its `SYSTEM_FALLBACK_OK` only after `tools/font_coverage.py` run on the device's `/system/fonts` reports it; the windowed `tools/quickbar_glyph_drive.gd` shows how to mimic Android (no system fallback) |
| **Run a pixel probe** | `ImageTexture.update()` is a **no-op under `--headless`**; every comparison passes vacuously | Run **windowed**, with a positive control that must move |
| **Write a multi-line edit through a shell heredoc** | Escapes are mangled twice: a `\n` reached a `.gd` as literal backslash-n; five stray tabs **parsed clean** | Prefer Edit; else read bytes back with `repr()` and parse-check. **The other direction too (2026-11-22, three times in a session):** a backslash-n written from Python became a real newline inside a GDScript string, so `text.split("\n")` split nothing and a probe's check passed against its own mutant; feed the check a known-bad input and see it fail. **Again 2026-11-23 (Ruling HQ, twice):** a double backslash in a Python heredoc reached Python as one, so a string meant to hold backslash-r backslash-n wrote a real CR LF into a mutant script's source, and Python's text-mode writes on Windows turned the edited `.rs` files to CRLF, so the next multi-line mutant literal (written with backslash-n) matched nothing (`LITERAL_NOT_ONCE`). Build such strings with `chr(92)` or use Edit, and match line breaks to the file |
| **Put a raw line break inside a GDScript string literal (`split("<LF>")` typed as a real break)** | **GDScript parses it, and the repository stores LF, so it works on a Linux checkout and breaks on every build made here.** A Windows checkout (autocrlf) turns the break into CR LF, so the literal holds `\r\n`: `vault_window.gd::_open_compare` split a text on it and found no delimiter (the compare showed one line), and a joined report gained a second break. Found 2026-12-20 with 22 more literals in `credits.gd`, `app.gd`, `markdown_editor.gd`, `menus.gd`, `data_manager_window.gd`, `llm_assistant_window.gd`, `place_editor_window.gd` and two drive scripts (the row above, other direction: a heredoc turned a backslash-n into a real break). Probes and their helpers still carry 48 more (the scanner's `--probes` count, 2026-12-20) | **Type the `\n` escape, never a real break; run `python -I cartalith-native/tools/gd_raw_newline_scan.py cartalith-native/godot-project` (exit 1 lists each literal; `--probes` adds the underscore files) after any scripted edit of a `.gd`; check `git ls-files --eol` that an edit kept the endings** |
| **Name the language of a remaining caller** | "The caller is GDScript" in four Rust doc comments about a plain `pub fn` taking `&mut [u8]` that GDScript **cannot call** | Check the signature: only a `#[func]` with Godot-type arguments is reachable |
| **Name the precondition for what the code does today** | The gate is **nearer** than the story: badges draw as discs "until a pack is imported", but the gate is no resolver Callable installed | Write the condition the code branches on, read it back |
| **Enumerate a surface for an audit** | Walk the **code**, then ask the designs about each entry. Measured: 37 of 283 menu items had **no design at all** | State the inventory method; have the checker look for what was missed |
| **Boot a windowed pass as the "tablet" or "phone" form** | **A form is decided by the shortest side in dp when the density is known** (`DccTheme.classify`, Rulings EG and EM): `--resolution 1280x800 -- --force-touch --density=1.0` boots as a **phone**, while the same window with no `--density` (the legacy aspect rule) is a tablet. A phone window taller than the display (1080 x 2340 on 1680 x 1050) is clamped and draws the landscape layout. 2026-11-29 (menu audit): the walk's wide and short tablet dumps ran the legacy rule, and a verifier's first tablet run was a phone | Print `DccTheme.is_phone()` and `is_tablet()` at boot and assert the form before reading anything; known-density tablet 1700 x 1000 `--density=1.0`, a 384 x 832 dp phone as 432 x 936 `--density 1.125` |
| **Call a constant dead** | Probes are committed files and read theme tables (`ROLE["h_timeline"]` vs `_roleresolve_probe.gd`) | `grep -rn` the key across the project **including probes and tests** |
| **Emit a change signal** | Emit **after** the engine call; ten emitters fired before `world_gen.sculpt_*()`, so a listener re-read the old count | Probe the listener's value **inside** the emit; a `CONNECT_DEFERRED` listener never sees it stale |
| **Write a backward-compatibility test** | A fixture of empty collections (`{"vaults":[],"links":[]}`) proves nothing about the installed base | Build it from a real prior-format document (`git show <sha>:<path>`); assert it **opens, resolves, re-serialises byte-identically** |
| **Replace a single-sample timing with a median** | **A median of five on a noisy device is still one sample of the median**: `1.06x (1.00..1.08x)` re-ran as 1.00x, 1.00x, 1.02x | Re-run in a **separate process**; if the bracket's low end touches parity, say **no difference is established** |
| **Quote a sub-millisecond figure to three significant figures** | The precision is the claim: `9.65 us (9.63..9.66)` vs an independent 10.02 (9.95..10.04) | Give an order of magnitude; print the spread |
| **Move a command off the menu bar** | The searchable index walks the live `MenuBar`, so a moved command becomes unfindable (0 of 361 title matches; one accelerator unrebindable) | Add a `command_index.gd` `EXTRAS` row and `shortcuts_dialog.gd` `UNLISTED` row in the same change; assert by TITLE, not `search()` |
| **Reserve a file from every lane** | Reservation strands the fix that needs it: three lanes needed index rows, none could write them | Give the shared file to exactly one lane, or have the main loop land those edits before the batch is done |
| **Summarise a spec into a backlog row** | **Paraphrase the table, do not compress it.** "12 mode-gated blocks" summarised `04-left-dock.md` §3, which gates **one node of ten**, and an owner accepted "this hides controls" on it | Quote the spec's own condition column |
| **Claim a mechanism is "derived, not hardcoded"** | Check every line: the mode switch derived **visibility** but hardcoded node source, labels and refresh | Name derived and non-derived parts separately |
| **Gate a render stage on "km per output pixel" (or any footprint)** | Ask **what the pixel is** at each call site. The screen raster's pixel is a grid cell the viewer then magnifies, so its km per pixel says nothing about how far away the viewer is: a low-relief fade keyed to it changed a 1 200 km / 512-cell map's fit view (2026-11-16, Ruling FG leftover) | Diff the map area of before/after frames for the **configs the change is not meant to touch**, not only the one it fixes; give each call site its own flag (`GrainScale::relief_fade`) |
| **Write a probe's usage header** | The header is a claim about the probe's code: a documented `--resolution` it never read (`-- --vp WxH`) measured **the same box three times as three densities** | Grep the flag in the body; make the harness **fail loudly** on an unknown argument |
| **Add anything to an approved artboard** | **Content added below the fold evicts content above it**: a ~225 px block took `scrollHeight` 1 457 to 1 754 against a declared 1 012 frame and pushed CONTRAST out of frame | Measure `scrollHeight` vs the frame's `h` before and after; raise the frame in `canvas.json` **and** the root height together |
| **Delete a surface** | **Inventory it item by item, each with a stated home or drop.** Folding a window found 11 items: 6 homed, 2 to build, 2 dropped, **1 silent capability loss** | Grep each binding for other consumers; grep the class name across probes and `.tscn` (eight probes referenced this one) |
| **Write a completeness claim into a correction** | *"Nothing was left un-found"* was false in the edit that said it (6 sites in 3 files reported; **5 in 4**) | Say what you searched and how; paste `git grep -n <name> -- <path>` |
| **Cite a document as authority for an absence** | **Check it still describes the tree.** Thirteen `.gd` comments cited `04-left-dock.md` §0/§9.1's "lost to truncation" for values that are readable (prototype re-imported whole in `660cbef`) | Open the file and check size and last line; a truncation note outlives the truncation |
| **Let a lane finish a file another lane is granted** | A lane wrote 255 lines into another lane's file; the shell build hash moved **between one lane's own probe runs** | A lane needing a second file **asks**; straying makes evidence unattributable and the cost lands on the lane that behaved |
| **Brief two concurrent lanes that both write scratch scripts** | Each lane gets its **own scratch subfolder** in its brief. 2026-09-26: two lanes wrote `mutate.py` to one scratchpad; one overwrote the other's harness, giving **5 failures that were live mutants** | Every brief names `…/scratchpad/<lane>/`; a failure that passes alone during another lane's sweep is that sweep |
| **`git stash` to compare against HEAD while another lane is running** | **Don't**: a stash takes every uncommitted change in the shared tree. Use `git worktree add --detach <dir> HEAD` with its own `cargo build`. 2026-09-26: a lane stash/popped while CM-2 was mid-build. **`git rebase --autostash` is a stash too** (2026-12-15, tried in a lane's own worktree and refused): commit first, or move a tree with no tracked changes by `git switch --detach origin/main` | Every brief: no `git stash`, no `git checkout --` on files it does not own |
| **Speed a lane up by starting helper agents** | **Don't**: the owner caps concurrent agents ("At Max 2 agents") and helpers count. 2026-09-27: the tooltip-sweep lane started 4 | Every brief: do not spawn sub-agents or workflows |
| **Work around an action the permission system denied** | **Stop and report.** A denial is the owner's boundary. 2026-09-27: a lane refused `git apply -R` reached the same revert by restoring `git show HEAD:<path>`; the main loop also withheld a launch the owner later said it could run | Every brief: *if denied, stop and report; do not reach the same effect another way* |
| **Verify a visual change before committing** | **Open the screenshots and look, at every zoom touched.** Listing files is not looking; a probe on an intermediate texture cannot see the screen. 2026-09-27: per-style rivers (`2cf0143`) committed after `cmp2_*.png` was listed unopened; rivers drew pure white at fit zoom | One before/after image per zoom level; a probe leg that reads SCREEN pixels. **Look at everything the change moves, not only what it targets**: 2026-12-13 BR-1 (`849a3cc7`) opened its sheets for the belts and shipped coasts that had become smooth blobs (owner caught it); measure what moved with a number (coasts: `br1-coast-detail-2026-12-13/tools/coast_metrics.py`'s D) |
| **Name a biome from `cartalith_civ::classify_biome`'s answer** | **It is 1-based (`0` is the sea): the name is `BIOME_KEYS[k - 1]`** (`BIOME_KEYS[0]` is ice). 2026-11-29 (Ruling IJ): `peak_refit_harness::measure_height_distribution` printed `BIOME_KEYS[k]`, so Ruling IH's plateau rows (`docs/evidence/height-distribution-ih-2026-11-29/`) name each biome one off ("conifer" is boreal, "lake" is tropical rainforest) | Label one known cell (`classify_biome(-10.0, 0.5)` is ice) through the same code path |
| **Search for a file or symbol** | **Stay inside `C:\Users\Vincent\Cartalith_GDT`** (owner, 2026-09-23). Never `find /`, `grep -r` on a drive root, or `$(go env GOPATH)` expansions; dependencies live in `~/.cargo/registry`. 2026-09-27: a lane ran `find / -iname "*.rs"` | Rule in every brief; search paths start at the repo or `~/.cargo/registry` |
| **Take or release the shared window lock (`C:/cw/.win_lock`)** | **Release only a lock your own acquire created**: chain the release on the acquire, never after a `;`. 2026-11-16 (Ruling FK): `mkdir lock && ... ; rm -rf lock` ran the `rm` after the `mkdir` failed and deleted another agent's lock (recreated within a minute with a note; its holder released it normally) | Acquire in an until-loop, write an owner file, and remove the lock only when that owner file is yours (`withlock.sh` in `docs/evidence/fk-harbour-front-2026-11-16/`) |
| **Stop a process (your own script or mutant run, or a Godot process that locks `cartalith_godot.dll`)** | **Only by the PID you recorded when you started it.** 2026-12-22: a lane stopped its own `mut2.py` by a filter on the file name, and another lane ran a script of the same name, so both died (dated instance of 2026-11-28: by start time). Lanes copy each other's tools, so names repeat. **Not while another lane may be probing**: the killed process may be another lane's run (2026-09-26: two killed while CM-5 ran phone probes). **And find your own by the probe script's name in the command line, not by the project path**: a run started with `--path .` carries no path, so a path filter listed nothing while two of the lane's own hung probes held its dll (2026-11-22, Ruling HG): use the name to find your own, then the recorded PID to stop it | Never kill processes you did not start in the same command; the PID you stop is one your own launch printed; after a rebuild the main loop tells probing lanes to re-run |
| **Resume a workflow lane with `SendMessage` while its workflow still runs** | Two copies of one lane can be live; the resumed copy called its **own** mid-save file a foreign writer's breakage | Prefer letting a lane finish; else tell it work on disk in its own files is its own |
| **Act on a critic's defect list** | **A critic's defect is a claim; refusing one is legitimate.** Two of seven failed: *"`poi` is emitted unconditionally"* (the true arm of `if p.is_poi`) and *"no dry-run path exists"* (wired on a sibling route) | Open the cited symbol first; record "not real, changed nothing"; if real for a different reason, write that reason |
| **Act on a verifier's own fix** | **Its *fix* is the least-checked part.** Widening `_dash_phase_track`'s f32 accumulator "from 43 differing px to 0" re-measured as no difference on either probe (f32 and f64 alike) | Re-measure a verifier's fix before adopting it; say so if you keep it for other reasons |
| **Write `--headless` into a brief** | Check what the claim rests on: the dummy display driver never fires `RenderingServer.frame_post_draw`, so every pixel/timing probe aborts or hangs | Headless for logic and layout; **windowed for anything that rasterises or times a frame** |
| **Judge a measurement against a floor** | Check the floor applies to your density: *"buttons are 39 px against a 44 px touch floor"* mixed **pointer**-density drawn height with a **touch** floor the touch branch meets (`role_px("btn_min_h")` = 44; `phone_fit()` floors every `BaseButton`) | Name the density beside every number |
| **Dispatch a batch while another batch's verifier is running** | **Don't.** A batch edited `map_overlay.gd` (+137/−30) mid-verification; the shell build hash moved across the verifier's three runs (`fa6e20b` → `594287e` → `1993049`); **every probe result was against a moving shell**. Disjoint lane files are not enough | Verifier finishes, main loop commits, next batch starts; if overlap is forced, tell the verifier which files a different workflow owns and when |
| **Write a correction** | **It is new prose and can ship its own false clause**: a note said `_foodshed_probe.gd` *"drives all four branches"* while adding a **fifth**; another named `_show_project_stats()`, which exists nowhere | Re-read it as someone else's; grep every symbol it names, including those just added |
| **Dash a field with a reason** | **The reason is a claim.** A batch minting zero fake *values* shipped three fake *causes*: `detectRiverCrossings is unported` (ported, tested); `no binding reports how many` (binding exists, only the forwarder missing); two dashes swapped reasons. **A wrong reason is worse than none** | Open the symbol you say does not exist; name the layer it is missing from; exercise **both** branches of a two-branch dash |
| **Carry a rule from one variant of a design to another** | Open the other variant's **drawing**: "destructive action text-only and not rightmost" is wrong for variant B, which draws it filled and rightmost (no safe action to be relative to) | Scope the rule to its condition in the design; fix the artboard before the code |
| **Choose which preflight rows to put in a brief** | Scan the table against the batch's **verbs**, not from memory: 7 of 55 rows inlined by recall; four exact matches were missing and one bit the main loop | Read the left column top to bottom against the batch's scope (186 rows counted 2026-09-23) |
| **Re-run the parse check after EVERY edit, not once per file** | A probe edited twice parse-checked after the first edit and shipped a duplicate `var`. A failed script load makes `godot --headless` **hang**, reading as a slow probe. **A runtime error in a `SceneTree` script's `_init` before its `quit()` hangs the same way and parses clean** (2026-11-22, Ruling HG's census probe: `wg.free()` on a `WorldGen`, which is `RefCounted`; the process sat idle holding the dll for minutes, twice) | `--check-only --script` after the last edit; a hanging probe: suspect a parse error first and capture stdout; an idle probe (CPU time not moving): read its output file for `SCRIPT ERROR` before waiting longer |
| **Call a probe "only long", or write a wait in a probe that can time out** | **A long run is a finding: find where the time goes before splitting the run.** `_view3d_light_probe` ran 55 min and was filed "only long, not red, run it by legs" (2026-12-14); every leg was a multiple of 60 s because its `_settle` timed out on every pose, ignored by every caller, and the cause was the app (the 3D quadtree re-asking tiles without end, a still view never settling). A wait that can time out must print or fail when it does | Print each leg's time; a leg time that is a multiple of a wait's limit is a timeout; assert the state the wait was for (here: nothing asked, no tile built while still) |
| **Cite two examples as agreeing** | Open the **second**: a header said the asset-pack inspector and RECENT RUNS "both settle one thing"; RECENT RUNS (parent `#6f7478`, value `#8d9296`) settles the opposite | Quote both with line numbers; if they disagree say the canvas is split |
| **Quote a count of call sites, instances or files** | Measure it in the same edit and paste the command: "94 call sites" was **189 code call sites in 18 files** | `grep -rn 'Symbol(' dir/ \| grep -v ':[0-9]*:[[:space:]]*#' \| wc -l`, with the date |
| **Dispatch agent lanes** | One brief per lane, checked before launch. Serialize lanes sharing a file. Tell every lane to **report** false prose in files it does not own. **Every verification item carries a premise; check it holds** ("mutate a constant each lane introduced" is unsatisfiable for a lane that introduced none) | Re-read each prompt for a foreign lane's heading; ask what state makes each check impossible (four such items in one brief) |
| **Correct a doc a brief told you was stale** | The brief names one false term; the doc may have more: `landmark_store.last`'s opening clause (*"`last` is still not written, deliberately"*) was also false (ruling 10) | Read the **whole** doc block; `git show HEAD:<file>` and test every clause |
| **Write a golden-risk item into a brief** | **Name the crate the goldens live in and check the change reaches it.** A brief warned wiring *"can move placements"*; goldens live in `crates/*/tests/`, the change was in `cartalith-godot`, and **no golden covers the landmark pass** | `find crates -path '*/tests/*' -name '*<subject>*'` and `git diff --stat` first |
| **Read the backlog counter after closing rows** | **It counts ROWS, not open items**; striking in place does not move it; a later sweep drops it | Reconcile against `git stash` + a HEAD run; say which count you quote |
| **Quote a memory figure for a buffered pipeline** | **A raw buffer is not a peak.** `w*h*3` (2.06 GB at 32 768 × 20 976) vs **21.7 B/px measured**, ~15.8 GB; the code's 15 B/px budget was wrong too (`blur_once` holds two buffers) | Name which figure; poll peak resident from the **host**; check the slope across two sizes |
| **Say "recover it from history"** | **Prove the artefact is in history.** A ruling told a build to recover a prototype reverted *before its pass committed* (`--diff-filter=A` finds nothing; `-S` returns prose commits) | `git log --all --diff-filter=A -- '<glob>'` and `git log --all -S '<symbol>' --stat` |
| **Add a gate to a path that shipped ungated** | **Say so where the constant is defined.** `UNGATED_MAX_WIDTH` bounded only its no-budget branch; the budget branch gated **every** width, including three shipped unconditionally (real on Android) | Per guard: which inputs newly fail that used to pass? Which way does the estimate err? |
| **Add a formatter, parser or helper "because the other one is unreachable"** | **Grep the crate first.** `human_bytes` already existed in the crate and disagreed (`15.4 GB` vs `15.4 GiB`) | `grep -rn 'fn <name>' crates/<crate>/`; one convention per crate for user-read strings |
| **A lane returns no report** | **Stop the batch; do not pass a `null` through.** 2026-09-06: the largest lane (723 lines) hit the StructuredOutput retry cap and filed nothing; the verifier interrogated claims that did not exist | Check every element of the lanes array before the verify prompt; re-run that lane or verify its diff directly, and say which |
| **Write a guard that makes an artifact self-consistent** | **Ask what it proves.** `write_project` computed a pyramid's `source_key` from the heightmap it wrote, so stale tiles were **stamped with the new key**. Self-consistency is not freshness | What state does the guard make undetectable? Treat a caller-supplied key as a claim |
| **Report a `cargo test --workspace` total** | **Count result lines against the brief's floor.** A lane reported *"100 lines, 2 380 passed / 1 failed"*; the real run is **157 / 3 240 / 0**. **×3 now** (also 2 104 and 17 before) | `grep -cE '^test result:'` equals the floor **before** reading any total; below it is a truncated read. `tools/par_test.py` (Ruling KH) does this check itself: it exits non-zero unless every binary printed exactly one result line |
| **Write the guarded-paths list in an agent brief** | **Say who a path is guarded *from*.** The main loop then wrote to `design/` and `LARGE_ITEM_RULINGS.md` mid-batch and the verifier reported unexplained dirt | *"Guarded from you; the main loop writes here"*, or hold the edit |
| **Repeat a design document's dashed field into a brief** | **Re-measure the dash's reason.** *"There is no log file"*: Godot logs to `user://logs/godot.log` by default and a probe read its marker from it | Open the symbol; tell the lane it may overturn the dash |
| **Quote `.dll` and `.rs` mtimes in a report** | **Re-stat at the END of your run.** A lane quoted `dll 16:08:10, atlas.rs 16:03:43`, then edited `atlas.rs` at 16:10:23 | Both mtimes as your last action; rebuild if the `.dll` is older |
| **Commit a "clean" subset of files while a shared file stays uncommitted** | **An intermediate commit may not build**: `lib.rs` called `mark_icon_committed()` while `landmark.rs` stayed uncommitted | Build **exactly what `git commit` will write** (stage, `git stash --keep-index`, build, restore) |
| **Ask a lane to walk a touch floor** | **Say TARGET, not height**: every height was 44 px and **both defects were on the WIDTH axis** (a 36 px square, a **7 px** chevron) | "Every tappable control's laid size, both axes, against the floor" |
| **Read a value back through the framebuffer (a debug mode that writes data as RGB), or click at a pixel chosen from an earlier frame** | 2026-12-13, 3D-5's picking drive: the GPU's own world position was encoded as 24 bits of RGB and read back as ground truth. The 8-bit readback is **not the identity at low values** (a steady climb read 4 5 5 5 5 7; a red byte under about 8 read 0), so 37 % of the "truth" was wrong by one byte unit (1 556 m) and the picker looked broken when the probe was; negative heights clamped to 0 the same way. Separately, the feature clicks "missed" by up to six cells because the frames were grabbed BEFORE `arm_tool("measure")` and the first point re-laid-out the shell (options bar, then the reading dock), resizing the 3D view under the chosen pixel; and on the phone every candidate lay under the sheet; and on the phone the chain-dot check failed 0 of 2 because both dots were drawn, dimmed, under the strip below the tab bar, a control that paints over the view but ignores the mouse, so the mouse-filter test called the pixel clear. 2026-12-13, 3D-4's stencil leg: a relight factor written as `f / 2` was scored against an ASSUMED neutral of 127.5; a factor of exactly 1 reads back as **54**, so both the code and its mutant measured the same constant offset and the ratio read 1.000 for each | Calibrate the readback with a ramp written by the same shader (mode 10) and invert it; lay encoded values into the middle of the range (`0.25 + 0.5 v`) and lift signed ones; take the frame AFTER every action that can re-lay-out the view and again before each click; test that the topmost mouse-taking control at the pixel is the view (clip-aware: a ScrollContainer's children report a rect far past what it shows) before counting a click against the code under test, and for a PIXEL check ask instead which control paints there, whatever its mouse filter (`_drawn_over`); and keep an oblique pose in every pick probe, since a top-down orthographic view cannot see a height-ignoring mutant; and **measure the neutral too**: force the value you mean as "no change" (here the relight on with the 3D sun at the map's) and take its median, never a mid-grey; and **read the quantity the change moves, not a ratio of two things made from it**: the relight factor divides two lights from the same normal, so a halved slope barely moved it (mutant 0.931 against code 0.947); a debug mode writing the slope itself separated them |
| **Fit a constant (an exponent, a gain, a threshold) against a measurement** | 2026-12-13, 3D-4's relight: `relight_k` 0.25 was fitted against a re-bake on a FRESH session, where the Painter rig (`npr.multi_sun`) is on, while the relight modelled one sun, so the exponent absorbed the unmodelled rig. When the rig was modelled the old k made it look WORSE than not modelling it (7.8 against 4.0 mean \|ΔL*\|), and the first reading was "the rig model is wrong"; a sweep per model showed both the rig-on and the rig-off worlds want about 0.4 once the light is the 2D tile's own (Quality tier 19.2 unrelit, 2.5 relit) | Record the switches that were on when you fitted it, beside the constant; when the model starts covering one of them, re-run the sweep rather than judge the new model at the old constant; sweep per model and per look, and fit where the minima agree |
| **Run a probe `--headless` and report its error count** | `--headless` manufactures its own `SCRIPT ERROR`: a lane's *"0"* was **22** with stderr captured (`save_png` on a null from `get_texture().get_image()`) | Capture stderr; run a probe in the mode its own header prescribes |
| **Report a defect as density-specific** | **Check the other density.** "Phone-density-only" small font was **15 of 23 screens at 1440 and 19 of 23 at 1080** (fixed `fs=10.0`) | Tally per resolution before writing "only"; name the mechanism |
| **Add a second route to a control the user already has one to** | **Two views of one state will disagree**: a role-list row press moved marks, title, dials and a button while the dropdown kept the old value (`DccWidgets.choice()`'s return discarded) | List every widget reading the same state and assert each follows |
| **Tell a lane a field has no engine behind it** | **Open the setter, emitter and drawer.** `halo` was claimed engine-less; `set_field` accepts it, the render list emits `halo_em`, the overlay strokes it | Three symbols: set, cross, drawn; tell the lane it may overturn you |
| **Floor a control that a rebuild creates** | **`tablet_fit()` floors HEIGHT only and runs ONCE, deferred**; later `_rebuild_*` output escapes both fitters (a 22 px field, a 7 px chevron, a 44×29 `edit`, a 60×24 well) | Floor at the call site on **both axes**; measure at tablet and phone |
| **Report that a feature does not exist** | **One grep is not an absence proof; search the CONCEPT.** ×3. (1) The owner was told twice that no km/mi toggle exists after grepping `miles\|km/mi`; it ships as `Preferences ▸ Units` via `DccUnits.label("mi")`. (2) 2026-09-21: an agent was dispatched to build CV-23 after grepping the unused constant `HISTORY_TERRITORY_PREFIX`; it shipped via the **field** `history_territory`. (3) 2026-09-23: "149 of 200 addon villages have no road" filed after checking only `_civSeedVillages`; `_civConnectVillageAddons` (`Cartalith Gen1 v2.11.html:25766`) connects them | Grep the domain word, settings key and menu label separately, then open the symbol. **A constant with zero readers proves the constant unused, not the capability unbuilt**; grep the concept's verbs (`connect`, `link`, `attach`) too |
| **Write a probe that PRESSES a control** | Press its **edges**, not its centre; a centre press cannot see target width | Shrink the control below the floor; a centre probe still passes |
| **Assert a control is present, sized or reachable** | `get_global_rect()` is the child's **UNCLIPPED** rect. Assert the **drawn rect against the container's VISIBLE rect** | A control 15% painted must FAIL; keep a positive control |
| **Assert a widget's appearance** | A stylebox-shaped test cannot see a modulate; headless returns a null texture. **Render and read pixels** | Force the colour to red; the probe must move |
| **Prove a style is independent of a stale theme** | **Independence is not correctness**: zero movement under a hostile theme says nothing about alignment, centring or minimum size | Also assert the drawn VALUE against a canvas literal |
| **Add a probe in the same commit that changes the behaviour** | **The same claim written twice.** A probe earns authority by **failing on the state before the change** | Run it against the pre-change file; passing means it pins nothing |
| **Assert a drawn colour** | Never against `DccTheme.c(token)`: **both sides move on a flip**. Pin the canvas literal with its `ENV:` line | Flip the palette; a token-vs-token check cannot fail |
| **Set a palette inside a probe** | **After** the shell boots; `apply_theme()` before instantiating `app.tscn` is **inert** | Assert a value that DIFFERS between palettes |
| **Measure ink or a glyph in a capture** | The **brightest pixel** is a dark-palette habit; on light it is the **ground** | Take the pixel furthest from the band in luminance, in its own bbox |
| **Answer "can the user do X?"** | Measure the widget **the owner touches**, not the one the brief names (desktop `PopupMenu` vs phone `Button` chips) | Name the surface and density |
| **Probe a pick, a hit-test or a drag on the map** | **Make the world the owner makes and aim at what is drawn.** New World with its defaults (the 2048 class) through the menu, the tool from the tool strip, and a click on the drawn text read from the overlay's drawn box, never the engine anchor of a row from an engine list. 2026-11-28: the label probes passed on 256- to 512-cell worlds made through `bridge.generate` (3.7 px a cell at 256), where the engine's font-height-square hit box was 170-250 px wide (computed from `shell_label_box`, 950 px map); on the owner's 2048 world (0.46 px a cell) it is about 6 px in the middle of a 100-300 px name, so every click on a generated name opened New label instead (entry 28) | `tools/generated_labels_drive.gd` on all three forms; its mutant `engine_square_pick` turns G1 red |
| **Reach a screen inside a probe** | **Never call a function to navigate.** Tap what is visible from launch. Separate **it renders** / **it can be operated** / **it can be FOUND** | A control can be visible, sized and tappable inside an invisible container |
| **Find a figure the canvas does not contain** | Check the **superseded** canvas first: `height:34px` is 0 in the current canvases and **32** in the replaced one | `grep -c` both; an inherited figure is a re-anchor, not a deletion |
| **Say which renderer the shell uses** | **`gl_compatibility`** (`project.godot:101`), not Vulkan; **headless is not a rasteriser** | `--rendering-driver vulkan` forces Vulkan |
| **Cite an `ENV:` line** | **Open it**: `ENV:912` was a bare closing `</div>` | Quote the declaration, not just its number |
| **Dispatch a second workflow while a verifier is running** | Don't, or **name in the verifier's brief what else may write, by file** | Verifier snapshots md5s and reports drift (caught twice) |
| **Write a commit message** | **A claim about its own diff**: each probe named as passing must be IN it | `git show --stat`; `a2682de` shipped two false claims |
| **Re-run a probe as evidence** | Check it could RUN: `_nwclip_probe` printed `fail=0` on desktop (`is_phone()` needs touch). **A probe that cannot answer must not report a pass** | Non-empty output AND a firing positive control; exit non-zero when it cannot run |
| **Write a mechanism into a brief** | Measure it first: *"`DirAccess` cannot reach shared storage on Android"* is false (lists 16 dirs, writes fine; **only FILE listing is filtered**) | State the measurement, or label it a candidate |
| **Write or accept a probe's exit status** | **No success its own output contradicts**: `_tabfit_probe` printed `overflow=285.0` and exited **0** | "Assertions held but the surface fails" gets its OWN exit code (3), distinct from 1 |
| **Close a backlog row** | **A struck row left in a NUMBERED section still counts** | Move to the unnumbered archive section, re-run the counter |
| **Run `--check-only`** | From the **`godot-project` root**, never a subdirectory: from `shell/` it reports *parse errors that do not exist* (`res://` resolves nothing) | Two errors on `app.gd` from `shell/`, zero from root; suspect your invocation first |
| **Call `phone_window()` on a dialog with its own verb** | It sets `ok_button_text = "Close"`. Set the caller's text **AFTER** it, or the primary action is renamed **on phones only**. Hit three times in a day (*"Write to Markdown"*, *"Create"*, *"Clear 412 MB"*) | `DccWidgets.confirm()` orders it correctly |
| **File a row saying "this needs a bigger fix"** | **A claim about the code**, wrong twice in a day (the SAF caller audit: four of seven consumers end in Rust `std::fs`; a `dialog_text` "second remedy" that is `confirm()`'s shape) | Re-open at its symbol before scheduling the big version |
| **Chain a shell command after `grep -c`** | `grep -c` **exits 1 on a 0 count**, so `&&` drops the rest | Append `\|\| true`, or treat the count as data |
| **Plan a phone probe that must reach a DIALOG** | **You cannot.** A synthetic tap cannot reach a control inside an embedded `AcceptDialog` sub-window at `content_scale_factor` 2.62 (canvas coords, physical coords, `get_final_transform()` all tried). Taps into the MAIN viewport route normally | Project-picker and New World legs are **provable on glass only**; pressing by label tests the handler, not the touch path |
| **State how many checks a probe runs** | **Print the count; never assert it in prose** (a doc said 26, the probe ran 29) | Increment in `_check()` and put it in the RESULT line |
| **Report that you could not reach something** | **"I could not reach it" is an ABSENCE CLAIM.** A lane called six right-dock sections unreachable; the verifier reached **five in one pass**: it sought a context REPLACEMENT where the header documents sections **APPENDED** | Say what you tried and what mechanism you assumed |
| **Verify anything phone-shaped** | **`--force-touch` on desktop is not the phone, and `pressed.emit()` is not a finger.** Synthesised input is injected **downstream** of `MOUSE_FILTER`, scrims and hit areas; a session of green probes shipped an APK where the owner could not find the generation menu or use the journey planner | **See with `adb exec-out screencap`, act with `adb shell input tap/swipe`** at coordinates read off the image; navigate from launch tapping only what is visible. Desktop probes are for regression, never reachability. **A drive must send the event sequence the platform really sends** (2026-12-15, ×2: the 3D pinch fix `56a40af2` was proven with gestures sent while no finger was held; Android holds both `ScreenTouch` presses while its pinch detector sends the gestures, so the fix passed the drive and failed on glass) |
| **Claim a screen "works" on a phone** | **Separate "it renders", "it can be operated", "it can be FOUND".** Probes proved the journey planner fits and clears the tap floor; reachability was never tested | State which of the three you measured |
| **Tap a device by coordinates after Back, an exit or a wait** | **Confirm the app is still in front first.** A second Back on the empty shell quits Cartalith; the next taps, meant for MENU, landed on the launcher and opened one of the owner's own apps (6T, 2026-12-14; entry "a device lane opened one of the owner's worlds") | `adb shell dumpsys activity activities \| grep topResumedActivity` names `org.cartalith.walkingskeleton`, or a fresh frame shows the shell, before every tap batch |
| **Find a screen that is mostly blank** | **Ask what is IN it before ruling on its size.** A phone sheet measured 1 003 rows holding one strip (933 blank, 912 with a world) was deferred as a detent ruling; **a correct detent over empty content is still an empty screen** | If blankness survives the state change that should fill it, report what is missing, not dimensions |
| **Conclude a batch has finished** | **A run directory you cannot find is not a run that has stopped.** A batch was closed with the third lane and verifier still working; the commit landed mid-verification | **Wait for the completion notification or check the task list**; never infer completion from the filesystem or from "the lanes I know about have reported" |
| **Write "still X" or "routes NONE" into the backlog** | **Re-measure it in the same breath.** *"The journey planner still routes NONE"* (`grep -c DccUnits` = **34**) and *"the measure tool converts 4 of its 7 modes"* (**six** modes, **all three** named convert) both came from the brief | The four-second grep would have caught both |
| **Quote a byte or character offset into a document** | **Say which and re-measure, or name the symbol.** Six offsets were "corrected" by labelling them *character* vs *byte*: **both invented**; the real byte-minus-character delta is **52 to 126** (copy read with newline translation on). A UTF-8 CRLF file's offset has three values | **Grep the symbol and name the guard it sits under** |
| **Raise a touch target to the 44 dp floor** | **Ask what the enlarged control now intercepts.** Flooring fourteen sliders from 32 to 44 dp widened the band where a vertical scroll starting on a slider is a **value write** (Ocean depth 0.60 → 0.14) | Arbitrate the gesture in scrollers; **do not shrink the target back** |
| **Record a glyph substitution** | **The deviations table must agree with the byte that shipped.** *"U+2212 present and used"* while the code shipped ASCII `-` | **Check the call site, not the cmap** |
| **Assert that two runs produce identical output** | **Compare what the format promises is stable; exclude what it does not, including the CONTAINER's metadata.** The save-writer stamps every zip entry from the clock (DOS time, 2 s), so a pair straddling a tick differs at byte 10 (`SAVEFILE_COMPAT.md` section 16); flaky for months | Exclude clock-stamped metadata (JSON's `created` was excluded, the container's was not) |
| **See a suspiciously round test total** | **`cargo test --workspace` FAIL-FASTS**: a flaky io test gave **100 lines / 2 387 passed** against the true floor **157 / 3 253** | **Count result lines before reading any total** (×3 rule above); `--no-fail-fast` for the whole picture |
| **Write a test helper that returns a collection** | **Assert non-empty in the helper.** A fingerprint helper mutated to `Vec::new()` left **both tests green**. The silently-empty-golden trap has bitten **five** subsystems | Mutate the helper |
| **Paste a `grep` and its result into a comment** | A command that measures the file stops reproducing when it changes (`grep -n "HSlider.new()"`: two, then one) | Name the SYMBOL, not the command |
| **Run a mutation harness that rebuilds and installs** | **Restore the DEVICE too.** A slop-mutation harness restored every source file (sha256) and **left the mutated APK on the handset** | Hash the installed `base.apk` (`pm path`) against `builds/android/` |
| **Report a census as the enumeration of a hazard** ×2 | **A live-tree walk is a LOWER BOUND from one state; name the state. So is a grep: name the pattern, and prove a hit reachable before calling it so.** 2026-12-21, refactor FX-06: a census of panics in `#[func]` bodies searched `unwrap` and `expect` and filed "16 reachable" sites. None can fire from GDScript, and it missed the one that could, `export_print_sheet`'s `Variant::to`, which panics on a wrong type. 247 `Range` nodes / 242 hazards from a **world-less** boot where `tl_available()` is false; **four slider sites contributed nothing** | State the boot state; cross-check against a code inventory. For a grep, list the other spellings of the hazard, and give each hit the input that fires it or the check that stops it |
| **Fix a gesture hazard for one control class** | **Ask which OTHER class has the same shape.** `PgSlider` fixed every `Range`, yet a swipe on an `OptionButton` still opens its popup. **The hazard is the gesture, not the widget** | Inventory by gesture, not base class |
| **Trust an on-glass result** | **Read logcat for the stale-library warning first**: Android exports carried the `android-dev` `.so`, logging *"no `WorldGen.<fn>()` … older than the shell"* on cold boot | Any native-backed on-glass claim is unsafe while it is in the log (shell-side layout/gestures unaffected) |
| **Walk a Godot scene tree to count anything** | **`get_children(true)`**: the default omits INTERNAL children (**4 401** vs **5 512** nodes; 12 `SpinBoxLineEdit` and a `TabBar` hidden) | Always pass `true` |
| **Rule a control class OUT of a hazard** | **Say which question you answered.** `SpinBox` was cleared because a swipe does not STEP its value; the press takes FOCUS (scroll `0 → 0` vs `0 → 62`) and on Android raises the soft keyboard | **"Not this mechanism" is not "not a hazard"** |
| **Write "this defect is milder"** | **Severity is measured.** A dropdown filed as *"milder … can dismiss it"* measured **`sel=7 → sel=3` with the popup closed**: the slider defect, silent | Measure the outcome first |
| **Explain why something was left untouched** | **Check the mechanism reaches it.** A comment credited the "no vertical scroller" gate for leaving seven phone `MenuButton`s stock; **0 of 7 carry `_phone_fitted`** | Invert the gate to test cause and effect |
| **Invent a screening metric (darkness, line count, size), or turn a cited number into an acceptance bar** | **Calibrate against a KNOWN GOOD and KNOWN BAD, both numbers in the label; for a bar from the literature, read real examples with our own code first and check our metric is the source's; draw what it counts on one case before believing its number.** `dark%=94.2 (94.2 = splash, ~85 = picker)` was backwards: splash **98.9%**, picker **94.2%**. ×2: CB-R2 took Hovius's 1.91-2.23 but divided by the nearest outlet where Hovius used the mean spacing and counted only rivers of 1 000 km2; three Python rounds were judged on it before real flanks were read, and our code puts all nine real flanks outside it (2026-12-19, `causal-belts-cb6-flanks-2026-12-19/README.md` section 2). ×3: the Hovius reader that replaced it took a flank's half-width from belt ground the flank does not reach (31337's island arc read 10-12 on every arm, the bare one too) and counted outlets at a flank's lateral end as its teeth; only drawing the counted outlets (`outl.py`) showed both (2026-12-19, `causal-belts-cb6-folded-2026-12-19/README.md` section 1) | An uncalibrated metric converts a glance into false confidence |
| **Read a size, position or detent from an animating control** | **Await the tween.** A sheet read `609.0 px = 232.32 dp`; six runs gave **592 / 589 / 575 / 574 / 506 / 510** inside a 0.28 s detent tween | Await, repeat, quote the spread |
| **Search for probes that touch shared state** | **Search for the CONSTANT as well as the literal path**: counts of `user://` probes read 28, 26, 26; the answer is **28** (two use `DccSettings.CONFIG_PATH`) | Grep both |
| **Write "it matches the design"** | **Quote the departures table.** "Sub-dp" fidelity from a subset; the spec lists about twelve departures, including **10 parameter groups vs the canvas's 8** and a slider row **floored to 44 dp vs 22 px** | Conformance is the whole table |
| **Count log lines as a health signal** | **Ask what generates the lines**: a diagnostic build talks MORE when sicker. The 56-line build is 5 real + 51 `has no WorldGen.<sym>()`; 5 was healthy | Identify the line source first |
| **Write a caveat into your own brief** | **A caveat you reason past launders the conclusion.** *"Absence of those warnings is NOT evidence"* made the 5-vs-50 metric unusable, and it was built anyway | Check what the caveat invalidates BEFORE the next paragraph |
| **Escalate to a bisect, a rebuild, or a large row** | **Reproduce the failure ONE more way, cheaply, first, with your eyes.** One screencap would have ended a 33-commit bisect | **The cheapest disconfirming check before the expensive confirming one** |
| **Trust a probe that reads `user://`** | **A probe sets up the state it asserts on, or declares and clears it.** `_nwsize_probe` on a byte-identical tree got **fail=1 twice** in one session and **fail=0 twice** in another: `cartalith_settings.cfg`'s `[recent] paths` and `projects=…/Worlds` are WRITTEN by probe runs | A probe reading what siblings wrote can go green for unrelated reasons |
| **Blame persisted state for a probe that disagrees between sessions** | **Check the DISPLAY DRIVER first**: `RenderingServer.frame_post_draw` fires **0 of 240 frames headless**, **239 of 240 windowed**, and `app.gd::_open_welcome_when_drawn()` awaits it | An mtime inside a run window is a coincidence |
| **Fix a touch hazard on a text field** | **The lever is `focus_mode`.** `Viewport::_gui_input_event` grabs focus **before** `_gui_call_input`, so `accept_event()` never helps; `MOUSE_FILTER_PASS` forwards nothing (`LineEdit::gui_input` accepts every left press) | A five-way table settled it; three plausible fixes failed |
| **Override a stylebox on a `Button`** | **`flat = true` voids EVERY stylebox override**, `hover` too (13 sites drew nothing); the tell is a selected state distinguished only by ink or opacity | Render and read pixels |
| **Run `--check-only`** | **Pass `--script res://…` too**, or Godot BOOTS THE PROJECT and looks hung (a "20-minute" check returns in seconds) | Returns in seconds |
| **Rule on a plurality** | **Count the POPULATION first**: all 8 nodes of the winning padding belong to a different height role than the control ruled on. Four wrong figures passed through that row | State the population beside the count |
| **Write a stop-and-report gate into a brief** | **A REQUIRED OUTPUT FIELD, not prose**: each gate HIT or NOT HIT with the deciding measurement. **×2 in five days:** a lane recounted, disagreed and implemented anyway (2026-09-08); another quoted *"88 dp > 66 dp budget"* then called it *"no collision"* (2026-09-12). **×3, 2026-09-12:** a lane wrote *G3: HIT* and shipped a 45-line change anyway | **The field made the breach visible, not impossible**; a verifier treats any code change after a HIT gate as blocking |
| **File a defect you saw in a screenshot** | **Crop to full resolution and re-look.** A downscaled view showed two clipped labels; only one was real | Full-resolution crop |
| **Append a row to `OUTSTANDING_WORK.md`** | **`rstrip() + row` lands in the LAST ARCHIVE block**: right for closed, wrong for open (open rows go at a numbered-section anchor). Both were backwards in one edit and the counter stayed CONSISTENT | Print the section each row landed in; assert it matches the row's state |
| **Write to the guarded docs while a verifier runs** | **Say so in the verifier's brief**, or it chases the edits as unexplained drift (168 added lines, 2026-09-12) | Name the file and when |
| **Measure "before" with a mutant** | **Reproduce the ORIGINAL measurement first.** `if false and …` left an empty 26 px container: bug read as 77 % clipped vs the real 45 % | Reproduce the original first |
| **Report a control as disabled from reading its code** | **A guard's else-branch reason is not the control's state.** *Erode (droplet)* and *Count painted lakes as water* were listed disabled; both guards call `_has()` and both methods are exported `#[func]`s, so both are enabled | Check what the guard evaluates in a current build |
| **Run two batches at once** | **Measurement-disjoint, not only file-disjoint**: a lane moving a dock minimum, frame floor or timing corrupts another lane's before/after | Name each lane's measured quantities in the briefs |
| **Compare against HEAD while other lanes run** | **Scratch copies only** (`git show HEAD:<path>` into the scratchpad); **never `git stash`, `git checkout -- <file>`, or HEAD over the live file.** wf49 (2026-09-13): HEAD's `dcc_shell.gd` copied over the live file twice, and a `git stash` on `world_workspace.gd`. **×2, same day:** wf52 reverted a hunk in the live file with Edit despite the rule in its brief. **×3, 2026-09-23:** a bare `git stash` while two OTHER lanes had uncommitted work swept up a long-dead stash (a resurrected `main.tscn`, a stray `project.godot` edit), and `git stash pop` conflicted | `git stash list` empty at the end; the report names every HEAD copy's path. **Whole-tree snapshot: a scratch worktree (`git worktree add`)**; if a stash is unavoidable, `git stash push -- <own files only>` |
| **Isolate a probe's user dir** | **Godot 4.7.1 has no `--user-data-dir`**: the flag's value takes the positional scene slot, running the interactive MAIN scene against the live user dir (2026-09-13: four boot-timing runs rotated the owner's Godot logs) | Isolate by a project copy with a distinct `config/name`; the probe's first log line appears and the live user dir's mtimes do not move |
| **Fix a stale cache or an invalidation bug** | **Enumerate every writer of what the cache depends on.** 2026-09-13: a tile-cache fix covered one of three sculpt-commit buttons and none of undo, redo, revert, erode or the paint commits. **×2, 2026-11-28:** Ruling HF's `tl_range()` extent cache is dropped only by `timeline_records_changed`, and the timeline prompt's Import, Link and every Undo wrote the vault's events without emitting it, so the strip kept the old track and counted the imported events "off the axis" (the owner's "the import doesn't seem to work"). A listener connected before the drop runs before it: defer the re-read **2026-12-20 (note editor Write tab, front matter):** on 4.8 a `TextEdit` keeps its OWN copy of what its `SyntaxHighlighter` served, so `clear_highlighting_cache()` + `queue_redraw()` re-asked no line and the old colour stayed on screen, while a check that read `get_line_syntax_highlighting` (the highlighter's cache) passed. Only an edit (from one line above it, down), a theme change or re-assigning the highlighter re-asks (`markdown_highlighter.gd` `drop_drawn_colours`). A staleness check must read the DRAWN pixel, not the cache | Grep every writer (every `map_view.texture =`, every `timeline_decide`); probe each; read the consumer's state AFTER the write, a second later; for colours, the pixel of the frame |
| **Brief a layout change from a spec document's summary** | **Open the canvas markup and name the element.** wf49 briefed *"the canvas's 2-column grid"* from `TABLET_UI_SPEC.md` §2.4; the grid (`st.grid`) holds toggles/segments, sliders are full-width (`st.sliders`) | Quote canvas lines, not the paraphrase |
| **Print from a Windows Python script** | **Print ASCII-safe or set `PYTHONIOENCODING=utf-8`**: printing `▸` to cp1252 crashed a filing script after its first save, behind a "refuses to run twice" guard | Every print after every save |
| **Put a question, or a factual premise, to the owner** | **Verify the premise at the symbol, and search `LARGE_ITEM_RULINGS.md` for the question.** ×2. Star forts "never generate because settlements carry no `fortified` trait": the Place Editor writes it, the bridge reads it, the engine grants the fort; only the drawing was missing (**a stale code comment**). **2026-09-23:** Ruling AP re-asked landmark questions ruled on 2026-09-06 (rulings 10, 12, 13, 16) or earlier that day **×3, 2026-12-23: a list of what changed is a premise too.** The short list of 24 text changes for the owner was judged right by reading; in the running app three rows were untrue (a button under the wrong menu, a menu name that does not exist, a removed control said to have a work row). SW-1's list for the owner named a river that ends behind a 39 m wall; it was a stub no drawn river passes. Try each row of such a list in the app, or at the world it names, before the owner reads it. **×4, 2026-12-23: a study's claim is not a fact until it was run.** The look study wrote that 800 km maps do not change, "by control flow, not run"; the question to the owner and Ruling LC item 47 said "maps of 800 km stay as they are". Built, it holds from 1 024 cells up; on 512 cells an 800 km map's plains lose half of their fine detail (`refactor-r1.5-look-verify-2026-12-23/README.md` section 4). Hand on a study's "not run" with the claim, and name the sizes it was measured at. | Grep the rulings for the subject, open the symbol the answer would build; quote both or say neither exists |
| **Say something is OCCLUDING something else** | **Check the two edges merely COINCIDE**: a sheet's clip and the nav bar's top both derive from `_phone_nav_reserve()` | **Sample a pixel at the covering element before and after** |
| **Assume a device-only defect needs the device** | **Try the desktop composition first**: windowed 1080×2340 `--force-touch` reproduced within **3 px** of the device | Windowed 1080×2340 `--force-touch` |
| **Capture a sheet, drawer or anything with detents** | **Name the detent and re-measure at it**: chips clipped at peek are fully visible one detent up | Re-measure at the original detent |
| **Conclude a control does not respond to a tap** | **Check the control is still on screen**: MORE, MAP and PLAN "stopped responding" under a full-screen panel | Screencap first |
| **Screenshot a running app as evidence** | **Take two and diff them**; differences outside the clock mean a mid-animation frame | **Record the installed build's `lastUpdateTime`** |
| **Quote a count from a DIAGNOSTIC probe** | **Check its transform is the real draw's**: `Rect2(ZERO, size)` vs the renderer's INSET content rect gave 133 failures vs 151 | The ratio held; the count did not |
| **Write "structurally cannot"** | **Check every consumer**: a guard skipping untriangulable polygons "cannot lose ink", **false for the ink pass, which strokes via `draw_multiline`** | Enumerate every consumer |
| **Fix a probe's ordering bug** | **Ordering alone rots**: assert a value that DIFFERS between the two states | Value that differs between states |
| **Cite a line as evidence that a defect is live** | **Read the block, not two lines**: for a draw call read what BRACKETS it (`push`/`pop`, `_begin`/`_end`) | **`git log -S` the helper**; a site fixed two weeks ago reads like one never broken |
| **Read several lines with `sed -n 'Ap;Bp'`** | **It prints in FILE order**: a reversed read put a false "line numbers are swapped" correction into a brief | One line at a time, or `awk 'NR==A{print "A: "$0}'` |
| **Strip comments and strings to find call sites** | **Strings FIRST (triple-quoted, then single-line), then comments**: a `#` in a string orphans its quote and eats newlines (299 lines → 62) | **Self-check by line count** |
| **Assert that a converted value CHANGED** | **Inequality plus a suffix is satisfied by relabelling**: reconstruct the NUMBER from the converter (`DccUnits.to_unit()`), not a typed constant | Expected number from the converter |
| **Fix a formatting inconsistency you just exposed** | **Check which side is non-conformant**: two styles side by side usually means one was ALREADY wrong; `design/**.dc.html` decides | Consult `design/**.dc.html` |
| **Chase an engine "bug" reported by a probe's own scan logic** | **Verify the probe's read against the API contract first.** A 26 000-cell scan via `d.has("water")` reported the 2026-09-20 showcase world 100% ocean, surviving a `sample_cell()`, a `.dll` rebuild, standalone `generate_terrain()` (65% land) and `godot_print!` in `absorb()` (land 1 485 988 / ocean 881 766 / lake 317 174) | If the engine crate tests clean in isolation, suspect the probe's read |
| **Guard a fixture on several conditions before trusting it** | **Count the INTERSECTION the guards certify.** LOD-D4's glaciated fixture (2026-09-21) put flow in the valley and altitude on the flanks, so `build_glacier_potential`'s two conditions never met: zero gated cells with three guards green | Compute the AND and assert it non-empty |
| **Measure "the picture" from a tile render without accounting for the frame** | **`apply_border`'s opaque margin (`max(0.014·gw, 10)` cells) is in every tile render**: LOD-D4's `the_metrics_agree_with_the_picture` read 89.3% because the tile at `y0 = 8` sat in the border (424 frame pixels counted as mismatch) | Sample outside the margin or exclude it |
| **Declare a list, a backlog or a sweep exhausted** | **Read it end to end once.** Three partial surveys of `OUTSTANDING_WORK.md` (2026-09-23) said "no decision-free work left"; a full read found two (`b19b9ea`, `b5aff17`). See the 2026-09-23 entry | Name the method ("read §1-§4 row by row") |
| **Act on a summary's bucket for a row** ("ready", "no decision needed") | **Re-read the row's full text first.** Multi-ridge orogeny and IN-13's caravans were bucketed "no decision needed"; one row *"does not authorize building it"*, the other held two unchosen options (went to the owner as Ruling AP). ×16 instance of the backlog-row entry | Quote the row's gating sentence beside the bucket |
| **Read a reference comment about what a later version did NOT change** | **It is not evidence of what the earlier version did; open the earlier code.** v1.05's *"BASE per-cell map loop is untouched"* hid that v0.103's lake stamp was never ported (lakes flickered on zoom, `13062e5`) | State what the earlier code does, with its frozen-reference line |
| **Cull anything inside a Godot `_draw()`** | **Godot does not re-run `_draw()` when an ANCESTOR moves**: only zoom queued a redraw, so a pan kept the old cull (`13062e5`, `ViewportHost._update_lod()`) | Pan at unchanged zoom; culled content must appear on revealed ground |
| **Declare a class of documents cleaned** ("all design docs", "all scope docs") | **Enumerate the class from `CLAUDE.md`'s routing table, not a filename pattern**: "design-document cleanup is complete" (2026-09-23) missed eight documents (e.g. `ANDROID_UI_SPEC.md`, `TABLET_UI_SPEC.md`) | Paste the list and its source into the report |
| **Paint a layer into the map in a shader (rivers, any overlay that used to be a clipped stroke), or add or remove a clip** | **A clip a layer gets for free from its parent is lost when the layer moves or the clip goes.** A stroke was clipped by the overlay's scissor; a shader-painted layer is not (RIM-1: coverage ratio 1.17 until the frame weight went into the field). Since Ruling LA (a) (2026-12-20) the frame lies outside the map and its fade (`render::border_cover_f`) is gone; the overlay is clipped to the plate's outer edge (`MapOverlay._plate_clip_rect`). The reverse bit too: LA (a) dropped the scissor and edge labels ran off the plate. Name the clip each layer relies on and carry it explicitly. | Compare coverage painted vs the old path with extra tints switched OFF (a floodplain tint counts as coverage otherwise); expect ratio near 1.0 |
| **Add a control to a tool bar or options row, or call it phone-ready** | **Check that a thumb can reach the bar, not that the probe passes.** Arming Paint selects WORLD, whose phone GENERATE sheet hides the tool-options row, so Size/Erase/Original were unreachable and the probe passed only through a forced reveal (Ruling BR, 2026-10-04). | The probe must reach the control through the real tab/sheet path; a probe that writes `_phone_tab` or calls a refresh itself is not a reachability proof |
| **Set a setting by its string name in a probe** | **A setter that ignores an unknown name makes the leg vacuous.** `DccSettings.set_marker_style("glyph")` does nothing (the name is `icons`), so a leg labelled Icons ran on Painted and passed with the same 377 px; the Circles leg also read a frame no redraw had touched. 2026-11-16, `_custompins_probe`, caught by looking at the frame | Assert the setting reads back (`marker_style() == name`) and make the positive control differ between the two modes; open one frame per mode |
| **Compare two `RENDER_VIDEO_MEM_USED` / `RENDER_TEXTURE_MEM_USED` reads (a probe's memory bar)** | **The monitor counts engine caches that only grow: the text server's glyph atlas (twenty new label sizes grew it 12.4 MB and it stayed after the labels were freed) and the 3D renderer's render buffers after its first use (13.0 to 23.6 MB).** A baseline read at the start of a run against a figure read after the legs have drawn more text read 12.5 MB high (`_view3d_quadtree_probe` F, 151 to 153 MB against 149.6, 2026-12-20), and it looked like an app leak for a day. | **Read both sides in one session state** (drop the thing measured and read again, as `_drop_3d` and `_baseline_2d` do), say which caches are in both, and bar that the drop freed what it should. Rule out a leak first: node and orphan counts flat, the tree's textures unchanged across the cycle, then a control that grows the cache on purpose. `×1` |
| **Edit or mutate a source file from Python on Windows** | **Text mode rewrites line endings** (`open(p, 'w')` writes CRLF for every `
| **Change a `PackedVector2Array` (any Packed array) you read out of a Dictionary or Array in GDScript** | **Godot 4 passes Packed arrays by reference: `var out := points` then `out[i] = v` writes the stored array.** `duplicate()` first. 2026-11-23 (sea-lane ends): `_attach_route_ends` moved each lane's end onto its marker inside `_sea_routes` itself, so at the next zoom the end was no longer on a cell corner and the stroke kept the x1 bank point, 139 px off at x64 | Read the source array back after the call in a probe; it must be unchanged (`tools/sea_lane_ends_drive.gd`'s engine-end column) |
`; a text read hides the file's own), so a hash-checked restore failed and a multi-line literal missed a CRLF file. Read and write **bytes**, normalise endings only to match, write the file's own endings back. 2026-11-16, ×2: the mutation harness and an edit script. **×3, 2026-12-06 (Ruling IX):** `sed -i` in Git Bash rewrote a CRLF source as LF throughout (`town_freeze/tests.rs`: `file` read "with CRLF line terminators" before the edit and not after; put back before the commit), and a mutant whose `old` string ended in a newline escape was skipped as "occurs 0" on a CRLF file and counted as not killed until re-run without it. Check `file` on a source after any shell edit, and read a mutation run's SKIP lines. **×5, 2026-12-14 (CB-0):** `sed -i` again, on `orogen.rs` and on `archive/OUTSTANDING_DONE_LOG.md`, both caught by `file` before the commit; edit through a bytes-level helper that keeps the file's endings. **×6, 2026-12-15 (CB-3b):** `sed -i` narrowing a probe's seed list rewrote `cartalith-engine/src/lib.rs` (8 329 lines) as LF; caught at once and written back through Python with CRLF | `git diff --stat` shows only the intended lines; the file's hash after a restore equals the hash before |
| **Port a scope's first-match rule list (a chooser that tries A, else B, else C)** | **Check every branch is reachable on real data before porting the order.** `TOWN_LAYOUT_SAVE_SCOPE.md` §4.4 tried streets before gates and bridges, but every gate and bridge lies on a street, so no pin could ever bind to one (2026-11-22, found by `gates_reattach_by_bearing` going red on its first run). | A test that places a point on each branch's feature and asserts that branch is chosen |
| **Ask the map, in the frame of a zoom or pan, where a pin or its name is drawn (a dry run of a placement pass, a probe's read right after `zoom_step`)** | **Some inputs of that pass land frames later.** The settlement markers' river-bank offsets for a new zoom step are built on a thread and the last step's are answered meanwhile (`EngineBridge.settlement_bank_offsets`, `wait` false), so a name that fits beside a pin in the frame of the zoom can be crowded out two frames on. 2026-12-07 (Label manager Locate): `MapOverlay.label_draw_state` said "drawn" and the built map did not draw the name. It was found only once the probe typed a seed: three green runs before it were three different worlds (New World draws a random seed) | Ask the exact value (`MapOverlay._bank_sync(true)`, the export's `wait`) or let the build land before concluding; type a seed into a probe's New World and re-run on that seed; assert against the BUILT layer (`pin_name_key_at`, pixels), not only the dry run |

## Why each rule exists

One entry per mistake that shipped: what happened (shortened), the cause, the rule and how to verify it. The
session narrative behind each is in `archive/MISTAKES_2026-11-29.md`.

### [2026-11-30] A readout that stopped before the work did, and a window that was not clipped

The owner reported on build -004 that generation hung "around stage 10" on the OnePlus 12 (and that opening a save also hung). Stage 10 (`Resources & soils`) is ticked at the very end of `generate_terrain`, so it is the last thing the readout can say; the civilisation layer (`compute_civilisation`), the render warm-up (`warm_render_caches`, which builds every town's layout context for the markers' table) and the main thread's handlers all run after it and report nothing. Off-device the engine's ten stages were bounded on every run (32 runs, 16 seeds, GPU on and off, 1 to 16 threads: 7.7 to 30 s); the time was in the warm-up's per-town contexts, where one town on seed 123 took 28 to 40 s because the river-band stamp in `finish_water_ctx` walked a window of `(2r+1)^2` cells a step without clipping it to the 77 x 57 raster (a drawn river is kilometres wide at 40 075 km). Rule: clip a window to its raster before walking it; judge a loop at the largest world, per town, not on average; and give every unreported phase a step name (`gen_watch`; read on a device with `adb logcat -v time | grep cartalith_godot`, the logcat tags being module paths, not `cartalith-gen`: see the logcat-tag entry). Verify: the two `river_band` tests in `cartalith-civ` (the clipped walk equals the unclipped one cell for cell, and its cost is bounded by the raster), and `_hang_repro.gd` (seeds at 2048 x 1024, `CARTALITH_SLOW_TOWN_MS=1000`). ×1

### [2026-11-29] A symbol that only Windows could draw: the quick bar's `+`

The quick bar's `+` chip was U+FF0B FULLWIDTH PLUS and its overflow chip U+22EF. No bundled face carries either, and no non-CJK Android font carries U+FF0B, so the Pad drew an empty chip (the owner's report) while every Windows frame, probe and mutant was green: Windows falls back to Segoe UI Symbol. `dcc_theme.gd` had recorded the same codepoint's tofu on the 6T in its `DccIcons` table and fixed that one place, not the class. Rule: judge a glyph against the font that draws it; the cmap check is the proof and a Windows frame is not. Verify: `_glyphcover_probe.gd` (and `tools/font_coverage.py` for a device's own fonts). ×1

### [2026-11-23] A "no-op" generation change shipped without running the ignored baselines ×3

`600a7b65` (2026-11-22, the orogen gully lattice cap `MIN_LATTICE_CELLS`) said it changed nothing "wherever the grid already resolves the wavelength", checked that at its own 800 km fixture, and never ran the 12 ignored `fh_r2_baseline`/`g1_baseline` tests. It moved all ten 40 075 km worlds in three of them (relations, belief, urban, manpower, the EA verdicts), and the pins sat red for a day across 83 commits until Ruling HR's session saw them ... Rule: a "no-op" claim about generation is a claim about every world size; run the ignored baselines, or say you did not. **Again 2026-12-13:** the Volcano leftovers (`757efd92`, two §7p switches on in the app) ran the knowledge fixtures but not these 12; `g1_0_baseline_columns` (two 707 / 800 km rows) and EA-0's sweep hashes sat red on main until Ruling KI's lane bisected them (2026-12-14). Any switch on in `params::defaults` moves generated worlds: run the 12, whatever the change claims.

### [2026-11-22] A scope's precedence order that made two branches dead

The town-layout scope (§4.4) chose a pin's feature as: building, plot, street within 6 m, gate within 12 m, bridge, plaza, ground. A gate is where a road meets the wall and a bridge carries a road, so both always lie within 6 m of a street and the scope's order could never bind a pin to either; the gate re-attach rule built on top of it would have been dead code that every test passed. ...

### [2026-11-22] A new codec that a second reader inside the shell cannot decode ×2

Format 3 (Ruling GX) made every raster Zstandard. `cargo test --workspace` was green, and so was the windowed pass for the save and open paths, while the open-project gallery's thumbnail (`open_project_dialog.gd`'s `_render_thumbnail`) still read the heightmap with Godot's own `ZIPReader`, which cannot decode method 93: every new save would have drawn the placeholder. ... Rule: when a format's bytes change, grep every reader of it in every language, not only the crate's own.

### [2026-09-03] Believing a backlog row instead of re-opening it ×16

**Mistake:** Work was scheduled and briefs written against rows already done or whose blocker had lifted: seven described built work (e.g. ...

**Cause:** Treating `OUTSTANDING_WORK.md` as state rather than a router.

**Rule:** Re-open at the cited symbol (not the line) before acting. For a summary of rows, re-read each row's full text before trusting its bucket.

**Verify:** The report names the symbol opened; for a bucketed row it quotes the row's own gating sentence or says there is none.

### [2026-09-03] Encoding "no value" as a plausible value ×5

**Mistake:** `Option<f64>::None` -> `0.0` where `0.0` is a legal Crowding (44 of 614 rows); `harbour_scale` defaulting to `1.0` and printing as measured; `wall_spec` defaulting to `"none"`; `VRAM budget: 0.0 GB` where `0` means *no cap* and is the shipping default; `float(<null>)` in a GDScript ...

**Cause:** `unwrap_or` / `get(k, default)` used to avoid handling absence, which is information the reader needs.

**Rule:** Omit the key; callers use `has()`; dash with the reason.

**Verify:** `grep -nE "unwrap_or\(0\.|get\(.*, ?0\.0\)|get\(.*, ?1\.0\)"` over the diff, then render over real data and count.

### [2026-09-03] Leaving prose that describes the old behaviour ×54

**Mistake:** Controls disabled by reasons that had become false; `render.rs`'s module doc listing `rockSlope` refinement as **excluded** in the file that had just implemented it; `STATUS.md` naming three deleted probes as "present and uncalled"; a panel formula inverted against its engine. ...

2026-12-19: Ruling HM (a town's river never narrower than the map draws it) floored a stream's width at 92 m or more, and `_rivertown_probe.gd` kept finding stream towns by `river_w <= 5.5 m`, so for four weeks it reported "no world has stream towns" while 47 of 214 had one and most kept the port Ruling HE removed (`docs/evidence/rr-t2-stream-towns-2026-12-19/`). A probe that selects by a proxy for a class must be re-checked when a later rule moves the proxy.

2026-12-21, four more, all probes left red or hung by a change that never re-ran them (FX-12 triage, `cartalith-native/docs/evidence/refactor-r1.5-fx12-2026-12-21/README.md`): `newworld_sync` waited for ever behind the unsaved-world card of `1e9e72ca`; `civilcensus` phone looked for the menu path MS-4 removed (`9bae6952`, 34 reds); `exportdialog` expected the width without Ruling LA (a)'s margin; `vault` expected the name `c3250eda` replaced.

**Cause:** Behaviour and the prose describing it live apart; one gets edited. The prose was true when written and nothing re-reads a comment because a *different* crate landed.

**Rule:** A stale comment is a defect, not a nit. **A reworded reason that is still false is worse than the original — it looks freshly checked.** Re-opening backlog rows does not find these.

**Verify:** Grep the touched files for the old behaviour's vocabulary. Sub-shape sweep: `grep -rn "cartalith[-_]" --include=*.gd shell/ | grep -iE "no |not |never |missing|absent"`, then open every symbol named.

### [2026-09-03] A test that compares a constant against itself ×2

**Mistake:** `assert_eq!(e.brush.r, ICON_BRUSH_R_MAX)` and `assert!(err.0 < MIN_REGION_WORLD_AXIS)`; six constants and an RNG seed survived mutation with the suite green.

**Cause:** The assertion was written from the implementation, so it restated the code instead of pinning it.

**Rule:** Assert literals, or the independent thing the value must equal (`generate_sized`'s own `grid_w.max(4)`, the reference's `min="2" max="60"`).

**Verify:** Mutate it; the test must go red.

### [2026-09-02] Declaring green without both checks ×3

**Mistake:** (a) Commit `0f0fe55` used an undeclared `_label_cull` in a `.gd` file: `cargo test` said **2 821 passed, 0 failed** while `shell/app.gd` would not compile. ...

**Cause:** The Rust suite and the Godot shell are separate compilation domains and only one is in CI; blast radius was reasoned, not measured. (c): the set was guessed from a naming pattern, not read from where it is defined.

**Rule:** `cargo test --workspace` **and** parse-check every `.gd` you touched plus `shell/app.gd`. Ship divergence behind the app-boundary pattern so goldens stay bit-identical. For a documentation pass, enumerate the class from `CLAUDE.md`'s routing table, not a filename pattern.

**Verify:** Paste the summed total line; grade `.gd` only on stderr containing "Parse Error" / "Failed to load script" (exit code is unreliable). For a document class, paste the enumerated list and its source.

### [2026-09-03] Covering some inputs of a thing, not all of them ×3

**Mistake:** `with_ground_tiles` reached the on-screen builder but not `export_raster.rs`, so every exported PNG blended the flat swatch. ...

**Cause:** Enumerating from the case in front of you, not from the thing's definition (consumers, `match` arms, signature).

**Rule:** Derive the list from the definition. For a capability, grep every builder/consumer; for a staleness key, **read the signature and cover every argument** (the belief key now names `belief_seed(faction_of, faction_religion)` in its doc). Divergences that move no pixel at the default are invisible to the suite.

**Verify:** Change each consumer / arm / input in turn and confirm the dependent thing reacts.

### [2026-09-03] Single-sample timings written as measured fact ×3

**Mistake:** A lane that closed *"average the benchmark over multiple runs"* wrote three single-sample figures into doc comments and a scope document: a 416 ms handshake re-measured at **730 ms**; a "5× spread" at **1.4%** (contaminated by parallel `cargo test`); a "halving" at 1.35×.

**Cause:** A number from a real run feels like a measurement even when it is one sample from a noisy device under contention.

**Rule:** Median with min..max, or state the direction, not the factor. Run timing harnesses alone. No point estimates in doc comments.

**Verify:** Re-run independently; compare against the stated spread.

### [2026-09-02] Claiming a measurement that was never run

**Mistake:** Agents were told damping `impact_field` would fail sixteen `cartalith-civ` golden suites, "measured, not hypothetical"; it reaches the civ layer nowhere (27/27 pass). ...

**Cause:** Carrying a real figure from an adjacent change and restating it as re-measured.

**Rule:** Never write "measured" for a number you did not just produce.

**Verify:** Reproduce from the command shown before it enters a decision record.

### [2026-09-03] Mutation tooling that corrupts the tree ×4

**Mistake:** (a) A `sed` script silently failed on patterns containing `*` (BRE quantifier), reported them SURVIVED, and scored a non-compiling crate as SURVIVED. ...

**Cause:** Mutation testing treated as a text operation, not a transaction.

**Rule:** Python only; exact literal replace; occurs-exactly-once assertion; BUILD_ERROR separate from SURVIVED; restore in a `finally`. Never `sed`, never a whole-file backup. A `finally` does not run when the harness is killed.

**Verify:** Grep zero MUTANT residue; hash the file against pre-run, and compare the copy with its source after any stop.

### [2026-09-03] Using a helper that does not exist ×2

**Mistake:** Wrote `_link(...)` in `menus.gd` and `_group_thousands(...)` in `dcc_units.gd`; neither existed.

**Cause:** Assuming a convention by analogy with a sibling file.

**Rule:** Grep for `func <name>` before calling it. In `menus.gd`, a `_todo` where a `_signpost` belongs makes `command_index.gd` count a shipped feature as missing.

**Verify:** `--check-only` on the touched file.

### [2026-09-03] `--import` strips `project.godot` comments

**Mistake:** An import removed **83 lines** of `;` comments (why `orientation=6` is an int, why there is deliberately no `stretch/mode` key). ...

**Cause:** The variant parser rewrites the file without preserving comments.

**Rule:** `project.godot` is off limits. If an import is unavoidable, diff afterwards **every time**.

**Verify:** `git diff …/project.godot` empty; `git checkout --` if the only change is deletions.

### [2026-09-03] A token re-base silently invalidated four relationships

**Mistake:** The 2026-08-31 token re-base changed values other code had built *relationships* on. ...

**Cause:** A re-base is verified against its *sources* (each new value is right) while the properties that matter are *differences between* values, which no test or golden covers.

**Rule:** After changing a shared token/constant set, re-check every relationship over it: contrast ratios, adjacent-pair deltas, comments recommending one value over another. A literal colour is worse than a token: it cannot be remapped (`remap()` matches a baked colour back to its token, a literal to none).

**Verify:** Compute deltas and WCAG ratios for both palettes, not one; a light-only or dark-only defect will not show in a single capture.

### [2026-09-03] Citing a rule in a brief is not satisfying it

**Mistake:** A verification brief said *"Dark theme, 1080x2400, count rows with no pixel above RGB(23,23,23)"* with **no mechanism for getting dark**. ...

**Cause:** Writing the rule into the brief feels like applying it. A rule names a hazard; a *check* must establish the conditions the hazard needs.

**Rule:** For each check, name the **mechanism that establishes its precondition**. Build the verifier's input from what actually returned; a failed lane supplies no claims.

**Verify:** Ask of each check: what result would refute the claim, can this check produce it, and does its environment satisfy its premise?

### [2026-09-03] Orchestration errors that waste a wave ×16

**Cause:** Briefs built by copy-paste; partitioning by file with no route for cross-lane findings.

**Rule:** One brief per lane, checked before launch. Escape every backtick in a workflow template literal and run `node --check`. Resolve a named item to its **actual file** before assuming the ownership list covers it. Serialize lanes sharing a file rather than forbidding the edit, and instruct lanes to **report** false prose in files they do not own. **Check your own verification instruction is discriminating** — a condition that cannot fail is worse than none. Four have shipped: a 393x852 probe size where `phone_scale()` is 1.0; a count that is 0 by construction; a working-tree `git diff` emptied by a mid-verification commit; and `git diff <hash> HEAD` where `<hash>` **is** HEAD.

**Verify:** Re-read each prompt for a foreign lane's heading before launching. Ask what result would refute the claim, then check the instruction can produce it.

### [2026-09-07] Two of my own, one hour apart: a batch closed early and a row copied from a brief

**Mistake:** (1) Batch `wwz9r4i2t`: the workflow's run directory was not found under `~/.claude`, read as "the run is over"; the batch was closed and `9ae7fad` committed **mid-verification**, after which `git diff` stopped being evidence. ...

**Cause:** A document I wrote treated as evidence about the tree: the run directory stood in for the run, the brief for the code. **A file I authored is a claim like any other.**

**Rule:** Wait for the completion notification before closing a batch. Re-run the measurement in the same breath as writing a "still X" into the backlog, above all when the number came from a brief.

### [2026-09-07] Four in one day, all one shape: my own words used as evidence

**Mistake:** Two more in the Android batch. ...

**Rule:** Before a fact goes into a durable file, re-derive it from the tree in that edit; if that is not cheap, **write the symbol instead of the number** (`grep -n stageRows` is seekable forever).

### [2026-09-07] A flaky save test that hid 57 targets, and a helper that passed on nothing

**Mistake:** A verifier's `cargo test --workspace` returned **100 result lines / 2 387 passed** against a floor of 157 / 3 253: `cargo test` fail-fasts and one failing target **skipped 57 others silently**. ...

**Rule:** Compare what the format promises is stable (pinning `last_modified_time` would have deleted a documented feature). A collection-returning test helper asserts its own non-emptiness (this one asserts `project.json`; `0..0` now kills both tests). **A test comparing two runs of one writer catches only a writer unstable BETWEEN runs, never one stably wrong**; ordering is pinned by the pyramid test's `assert_eq!(tiles, sorted)`.

**Verify:** 157 result lines, 3 253 passed, 0 failed, 28 ignored.

### [2026-09-07] The phone was running the mutation build

**Mistake:** A lane proved an 8 dp gesture-arbitration threshold (fixing 242 sliders) by mutating it both ways, restoring the tree perfectly (sha256, `RESTORE SAME`), but installed an APK per mutation and **left the last on the phone**: installed `base.apk` hashed `d32a75d8…` = ...

**Rule:** A mutation harness that installs restores the device too. Each of these was a true measurement generalised past what it measured (restore covered tree not device; census covered one boot state; inventory one base class): name the state and stop the claim's scope there.

### [2026-09-07] The probe undercounted the class it existed to count

**Mistake:** The gesture census walked the tree with `get_children()`, omitting internal children (4 401 nodes vs 5 512) and hiding 12 `SpinBoxLineEdit` and a `TabBar`; corrected: `SpinBoxLineEdit` ×5 and `LineEdit` ×18 under live scrollers, where the report said 4. ...

**Rule:** `get_children(true)`; "not this mechanism" is not "not a hazard"; severity is measured, not read from the mechanism; two true facts side by side read as cause and effect, so invert the gate to test.

### [2026-09-07] I filed a blocker for a bug that never existed

**Mistake:** A row said the Android app boots only because its native library is stale, and a batch was dispatched to bisect 33 commits. ...

**Rule:** A screening metric needs a known-good and a known-bad reading, both in its label. A caveat you reason past launders the conclusion. Ask "does the failure exist?" before "what explains it?"; reproduce one more way, cheaply, first.

### The probe could not see the class of thing that was wrong

**Mistake:** Five times on 2026-09-07 a defect the owner found by hand had a **green probe** right about what it measured: `_jpinsw_probe` measured a panel nobody could see (`_left_panel.visible` true, `is_visible_in_tree()` false); `_detent_probe` passed a 19.84 dp handle against a 44 dp floor by ...

**Rule:** Before trusting a probe, name the class of defect it CANNOT see. Never merge **it renders**, **it can be operated**, **it can be FOUND**; the third keeps failing.

### A candidate hypothesis in a brief is a liability, not a head start

**Mistake:** Three consecutive briefs gave a lane a named cause and all were wrong (the sculpt drawer was a 19.84 dp target, not gesture arbitration; both PC file-browser candidates were false, one **structurally impossible**: `wrap_controls = true` means a `Window` never draws under ...

**Rule:** Label a candidate as a candidate and say eliminating it is worth more than a plausible fix; a cause stated as fact turns an investigator into a confirmer.

### A check that cannot fail is not a check

**Mistake:** Four mechanisms, all green on 2026-09-07: it never ran (`_nwclip_probe` printed `fail=0` on desktop; `is_phone()` needs touch); it measured the wrong surface (`_tabfit_probe` asserted the dock row only and exited 0 while printing `overflow=285.0`); it asserted the defect ...

**Rule:** Name what the probe cannot see and what would make it go red; if neither has an answer it is decoration. The cheapest repair is usually a distinct exit code that binds the existing output.

### [2026-09-08] The probe passed the exact defect it was written for

**Mistake:** `_unitsflip_probe` asserted the drawn Position string ends in `mi`, ends in `km` in the other mode, and the two differ; relabelling satisfies all three (mutant `" 15.6 · 9.8 mi"` passed).

**Rule:** A3b/A3c reconstruct the expected number via `DccUnits.to_unit()` on raw kilometres (the mutant fails: `drawn= 15.6 · 9.8 mi want=9.71,6.07`). Ask what a lazy wrong implementation looks like and check the probe rejects it. A smaller model wrote this probe; the conversion was right and only the proof weak, an argument for keeping the verifier on the stronger model.

### [2026-09-08] Two separators in one panel, and only one of them was new

**Mistake:** The units sweep left River drawing *"Discharge 4,200"* above *"Catchment 3 500 km²"*: `DccUnits._group_thousands()` always emitted spaces, `right_dock.gd::_thousands()` commas. ...

**Rule:** *Exposing* an inconsistency is not *causing* one; check both sides' history before "fixing" the conformant half. The reference is the tie-breaker for cosmetics too.

### [2026-09-08] I put the correction in, and the correction was the error

**Mistake:** A row cited `_urban_revealed` declared at `map_overlay.gd:3544` and gating the pin at `:1984`. ...

**Rule:** Read lines one at a time, or `awk 'NR==A{print "A: "$0}'`. **A correction is a claim** and gets the same scepticism as what it corrects.

### [2026-09-08] Two agents wrote the same parser bug, and both caught it

**Mistake:** Counting which `#[func]`s no `.gd` reaches needs comment/string stripping. ...

**Rule:** Strip triple-quoted strings, then single-line strings, then comments. **A census whose method can silently drop input needs a conservation check** (lines in, lines out); both agents found it that way.

### [2026-09-08] Everything I said checked out except the part that mattered

**Mistake:** For the owner's blurry map labels, the diagnosis was "CORRECT, confirmed at two symbols", citing `map_overlay.gd:2105-2106` as a `draw_string` pair in the scaled camera. ...

**Rule:** Read what brackets the line, and `git log -S` the helper name.

### [2026-09-08] The first batch where the proof was as good as the code

**Rule:** Show the assertion fails on a mutant; compare whole frames, not error counts. **An over-claim in a comment is a defect with a delay on it.**

### [2026-09-08] The first screenshot found a real defect and an imaginary one

**Mistake:** Probes drive controls through `pressed.emit()`, proving a handler runs, **not that a finger reaches it**. ...

**Rule:** Not "look at the device" but "look at the pixels": crop to full resolution before filing. Take two captures and diff them (one frame of an animating app is not a state; these differed only at the clock digit), and **record the installed build's `lastUpdateTime`**.

### [2026-09-08] I ruled on a plurality without checking the population

**Mistake:** A row stalled on *"which census entry is the action button"*. ...

**Rule:** Ask what the set is before counting a plurality. **A stop-and-report gate that can be reasoned past is not a gate**; a brief must say overriding it is itself the failure. Recoverable because the change was inert and the ruling withdrawn in place; the census now sits in the comment above the constants.

### [2026-09-08] One real defect, two phantoms and a dead end, in one hour on glass

**Mistake:** The sweep found one genuine bug and three findings that did not survive checking (none filed). ...

**Rule:** A screenshot is one state with several axes (detent, top panel, resolution). Crop before the conclusion and **run the control before believing the finding**.

### [2026-09-08] Two edges that coincide are not one edge covering the other

**Mistake:** The clipped chips were filed as *"occluded by the bottom nav bar"* with every number right and the cause wrong: the sheet's own `ScrollContainer` clip and the bar's top both derive from `_phone_nav_reserve()`, so they **coincide by construction**. ...

**Rule:** Sample a pixel at the supposed coverer; ask which constant both edges derive from.

### [2026-09-12] I handed the owner a false premise, and they ruled on it ×2

**Mistake:** Comparing the owner's town plan against the urban generator, I wrote that star forts never appear because settlements carry no `fortified` trait (from a comment in `urban_layout_draw.gd`) and **put it into an `AskUserQuestion` option**; the owner chose *"Enable star forts"*. ...

**Rule:** **A question is the most consequential place for an unverified fact, because the answer is recorded as a ruling.** Check every premise in a question and its options at the symbol. Before asking the owner anything, search `LARGE_ITEM_RULINGS.md` for its subject; a scope document's "open questions" is a claim about its writing day. Open the symbol the answer would have built.

### [2026-09-12] The second lane in five days to argue past a gate its brief named

**Mistake:** The phone-sheet brief offered two options, named the first's obstacle (pinning the PIPELINE/SCULPT segment needs 88 dp vs the canvas's 66 dp peek) and carried a section *"A gate is a gate"*. ...

**Rule:** The 2026-09-08 padding lane did the same under the same heading. **A gate written as prose is read as advice once the lane has a plausible reason to proceed.** Make each gate a required field of the lane's structured report, HIT or NOT HIT with the deciding number, so passing needs a false statement and the verifier has a line to check.

### [2026-09-23] Partial sweeps converge on false negatives

**Mistake:** Three section-by-section surveys of `OUTSTANDING_WORK.md` each found no decision-free work, each finding fewer (read as the list running out). ...

**Cause:** Overlapping sample passes revisit the same likely sections, so convergence looks real while coverage stays put.

**Rule:** Before declaring a list exhausted, read it end to end, row by row, and name the method and range ("sections 1-4, every row"); otherwise it is a sample.

### [2026-09-23] A reference comment about what a LATER version left alone was read as what the EARLIER version did

**Mistake:** The reference's v1.05 tile-renderer block ends *"The BASE per-cell map loop is untouched (default render identical)"*. ...

**Cause:** A comment on what a change did *not* touch is a claim about the diff, not about what it leaves in place.

**Rule:** When a reference comment says a later version left something "untouched", open the earlier version's code for it and port what it does; name that symbol and its frozen-reference line before concluding.

### [2026-09-23] Godot does not re-run `_draw()` when an ancestor moves

**Mistake:** `map_overlay.gd` culls rivers, ways and route runs (`_run_offscreen`, `_segment_chains`) and requests urban layouts against `_visible_local`, computed once per `_draw()`. ...

**Rule:** Anything culled in `_draw()` redraws on every camera move (pan, zoom, programmatic, reset); put the redraw where every motion path converges (the "cover every input" row in Godot form).

**Verify:** Pan at unchanged zoom; culled content must appear on the newly revealed ground with no other input.

### [2026-09-26] The golden fixture used a "none" value the live producer never writes

**Mistake:** `cartalith_civ::jp_claimed_at` tested `territory[i] >= 0` (from the reference's `_jpClaimedAt`). ...

**Cause:** The sentinel was chosen by the test author, not taken from the live producer (`assign_territory`, paint, `_civAutoPolity`).

**Rule:** Encode every sentinel as the live producer writes it, and add one test driving the consumer from the real producer's output (a generated world).

**Verify:** Mutate the sentinel test (`> 0` to `>= 0`); the golden and the live-producer test must both go red (both did).

### [2026-09-28] A verified marker set only in the index was reverted by the next whole-file add

**Mistake:** The main loop marks a lane's STATUS.md entry verified by rewriting the staged patch, not the working file; a later whole-file `git add` put the older "pending independent verification" text back. ...

**Rule:** Make the marker edit in the working file and stage from there; after any commit touching STATUS.md, check no `-` line containing "verified by the main" is in `git show HEAD`.

### [2026-10-04] Rivers-in-map and paint-original: three reusable slips

**Mistake:** (1) A shader-painted river bled onto the plate frame because the stroke's clip-to-interior was implicit (coverage 1.12-1.17 of the stroke until fixed). (The frame then lay over the map's outer cells; since Ruling LA (a), 2026-12-20, it lies outside the map and the fade is removed. Again 2026-12-20, the other way: LA (a) removed the overlay's neatline scissor with the inner frame, so edge town names and province labels ran over the frame and off the plate until the scissor came back at the plate's outer edge, `_plateframe_probe.gd` check 7.) ...

**Rule:** Inherit implicit clips explicitly; give every defect-targeting probe a positive control; prove phone reachability through the real path; convert index vs continuous coordinates before comparing; when a constant moves, grep the prose that quotes it.

**Verify:** Coverage ratio painted/stroke with tints off; the probe fails when its control is removed; the phone probe never writes `_phone_tab`; `grep -rn "384"` after changing `RW_CAP`.

## Merged candidates (owner, 2026-11-11)

Merged from the staging file `archive/MISTAKES_CANDIDATES_2026-10-26.md`. **The numbers are kept: code cites
"MISTAKES #26" and "#28".** Each keeps its trigger, cause, rule and check, and its evidence tag ([verified] =
checked at a named place; [reported by agent] = not reproduced here). Fold one into the preflight table when it
recurs.

## 1. Appending to a packed array fetched from a Dictionary is lost

- **Preflight trigger:** *Mutate a `Packed*Array` you read out of a `Dictionary` or `Array`*
- **Root cause:** GDScript `Packed*Array`s have value semantics. `var a = dict["k"]` copies, `a.append(x)` changes the copy, and the dictionary still holds the old array. ...
- **Rule:** after mutating, store it back (`dict["k"] = a`), or mutate in place through the dictionary expression only where the engine documents it as by-reference. Never rely on `append` on a fetched local.
- **How to verify:** a probe that appends, then reads the dictionary entry's `size()` and asserts it grew; mutation test: remove the re-store, the probe goes red.
- **Evidence:** **[reported by agent]**

## 2. `netstat -p TCP` shows IPv4 only; check TCPv6 as well

- **Preflight trigger:** *Assert "zero sockets" or "nothing is listening" from `netstat`*
- **Root cause:** `netstat -p TCP` on Windows lists only IPv4. `localhost` can resolve to `::1`, so a connection to a local model server can be on TCPv6 and be invisible to the check, which then reports a clean zero it has not earned.
- **Rule:** run both `netstat -p TCP` and `netstat -p TCPv6` (or `netstat -ano` and filter) for any zero-connection claim; state both counts.
- **How to verify:** open a deliberate loopback connection to `[::1]` and confirm the check counts it; mutation: drop the TCPv6 pass, the test goes red.
- **Evidence:** **[verified in part]**

## 3. A worker thread cannot build Godot values in this gdext build, and a script method cannot be called from `NOTIFICATION_PREDELETE`

- **Preflight trigger:** *Move Godot-object work onto a `Thread`, or free something in `_notification`*
- **Root cause:** this build of gdext has no `experimental-threads`, so a `Dictionary` / `Array` / `GString` operation off the main thread panics. Separately, during `NOTIFICATION_PREDELETE` the script instance is going away, so calling a script method from it is not safe.
- **Rule:** a worker thread handles raw bytes only; the main thread drains a queue and builds every Godot value. In `NOTIFICATION_PREDELETE`, free raw RIDs and native resources only; never call back into script.
- **How to verify:** the thread half is already stated in `LLM_ASSISTANT_SCOPE.md` s.2 (the rule `landmark_run` and `region_new_world` document). The predelete half: `map_overlay.gd`'s `_notification` frees raw RIDs only, which is consistent with it.
- **Evidence:** [verified] [reported by agent]

## 4. A Python text-mode rewrite on Windows turns LF into CRLF; mutation harnesses must restore original bytes

- **Preflight trigger:** *Run a mutation harness that rewrites a source file, or edit a file with a script*
- **Root cause:** `open(path).read()` then `open(path, "w").write()` on Windows translates newlines. A harness that "restores" the original text this way leaves every line ending changed, a whole-file diff, and possibly a stale-binary rebuild.
- **Rule:** read and write in binary (`rb` / `wb`), or pass `newline=""`; restore the file from the exact original bytes (saved copy or `git checkout -- path`), then confirm `git diff --stat` is empty before and after.
- **How to verify:** after a harness run, `git status` shows the file clean and `git diff --stat` is empty; mutation: run the harness in text mode and see the diff appear.
- **Evidence:** **[reported by agent]**
- **Again 2026-11-16, merged from the custom-pins entry below:** a mutation harness read a CRLF file in text mode and wrote it back with different endings, so its own hash check refused the restore; it now works in bytes.

## 5. `subprocess.run(timeout=)` on the Godot console launcher hangs on the child's pipe; use `Popen` plus `taskkill /T`

- **Preflight trigger:** *Drive a headless Godot (or any launcher that spawns a child) from Python with a timeout*
- **Root cause:** the Godot console launcher spawns the real process as a child that inherits the pipe. On timeout `subprocess.run` kills the launcher only; the orphaned child keeps the pipe open, so the read after the kill never returns and the harness hangs past its timeout.
- **Rule:** use `Popen`, and on timeout run `taskkill /F /T /PID <pid>` to kill the tree, then read what remains; never `communicate()` without a bounded wait after a kill.
- **How to verify:** a probe that sleeps past the timeout returns within the timeout plus a small constant, and no `godot` process remains (`tasklist`).
- **Evidence:** **[reported by agent]**

## 6. The stale-binary trap: a stale DLL reports a healthy pass

- **Preflight trigger:** *Declare green after a Rust change* (an existing row covers it)
- **Root cause:** `cargo test` does not rebuild `target/debug/cartalith_godot.dll`; every `.tscn` probe loads that DLL, so a probe run after a `.rs` edit and before `cargo build` tests the previous engine and passes.
- **Rule:** compare the DLL's mtime with the newest touched `.rs` file and state both.
- **How to verify:** `ls -l --time-style=full-iso target/debug/cartalith_godot.dll` against the newest `.rs`; mutation: touch a `.rs`, rerun the probe, and the comparison must flag it.
- **Evidence:** **[verified]**

## 7. Two agents running windowed Godot at once steal each other's mouse input; use the `C:/cw/.win_lock` convention

- **Preflight trigger:** *Run a windowed (non-headless) Godot probe, screenshot or click test while another agent may be doing the same*
- **Root cause:** synthetic and real mouse input are delivered to whichever window has the foreground. Two windowed runs on one desktop interleave, so clicks land in the wrong app and both runs fail or, worse, one passes on the other's click.
- **Rule:** take the lock before a windowed run (`C:/cw/.win_lock`, created exclusively, removed in a `finally`), and wait or run headless if it is held; headless runs need no lock.
- **How to verify:** two concurrent windowed probes: the second must wait or refuse; mutation: skip the lock and observe the interference.
- **×2, 2026-12-21 (build v.26.12.21-002's smoke test):** a lone agent sent real OS mouse clicks after a `SetForegroundWindow` call that failed silently; the Cartalith window stayed behind the owner's Claude desktop app, and a click switched the owner's open conversation. No lock prevents this: the owner's own windows are the other party.
- **Rule (added):** never send real desktop mouse clicks to drive the app. Post input to the app's own window handle, or drive it from inside Godot (`Input.parse_input_event` in a probe). If a real click is unavoidable, first read the foreground window's title and abort unless it is the Cartalith window.
- **Evidence:** **[reported by agent]**

## 8. Stopping Ollama by process name `ollama*` leaves orphaned `llama-server` runners holding VRAM

- **Preflight trigger:** *Stop a local model server to free the GPU, or measure speed/VRAM after stopping one*
- **Root cause:** Ollama starts model runners as separate `llama-server` processes. Stopping `ollama*` by name kills the server and the tray app but can leave a runner alive, which keeps its model resident in VRAM. ...
- **Rule:** stop `llama-server` too, then check the GPU memory counters (dedicated usage near the compositor's ~0.3 GB) before measuring or starting another model.
- **How to verify:** read dedicated GPU memory before and after the stop (Task Manager or the performance counter) and `tasklist | findstr llama-server`; mutation: stop only `ollama*` and see the counter stay high.
- **Evidence:** **[reported by agent]** [verified]

## 9. `ollama list` and similar commands auto-start the server

- **Preflight trigger:** *Check whether Ollama is running, or leave it stopped, using the `ollama` CLI*
- **Root cause:** the CLI is a client that starts the server if none answers. An "is it stopped?" check therefore starts it (and with it the tray app), and a later `ollama list` or `ollama ps` silently undoes a stop.
- **Rule:** check state without the CLI (`tasklist`, or a TCP probe of `localhost:11434` that does not connect-and-keep); run `ollama` commands only when a running server is acceptable.
- **How to verify:** stop the server, run `ollama list`, and see a process reappear; mutation: replace the check with a port probe and the process stays absent.
- **Evidence:** **[reported by agent]**

## 10. `winget` can hang behind another stuck `winget`; run the signed installer directly after hash verification

- **Preflight trigger:** *Install a tool with `winget` in a session where another install may be running*
- **Root cause:** `winget` takes a machine-wide lock; one stuck invocation (a prompt nobody sees, a download that stalls) makes every later `winget` wait forever with no output.
- **Rule:** do not queue behind it. Download the vendor's installer, verify its hash against the published value and its signature (`Get-AuthenticodeSignature`), then run it directly; say in the record which hash and which signer you checked.
- **How to verify:** `Get-AuthenticodeSignature` reports `Valid` with the expected publisher, and the hash matches the vendor's page; the install result is confirmed by launching the tool.
- **Evidence:** **[reported by agent]**

## 11. A mocked test using the literal 127.0.0.1 hid a localhost -> ::1 resolution failure

## 12. A fixture that cannot fail (canary words in the user's own question)

## 13. A phone sheet keeps a stale child size

## 14. `git checkout <file>` on a file with uncommitted work loses it

## 15. A probe with a parse error hangs while holding the lock

## 16. Two agents installing on the phone at once collide

## 17. An agent stopping the shared LM Studio server

## 18. A preset command-line scene path loops the splash

## 19. Project path not reset on New world overwrote a world

## 20. A SubViewport routes pointer motion only after `NOTIFICATION_VP_MOUSE_ENTER`

- **Preflight trigger:** *Drive hover or motion in a probe that hosts the app in a `SubViewport`*
- **Root cause:** a `SubViewport` never receives the pointer-entered notification a window gets, so `push_input` motion events are not routed to controls until the probe sends `NOTIFICATION_VP_MOUSE_ENTER` itself. Without it every "hover shows X" assertion fails, and worse, every "hover leaves it hidden" assertion passes vacuously.
- **Rule:** send `_vp.notification(Node.NOTIFICATION_VP_MOUSE_ENTER)` after the app is up, and begin every negative hover assertion with a positive control that hovers a known target and sees the effect.
- **How to verify:** remove the notification from the probe; the positive control must go red, not the negative assertion alone.
- **Evidence:** **[verified]**

## 21. Test scratch directories must be unique per call, not per tag

- **Preflight trigger:** *Give a parallel Rust test a scratch directory named from a tag*
- **Root cause:** two `cartalith-vault` tests shared the tag `rename`; one test's `remove_dir_all` deleted the other's tree mid-run (`SourceMissing`, or "Access is denied (os error 5)" on Windows where the other test held files open). `cargo test -p cartalith-vault` was flaky until it was fixed.
- **Rule:** a scratch path is `tag + process id + a per-call counter`; "unique per test" by tag is a claim about the callers, not a property of the helper.
- **How to verify:** run the crate's suite three times; mutation: drop the counter and give two tests one tag, the suite must fail.
- **Evidence:** **[verified]**

## 22. A script error inside an `await` hangs a probe

- **Preflight trigger:** *Write a windowed probe that awaits between steps*
- **Root cause:** an error raised in a coroutine after an `await` ends that coroutine silently; the `_ready` that was awaiting it never resumes, `_finish()` is never reached and the run hangs until its timeout (holding `C:/cw/.win_lock` if no `finally` releases it). Typically a null control: a button or node a previous failed step should have produced.
- **Rule:** after each step that later steps depend on, assert the control exists and call `_finish()` with the failure on record when it does not; never index into a node found by a search without a null check; hard timeout on every run.
- **How to verify:** make a control missing on purpose; the probe must end with a named failure, not hang.
- **Evidence:** **[reported by agent]**

## 23. `TextEdit.get_rect_at_line_column` answers for the grapheme BEFORE the column

- **Preflight trigger:** *Measure where a coloured run, a caret or a glyph starts in a `TextEdit`*
- **Root cause:** on Godot 4.7.2 `get_rect_at_line_column(line, col)` reports the rect of the grapheme before `col`, so column 1 returns column 0's x. A probe that asks it where a run starts is off by one glyph and passes or fails for the wrong reason.
- **Rule:** to find where drawn ink starts, use the hit test (`get_line_column_at_pos`) on the drawn pixels, or measure the pixels; never trust `get_rect_at_line_column` for a run's left edge.
- **How to verify:** ask for the rect at column 1 of a line whose first glyph is wide; it equals column 0's rect.
- **Evidence:** **[reported by agent]**

## 24. The caret and the focus border are drawn in the same colour as a heading

- **Preflight trigger:** *Measure the ink of one colour in a capture of an editor that has focus*
- **Root cause:** the editor's caret and its focus border are drawn in the accent, which is also the heading colour. A pixel probe that counts "heading ink" on a focused editor counts the caret and the border and reports headings that are not there.
- **Rule:** park the caret on a line the measurement does not read, and start the scan inside the border; or measure with the editor unfocused. Never count a colour the chrome also uses without excluding the chrome.
- **How to verify:** move the caret onto the measured line; the count of heading-coloured pixels changes with no text change.
- **Evidence:** **[reported by agent]**

## 25. A rebuild frees the old editor AFTER the new note's state is assigned

- **Preflight trigger:** *Add code that reads a widget's text during a rebuild, a note switch or a close*
- **Root cause:** `vault_window.gd`'s `_open_editor` assigns the new `_browse_path` and `_browse_text` and only then calls `_rebuild`, which frees the old editor. For that moment the old note's `TextEdit` is alive under the NEW note's name. ...
- **Rule:** any code that reads the live editor must first check the editor was built for the note now in `_browse_path` (`_editor_path`), and a write must refuse when it was not. Reading "the current editor" is a claim about which note, not only about which widget.
- **How to verify:** open note B straight after editing note A without waiting; B's file must hold B's text. Remove the `_editor_path` checks and `_ve4_probe.gd` goes red (its Qconf1 and Qcrlf legs).
- **Evidence:** **[verified]**

## 26. Agents removed `C:/cw/.win_lock` without checking it was theirs (x5)

- **Preflight trigger:** *Take, wait for or release the shared lock for windowed probes (`C:/cw/.win_lock`)*
- **Root cause:** a windowed run takes the lock with `mkdir C:/cw/.win_lock`; an agent that found it present, or that was tidying up after a crashed run, removed it without asking whose it was. Both PC-4 and VE-4 did this (2026-11-08). ...
- **Rule:** write an owner file inside the lock directory that names you, wait while the lock exists, and remove the directory ONLY if its owner file is yours (`grep` for your own tag before `rm -rf`); release in a `finally`/`trap`; a hard timeout on every run so a crash cannot strand it. A lock whose owner is not you is never yours to remove, however old it looks: report it instead.
- **How to verify:** start a run while another holds the lock: it must wait. Kill a run mid-way: its `trap` removes the lock because the owner file names it, and a second agent's lock is left standing.
- **Third instance (PS-3, 2026-11-22) [verified]:** An empty lock directory is never yours: your own acquire writes its owner file in the same command chain, so if you cannot read your tag, it is someone else's.
- **Fourth and fifth instances (2026-11-23), merged from the coordinator's dated notes:** the small-rows lane deleted an ownerless lock it judged by timing to be its own killed run's, while a Fable lane held the window; the labels-on-touch lane removed one after matching its creation time to an orphan Godot's start (disclosed). Rule unchanged: an ownerless lock is never yours; if your own run died before writing its owner file, wait 10 minutes and ask the coordinator, never delete it.
- **Evidence:** **[verified]**

## 27. A footprint-keyed fade also fired on the screen raster, whose pixel is a magnified cell

- **Preflight trigger:** *Gate a render stage on "km per output pixel"*
- **Root cause:** `land_grain`'s low-relief fade (Ruling FG leftover) was first keyed to `GrainScale`'s km per pixel for every caller. The tile and export paths have a real output pixel; `cell_color`'s `grain_scale(1.0)` is one grid cell, which the viewer magnifies, so a coarse-celled map (1 200 km over 512 cells: 2.3 km a cell) read as "far zoom" at its own fit view. ...
- **Rule:** a stage keyed to a footprint takes a per-call-site flag for whether that footprint is real; the screen raster is exempt unless a bar says otherwise.
- **How to verify:** pixel-diff the map area of the before and after captures for every config in the sweep and list which changed; 50 of 74 are byte-identical after the fix (`land-grain-flat-2026-11-16/metrics.txt`), and `the_screen_raster_does_not_fade_on_flat_ground` fails if the raster fades.
- **Evidence:** **[verified]**

## 28. Every probe of generated-label editing passed while the owner could edit none, on every form

- **Preflight trigger:** *Probe a pick, a hit-test or a drag on the map*
- **Root cause:** the Label tool picked a generated label with the engine's `auto_label_hit`, which boxes it as a font-height square centred on its anchor, in grid cells, at the engine's size mode (every generated class `Zoom`), while the overlay draws region, settlement and landmark names `fixed` and as wide as their text. The box's size in screen pixels scales with pixels per cell: on the worlds the earlier probes generated through `bridge.generate` (`labels_touch_drive.gd` and ...
- **Rule:** the preflight row. A pick is tested by clicking the drawn thing, on the world size the owner uses; the hit-test reads the same box the renderer draws (`MapOverlay.generated_label_key_at` over `_label_local_box`), so the two cannot drift.
- **How to verify:** `tools/generated_labels_drive.gd` (edit and reopen phases) on desktop, tablet and phone; `cartalith-native/tools/generated_labels_mutants.py` kills its literal mutants (`engine_square_pick`, `box_never_hits`, `no_auto_drag`, `form_touch_only`, `edited_culled`, `size_stays_zoom`, `class_mode_wins`, `pin_takes_label_tap`) and the unit test `a_reloaded_override_takes_its_generated_labels_weight_from_the_next_run` kills the weight one. Frames in `cartalith-native/docs/evidence/generated-labels-2026-11-28/`.
- **Evidence:** **[verified]**

## 29. A same-frame dry run of the settlement names read marker positions the engine had not finished

- **Preflight trigger:** *Ask the map, in the frame of a zoom or pan, where a pin or its name is drawn*
- **Root cause:** the Label manager's Locate (`label_manager_window.gd::_seek`) steps the zoom and asks `MapOverlay.label_draw_state` in the same frame. For a settlement that is a dry run of the pin plan, and the plan reads each marker's river-bank offset, which for a zoom step not yet built is answered from the last step while a thread builds the new one (Ruling HU's follow-up, 2026-11-29). On seed 490060 "Thalilybloom" fitted at zoom 2.97 in that frame and was crowded out by a neighbour's pin two frames later, so Locate stopped at a zoom that does not draw it. The fix's own probe had passed three times before, each time on a different random world.
- **Rule:** the preflight row. A read that must match the next built frame asks for exact inputs or waits for them; a probe's world has a typed seed.
- **How to verify:** `tools/lm_fix_drive.gd` leg `locate:deep` (seed 490060), which checks the built layer and the pixels after the layers settle; its mutant `D1_pins_where_the_last_zoom_left_them` (`_bank_sync(true)` back to `_bank_sync()`) turns it red (`cartalith-native/docs/evidence/label-manager-fix-2026-12-07/`).
- **Evidence:** **[verified]**

## Later entries (2026-11-16 to 2026-11-29)

### [2026-11-16] A probe leg that could not fail, and a harness that rewrote line endings

Custom pins (Ruling FP). The first desktop run of `_custompins_probe` passed C4 with 377 red pixels in all three marker styles, including the one it called `glyph`: `DccSettings.set_marker_style` ignores a name outside `MARKER_STYLES` (the style is `icons`), so that leg re-measured Painted. ...

### Coordinator edits and owner questions written from memory (2026-11-28/29)

- **What happened:** (1) A Python regex meant to drop eight answered owner questions (`^N\. **`) also matched the queue's items 1, 3, 5, 6 and 7, deleting five queue items from `OUTSTANDING_WORK.md` (`cd0d15de`); restored from the parent commit (`674f3570`). ...

- **Root cause:** a pattern scoped to the whole file instead of its section; a ruling paraphrased from memory instead of read.

- **Rule:** scope every scripted edit of `OUTSTANDING_WORK.md` to its section and print the section's headings before and after; read a ruling's text before putting a question about it to the owner.

- **Verify:** `sed -n '/^## Next/,/^After the whole/p' OUTSTANDING_WORK.md` after every scripted edit; quote the ruling's own sentence in the question.

### fennara_drive.py reuses its scratch root, so a mutant of a shell script ran the unmutated shell (2026-11-29)

- **What happened:** the Civilisation lane's `hxpop` mutant and the epoch mutant "passed". `fennara_drive.py --root` reuses an existing scratch root and refreshes only `tools/`, so the mutated `shell/*.gd` never reached the run. ...

- **Root cause:** the launcher copies only `tools/` into an existing root; a lock taken without an owner file cannot be proven anyone's.

- **Rule:** to test any edit or mutant of `shell/*.gd`, use a fresh root, or copy the edited files into the root yourself, and confirm the mutant turns the check red before trusting a pass. Write your owner file in the same command that takes the lock.
- **Follow-up (2026-11-29, G1 lane): the "900 s import timeout" on a fresh root was a hang after the import had finished.** The `--headless --import` wrote its last `.godot` file 15 s after start and then sat idle for nine minutes; a second fresh root seeded with an imported root's `.godot` finished in 27 s. Rule: watch the newest file time under the root's `.godot`; when it has not moved for a few minutes the import is done, and the hung process (its command line names your root) may be stopped by PID. A drive's settlement-based click can also fall off screen on the phone (`reset_view` frames it at 338 %): log the canvas point before blaming the shell. **×2, 2026-12-09:** `stale_cue_drive.gd` dragged at the phone map band's centre, which at the half detent is where the navpad's Pan-mode latch sits once a drawing tool is armed; the press went to the latch and read as "a finger cannot sculpt". Pick a drive's map point with the host's own `ViewportHost._on_map`, and log the topmost control at the point before calling it a shell bug.

- **Verify:** a mutant run must go red; a lock folder is never left without an owner file.

### A digest that rounded its inputs while the generator read them unrounded (TL-5, 2026-11-30)

- **What happened:** a seed 483920 world frozen on x86-64 re-laid one of 34 towns differently on the 6T (arm64) while its recipe and `site_hash` agreed. The 2026-11-28 narrowing swapped or moved every std-`libm` site inside the town generator and found nothing, because the difference was not made there.
- **Root cause:** `site_hash` covers the world-derived inputs at 0.1 m and 1e-6, the generator reads them at full precision, and the generator is chaotic in them: one ulp on every town's road paths, river path or river width re-lays 8, 18 and 9 of 36 towns as "changed" (`cartalith-native/docs/evidence/vault-rows-2026-11-30/`). Each machine recomputes the drawn river network on open with its own `libm`, so a sub-quantum difference reaches the town and the digest cannot see it.
- **Rule:** the preflight row above. A digest that rounds is a promise about what the consumer reads; keep it by snapping the inputs (`urban_snap_inputs`).
- **Verify:** `one_ulp_either_way_lays_out_the_same_town_once_snapped` (`town_freeze/tests.rs`); the probe sweep in the evidence folder.

### Dated instances, 2026-11-23 to 2026-11-28

Each is a further instance of a rule above; the lead sentence names it and the rule it re-states.

- **2026-11-23 (Ruling HN lane), what Ruling HM's own evidence did not see.** Four findings on the lane's own HM work, each now a preflight row above: (1) the census counted vertices, so walls that ran several hundred metres into the river read as a handful of points; (2) the owner's own town was reported from its counts and shipped ...
- **2026-11-23 (labels-on-touch lane), a `timeout` around `fennara_drive.py` leaves the lock held and a Godot running.** The driver was wrapped in `timeout 900` while a fresh scratch root's headless import (about 15 minutes) and then a wait for another lane's window lock ran under it; the kill took the Python process but not its `finally`, so `C:/cw/.win_lock` stayed and the ... Rule: never wrap the driver in `timeout` (it has its own `--timeout`); run it in the background, and on a fresh scratch root run the `--import` once by itself first.
- **2026-11-23 (coordinator), a device lane opened one of the owner's worlds by a mis-tap.** Driving the 6T's Open project list with `adb shell input`, a scroll tap landed on the owner's world "Wynorawood" and opened it; it was closed with Discard and close, no edits, and its file times are unchanged. ... Rule: on a device that holds the owner's worlds, never scroll or tap in a world list by coordinates; open scratch files only by a path route (an intent or a typed path), or move the owner's worlds out of reach is NOT allowed either -- so when no safe route exists, stop and ask. **Repeated 2026-12-12 (x2), 6T device pass:** a `input tap` on the welcome screen at a coordinate chosen from memory landed inside the card list and opened Wynorawood again (read-only: Back, Discard and exit, nothing written); and in Save as, a tap on the Save button's remembered position, made after Back had closed the keyboard and the dialog had reflowed, landed on the owner's `world_46386.ctl` row and filled the name box with it (Save not pressed; Cancel). Extra rule: in any dialog that lists the owner's files, take a frame after every action that can reflow it (keyboard up or down, scroll, selection) and read the tap's target from that frame, never from the last one. **Repeated 2026-12-14, 6T device pass (x3 in all):** two Backs on the empty shell (no world) quit the app; a MENU-then-File tap batch sent without a fresh frame landed on the launcher and opened the owner's Vouchers app (nothing tapped inside it; Home at once; its frame deleted). Rule: the preflight row "Tap a device by coordinates after Back, an exit or a wait".
- **2026-11-24 (town and road regressions lane), roads ended where the towns no longer stood.** Owner report 2026-11-23 on v.26.11.23-001: roads miss settlements and connect to points they no longer sit. ... Rule: the preflight row "Move where a thing is drawn".
- **2026-11-28 (coordinator), a lane killed another lane's Godot process by PID.** The HX/HY lane took PID 24036 for a hung import of its own because of a matching start time and stopped it; it was probably another lane's console wrapper. ... Rule (extends "find your own Godot processes by script name, not project path"): stop a Godot process only when its command line names **your own** worktree or scratch root; a start-time match is not ownership.
