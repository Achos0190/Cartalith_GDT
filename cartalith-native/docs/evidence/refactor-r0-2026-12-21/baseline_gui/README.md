# R0 lane P: GUI-probe and `lod_worker` tile-synthesis baselines (pre-refactor tree)

Recorded 2026-12-21 on **main `926d06b9`** (worktree `C:/cw/r0`, detached, `git status` clean before and after; nothing tracked
changed, nothing committed). Every later refactor step compares against this folder. Devices were not touched (no adb).
Nothing here is committed or staged; frames total about 91 MB.

## Build and project used

| item | value |
|---|---|
| debug DLL | `C:/cw/r0-target/debug/cartalith_godot.dll`, built by `cargo build -p cartalith-godot` from `C:/cw/r0` (mtime 2026-12-21 13:20; newest `.rs` in the tree 12:29), sha256 `0c83cf6ea3831c9f63571506f4d2ba723d30d76e89c8e13721f87e4f3b3d9ba6` |
| how the project loads it | `cartalith.gdextension` says `windows.debug.x86_64 = res://../target/debug/cartalith_godot.dll`; the project copy sits at `C:/cw/r0gui/godot-project`, so that is `C:/cw/r0gui/target/debug/cartalith_godot.dll`, a byte copy (same sha256). Every run log carries `Initialize godot-rust ... runtime v4.8.stable`, and the probes drive the engine, so the extension loaded |
| Godot | `C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe` (v4.8.stable.official.6b1d9928d) |
| project copy | `C:/cw/r0gui/godot-project`: a copy of `C:/cw/r0/cartalith-native/godot-project` with `config/name="Cartalith r0gui baseline"`; the 125 untracked `*.import` files copied from the main tree's `godot-project` (for files that exist in the worktree); then **two `godot --headless --import` passes in the copy** were unavoidable (no `.godot/` exists in a fresh copy; pass 1 logged the FiraSans fontdata load errors, pass 2 logged 0 errors). `project.godot` of the copy was backed up as `C:/cw/r0gui/project.godot.orig`; the copy's `;` comment count was unchanged by the import. The worktree's own `project.godot` was never imported |
| isolation | per run: a fresh `APPDATA`, `LOCALAPPDATA`, `TEMP`, `TMP` and `CARTALITH_CONFIG_PATH` under `C:/cw/r0gui_runs/<run>` (deleted afterwards). `savereopen` writes `user://` zips, which are inside that scratch; the vault probes use TEMP, also scratch. No owner path was read or written; no probe was asked to press Save in the real shell |
| window lock | `C:/cw/.win_lock` taken by `mkdir` plus an owner file per windowed run, released only when the owner file was ours; absent at the end (checked) |
| parse check | all 17 probe scripts and `shell/app.gd` parse-checked headless first (0 `Parse Error`) |
| input | probes only; no real OS click was sent (MISTAKES #7). One run was killed by me (see `newworld_sync`), by `taskkill /T` on my own PID tree |
| mutants | not run (the brief asked for baselines, not for gate proofs) |

## Part 1: `lod_worker` tile-synthesis timing (RECORDED)

Harness: `cartalith-godot/src/lod_tile_bench.rs` (`#[ignore]`d `lod_tile_bench`): two worlds (a 40 075 km wrapped planet and an 800 km region, both
generated through `generate_terrain` on the CPU path), 12 deep-zoom tiles per zoom, `LodSnapshot::render_tile_conformed` as the worker calls it, x4 / x16 / x64, two conform settings, `TILE_REPS=7`.
Run alone (nothing else running), release (`fat` LTO), **3 separate processes**, with this command (test exe built by
`cargo test --release -p cartalith-godot --lib lod_tile_bench --no-run`, `CARGO_TARGET_DIR=C:/cw/r0-target`):

    C:/cw/r0-target/release/deps/cartalith_godot-4e60826c18eb7944.exe lod_tile_bench --ignored --nocapture --test-threads 1   (env TILE_REPS=7 TILE_DIGESTS=<file>)

Each process prints, per world/zoom/conform, the median per-tile time over 7 reps and the spread of the 12 tile medians. The table is the
**median of the three process medians (min..max across the three processes)**, in ms per tile on one thread; the last column is the lowest and
highest single-tile median seen in any process (so it includes the per-tile spread, which is large on the region world: tiles differ in content). Raw: `lod/run_p1..3.log`, `lod/digests_p1..3.txt`, summary `lod/lod_summary.md`.

| world | zoom/conform | per-tile median ms: median of 3 process medians (min..max across processes) | tile-median spread within a process (lowest tile .. highest tile, over 3 procs) |
|---|---|---|---|
| world40k | x4 z5 conform00 | 5.1 (5.1..5.1) | 1.8..5.5 |
| world40k | x4 z5 conformff | 5.5 (5.5..5.5) | 2.2..5.8 |
| world40k | x16 z7 conform00 | 5.5 (5.4..5.5) | 5.0..6.0 |
| world40k | x16 z7 conformff | 6.1 (6.0..6.2) | 5.7..6.6 |
| world40k | x64 z9 conform00 | 5.7 (5.7..5.7) | 5.2..10.8 |
| world40k | x64 z9 conformff | 6.5 (6.5..6.6) | 5.9..11.9 |
| region800 | generate_s | 4.7 (4.6..4.7) | 4.6..4.7 |
| region800 | x4 z5 conform00 | 19.2 (19.2..19.4) | 7.8..20.3 |
| region800 | x4 z5 conformff | 19.8 (19.8..19.9) | 8.2..21.0 |
| region800 | x16 z7 conform00 | 23.6 (23.5..23.7) | 6.3..25.3 |
| region800 | x16 z7 conformff | 24.2 (24.1..24.4) | 6.9..26.1 |
| region800 | x64 z9 conform00 | 6.2 (6.1..6.3) | 6.1..6.6 |
| region800 | x64 z9 conformff | 7.0 (7.0..7.2) | 6.9..7.6 |

Identity: the digest-of-digests is `4a97a55f7595ebf8` in all 3 processes and the three digest files are byte-identical (md5 `4be3820e...`), so the synthesised tile bytes are stable run to run and form the byte-identity gate for later steps.
World generation took 4.1 s (world40k, process 1) and 4.6..4.7 s (region800); the world40k line is not in the table because my parser missed it (it shares a line with the test name), see `lod/run_p*.log`.
Limits (the harness's own): no rivers, valley-shade field or asset pack attached; per-tile timing, not the fill. Device timings are deferred (devices off).
Run-to-run spread across processes is under 3 percent for every median (0.0..0.3 ms), so a later change beyond about 0.5 ms per tile is outside the noise.

## Part 2 step 1 (RECORDED): build, copy, import, lock, isolation

See the table above.

## Part 2 step 2 (RECORDED): the fixed gate set and the smoke set, per form

Forms: desktop `1600x900`; tablet `1280x800` with `--force-touch` (no `--density`, so the legacy aspect rule makes it a tablet, MISTAKES row on forms); phone `393x852 --force-touch` for probes that
size the real window (`--resolution`) and `--vp 1080x2340 --density 2.8125 --force-touch` for probes that size a SubViewport (`--vp`). `declutter`, `townpins`, `ctxphone` use their own header-stated flags (tablet `--vp 1700x1000 --force-touch --density=1.0`, phone `--vp 1080x2340 --force-touch --density 2.625`), because their bars were measured there. `factionhub` rejects `--density`, so its phone is `--force-touch --vp 1080x2340`.
Form was asserted from a probe's own line where it prints one (`factionhub` `form=desktop|tablet|phone`, `civilcensus` `is_phone=true`, `ctxphone` `FORM booted as phone`); for the others the form is the one the flags select, and a sample of frames was opened (declutter tablet and phone, llmpanel phone, viewer, newproj) and shows the expected shell.
`viewerframe` runs in a fixed 1600x1000 SubViewport and takes no form flag, so it has one form (desktop).

Why each probe: `viewerframe` and `declutter` are the two frame gates named in `CODEBASE_REFACTOR_PROPOSAL.md` (Rendered frames row); `newproj` is New world plus generate through real clicks; `newworld_sync` is the New World dialog into the engine and dock; `pc1roster` and `factionhub` are civilisation windows (the latter 575+ checks over every hub tab); `civilcensus` is the CIVIL dock; `savereopen` is save to a scratch path and reopen through the real `EngineBridge` (no frames); `exportdialog` is export; `vault` is the vault (a real folder in scratch TEMP); `llmpanel` is the assistant panel against a loopback mock server (no external network; the probe asserts no connection when disabled); `fgui2_walk` presses every window-opening command and checks overflow (63 to 66 windows).

| probe | role | form | verdict | exit | wall s | frames | its own summary line |
|---|---|---|---|---|---|---|---|
| viewerframe | gate | desktop | **PASS** | 0 | 107 | 5 | RESULT: PASS (0 failed) checks=10 |
| declutter | gate | desktop | **PASS** | 0 | 16 | 5 | PASS lines only (B1..B8, C1..C6, X1..X5), 0 FAIL |
| declutter | gate | tablet | **PASS** | 0 | 16 | 5 | PASS lines only (B1..B8, C1..C6, X1..X5), 0 FAIL |
| declutter | gate | phone | **PASS** | 0 | 19 | 5 | PASS lines only (B1..B8, C1..C6, X1..X5), 0 FAIL |
| newproj | smoke: New world + generate (real clicks) | desktop | **PASS** | 0 | 24 | 2 | [np   17.62s] RESULT PASS |
| newworld_sync | smoke: New world dialog -> engine -> dock | desktop | **HANG** | 1 | 978 | 0 | no RESULT line: hung at case 2 (see below) |
| newworld_sync |  | tablet | **TIMEOUT** | -9 | 300 | 0 | no RESULT line: hung at case 2 (see below) |
| pc1roster | smoke: civilisation (Factions window opens on current faction) | desktop | **PASS** | 0 | 22 | 0 | RESULT: PASS (0 failed, 7 checks) |
| pc1roster |  | tablet | **PASS** | 0 | 22 | 0 | RESULT: PASS (0 failed, 7 checks) |
| factionhub | smoke: civilisation (Faction hub, 575+ checks) | desktop | **FAIL** | 1 | 59 | 28 | FACTIONHUB RESULT FAIL  checks=575 fails=6 |
| factionhub |  | tablet | **FAIL** | 1 | 59 | 28 | FACTIONHUB RESULT FAIL  checks=576 fails=7 |
| factionhub |  | phone | **FAIL** | 1 | 64 | 29 | FACTIONHUB RESULT FAIL  checks=620 fails=8 |
| civilcensus | smoke: CIVIL dock census | desktop | **PASS** | 0 | 10 | 0 | _civilcensus_probe [desktop]: PASS |
| civilcensus |  | phone | **FAIL** | 1 | 12 | 0 | _civilcensus_probe [phone]: 34 FAILURE(S) |
| savereopen | smoke: save to scratch path + reopen (real EngineBridge) | headless | **PASS** | 0 | 1 | 0 | save/reopen probe: PASS |
| exportdialog | smoke: export | desktop | **FAIL** | 1 | 17 | 6 | RESULT: FAIL (5 failed) |
| exportdialog |  | tablet | **FAIL** | 1 | 17 | 6 | RESULT: FAIL (5 failed) |
| exportdialog |  | phone | **FAIL** | 1 | 17 | 6 | RESULT: FAIL (5 failed) |
| vault | smoke: vault | desktop | **FAIL** | 1 | 9 | 0 | VAULT    1 FAILED: panel: the vault window shows the connection |
| llmpanel | smoke: assistant panel against a loopback mock server (no network) | desktop | **PASS** | 0 | 20 | 12 | RESULT: PASS (0 failed) |
| llmpanel |  | tablet | **PASS** | 0 | 20 | 12 | RESULT: PASS (0 failed) |
| llmpanel |  | phone | **PASS** | 0 | 20 | 12 | RESULT: PASS (0 failed) |
| fgui2_walk | smoke: every window-opening command walked, overflow check | desktop | **FAIL** | 1 | 93 | 1 | WALK ---- 1 checks, 1 FAILED ---- |
| fgui2_walk |  | tablet | **FAIL** | 1 | 96 | 2 | WALK ---- 1 checks, 1 FAILED ---- |
| fgui2_walk |  | phone | **PASS** | 0 | 97 | 32 | WALK ---- 1 checks, PASS ---- |
| lmglyph | known red | desktop | **FAIL** | 1 | 17 | 4 | LMGLYPH ---- 1 FAILED ---- |
| ctxphone | known red | phone | **FAIL** | 1 | 56 | 22 |  |
| townpins | known red (phone) / control (desktop) | desktop | **PASS** | 0 | 51 | 8 | 102 PASS lines, 0 FAIL |
| townpins |  | phone | **FAIL** | 1 | 27 | 8 | 2 FAIL (P3 icons, P3 painted: capitals tilt 0.0 not -60) |

`frames` counts PNGs saved under `frames/<probe>/<form>[_tag]/`; per-run detail is `logs/<probe>_<form>[_tag].json` (command line, check lines, `sha256` of each frame) and the full log beside it. `all_results.json` holds every run; `frames_sha256.txt` is `sha256sum` of all 296 frames; `pass_fail_table.md` is the table. Tags `_a/_b/_r` are repeat runs (determinism and flake checks).
The `exportdialog` frame set includes `dlg_<form>.png`, a 5-byte placeholder the probe writes (not an image); ignore it.

### Summary by role

- **Gates that pass on all forms:** `viewerframe` (10 checks), `declutter` desktop/tablet/phone (69 PASS lines each, 0 FAIL).
- **Smoke that passes:** `newproj`, `pc1roster` (desktop, tablet), `civilcensus` desktop, `savereopen`, `llmpanel` on all three forms (about 110 ok lines each), `fgui2_walk` phone (0 issues in 63 windows), `townpins` desktop.

## Part 2 step 3 (RECORDED): reds before the refactor

Run twice where noted (a second run, tag `_r` or `_b`, gave the same failing lines every time: none is a flake). **Expected (named in the brief):**

| probe | form | exact failing line(s) |
|---|---|---|
| `lmglyph` | desktop | `LMGLYPH FAIL  L13 pointing at the landmark's centre picks the landmark` (the only one: `---- 1 FAILED ----`) |
| `ctxphone` | phone | `FAIL  SEL fixture: a label and an icon land on the settlement  got=false want=true`; `FAIL  SEL the stack really is 3+ hits (settlement, label, icon)  got=false want=true`; `FAIL  PC the phone form carries CARTO's icon row (Delete icon...)  got=false want=true` |
| `townpins` | phone | `FAIL P3 icons the two capitals tilt apart by Ruling FA (-60.0, 0.0 deg)`; `FAIL P3 painted the two capitals tilt apart by Ruling FA (-60.0, 0.0 deg)` (run twice, identical; desktop passes) |

**Not in the brief, also red at this commit (so a later step must not be blamed for them).** Each reproduced on a second run except the ones marked once.

| probe | form(s) | what fails |
|---|---|---|
| `newworld_sync` | desktop, tablet (phone not run) | **hangs, no `RESULT` line**: case `classic plates=6` completes with all OK lines, then the log stops at `case classic plates=23` with the process at about 0.2 CPU-seconds per second (not working). Desktop: no log growth for more than 7 minutes, then I killed my own process tree at 978 s (the runner recorded exit 1; I corrected the verdict to HANG in `all_results.json`). Tablet: run bounded to 300 s, TIMEOUT, same stop point. Suspect (unverified, a reading of `_create()`: `dlg.get_ok_button().pressed.emit()` then `await bridge.generation_finished`) a second Create on a dialog that is no longer open never starts a generate. Phone was not run for time |
| `exportdialog` | desktop, tablet, phone (desktop twice) | `RESULT: FAIL (5 failed)`: `decodes at 2048 px wide ((2154, 1642))`; `confirmed: the file is replaced by the export`; `the named look changed the exported pixels`; `decodes at 2048 px wide (0, (2154, 1642))`; `P3 JPEG decodes at 2048 px`. The export reports `margin_px 53` and a 2154 x 1642 PNG against the probe's 2048 literal, so the probe's expectation looks stale against the margin (my reading, not tested) |
| `vault` | desktop (twice) | `VAULT    1 FAILED: panel: the vault window shows the connection` (56 other lines OK) |
| `civilcensus` | phone (twice) | `34 FAILURE(S)`, all one family: `PhoneMenu can open the CIVIL sheet (MORE > Civilization)`, `CIVIL is the active domain`, `the CIVIL dock is on screen`, then every category `[NN] <name> opens  body.visible=true wrap.visible=true visible_in_tree=false`, `... has content records=N visible=0`, plus `PhoneMenu can reach CIVIL > Timeline`. `is_phone=true` was asserted at boot. Desktop leg passes |
| `factionhub` | desktop (6 PROBE-FAIL), tablet (7, twice), phone (8) | in all forms the **FH9 NOGRID** group: `the stripped project reopens`, `the engine's preview says no_claim_grid` (the preview answers `ok:true, changed:true` instead), `no dialog (there are no cells to confirm moving)`, `the label still changes`, `the status line says the borders did not move` (status reads `could not open _factionhub_probe_noterr.zip -- the engine refused the save`), `the hub refreshed: the row left the old owner's sublist`; tablet and phone add `FH9 MOVE a real click on Move (over the exclusive hub) answers the dialog and moves the settlement`; phone adds `R1 PHONE the window keeps exactly one scroller` |
| `fgui2_walk` | desktop (twice), tablet | `WALK FAIL every walked window keeps its controls inside it and clear of each other`: desktop **5 issues in 66 windows**, all in `Stylus tester` (560 x 600 window; `Reset observed span` button at y 711 and four labels at y 595..682 lie outside); tablet **6 issues in 65 windows**: the same plus `GENERATION RULES` (980 x 660, label `Active rules match the d...` at y 989). Phone passes (0 issues in 63 windows) |

## Part 2 step 4 (RECORDED): determinism

Same command, same project copy, same scratch layout, run twice each.

- **`viewerframe` desktop: all 5 frames are byte-identical run to run** (sha256 equal, `viewer_1200_0..4.png`; also frame `1` was opened and looks right). This is the one gate whose frames can be compared by hash.
- **`declutter`**: the two `*_export_*` frames (the offscreen export render, `export_pins` and `export_circles`) are byte-identical on desktop and phone. The three on-screen frames (`*_fit`, `*_circles_fit`, `*_x4`) are **not**: desktop `fit` and `circles_fit` differ in 145 pixels, bounding rows y 884..890 (the status bar: it prints `generated 2.0s`, `last pass ... 2017 ms`, `repaint 245 ms`, which are wall-clock readings), desktop `x4` differs in 34 895 pixels (2.4 percent) mostly in rows y 136..374 of the map area, phone `fit` differs in 127 768 pixels (5.1 percent), phone `x4` 26 083, in the clock at the top (rows y 26..44) and map-area bands (cause not isolated: progressive tile fill or the first-run coach tip are candidates, unverified). Bars B1..C6 passed both times, so the probe's numeric bars are stable; its on-screen frames are not pixel-stable.
- **`townpins` phone**: every frame differs run to run, 2.9 to 36.5 percent of pixels (rows from y 26 to the bottom of the 2340 px window: the clock, plus large map-area bands). Not byte-gateable.
- **`fgui2_walk` desktop**: the one frame (`win_Stylus tester.png`) differs in 75 pixels (a 9 x 11 px box near (1396, 878)); **`exportdialog` desktop**: 4 of 5 shell screenshots differ in 236 to 769 pixels in the status-bar rows (y 706..890), `jpegcrop` is identical; **`factionhub` tablet**: all 28 differ, always 157 to 160 pixels in a 7-row band at y 774..786 (the status line again). The `factionhub` frames are named `factionhub_desktop_*.png` on every form (the probe's naming, not a mixup: `form=tablet` is in the log).
- `newproj.png` caught the generation progress card mid-run ("Placing landmarks", an animated graph), so it is time-dependent by construction.

**Consequence for the frame gate.** Whole-window screenshots are not pixel-identical run to run; the cause that was measured is wall-clock text in the status line and the phone status-bar clock, and the x4 frames have further map-area differences not yet explained. So the gate should be: (1) byte hashes for `viewerframe` frames and the `declutter` `*_export_*` frames (these are renderer output of fixed inputs), (2) for shell screenshots either mask the status-line and status-bar rows or compare with a tolerance plus the probes' own numeric bars, and (3) before relying on an `x4` or `townpins` frame, find what moves it (zoom-settle wait, coach tip, tile fill). Seeds were already fixed in these probes (seed 1200, 512x384), so the non-determinism is not a seed issue.

## Commands (exact)

Runner: `run_probe.py <probe> <form> [--tag T] [--timeout S]` in this folder (copy of the logic: project `C:/cw/r0gui/godot-project`, scratch `C:/cw/r0gui_runs/<run>`, lock `C:/cw/.win_lock`). Batches: `batch1.sh` (stopped at `newworld_sync` desktop, see above), `batch2.sh`, `batch3.sh` (reruns); `batch*.log` are their stdout. Example command lines, as recorded in each `logs/*.json` `cmd` field:

    Godot_v4.8-stable_win64_console.exe --path C:/cw/r0gui/godot-project res://_declutter_probe.tscn -- --vp 1700x1000 --force-touch --density=1.0 --out <frames dir> --tag declutter
    Godot_v4.8-stable_win64_console.exe --path C:/cw/r0gui/godot-project --resolution 393x852 res://_llmpanel_probe.tscn -- --force-touch --shots <frames dir>
    Godot_v4.8-stable_win64_console.exe --path C:/cw/r0gui/godot-project --resolution 1600x900 res://_viewerframe_probe.tscn -- --shots <frames dir> --seed 1200 --grid 512x384 --ids 0,1,2,3,4
    Godot_v4.8-stable_win64_console.exe --headless --path C:/cw/r0gui/godot-project --script res://_savereopen_probe.gd

(`APPDATA`, `LOCALAPPDATA`, `TEMP`, `TMP`, `CARTALITH_CONFIG_PATH` set to the run's scratch; `factionhub` and `ctxphone` take their frame folder from the environment variables `FACTIONHUB_SHOT_DIR` and `CTXPHONE_SHOT_DIR`; `civilcensus` writes `census.tsv`, no PNG.)
Wall times are on this PC with the debug DLL and are single runs, so they are not benchmark figures (see MISTAKES, "Quote a timing"): use them only to spot a probe that suddenly takes a different order of time.

## Leftovers

`C:/cw/r0gui` (project copy, imported) and `C:/cw/r0gui_logs` (import and parse logs) remain for later steps; delete when R0 closes. `C:/cw/r0-target` now also holds a release test build of `cartalith-godot`. `C:/cw/r0` is clean. Probes not run: `_religionpanel`, `_vaultbrowse`, `_exportoptions`, `_newworld_sync` phone, `viewerframe` on tablet/phone windows (form-independent by construction).
