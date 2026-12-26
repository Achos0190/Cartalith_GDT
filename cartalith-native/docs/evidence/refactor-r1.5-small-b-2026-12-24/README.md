# R1.5 small-b: five gaps in tests and probes (2026-12-24)

Branch `r1.5-small-b` (base `602401a29`), worktree `C:/cw/shellc`, build folder `C:/cw/shellc-target`, project copy `C:/cw/sb_run`. No behaviour of the app changed; every
change is a test, a probe or a tool. Nothing pushed. Each item is red once by a literal mutant or by the old fault.

| # | What | Red by | Commit |
|---|---|---|---|
| 1 | `cartalith-civ/tests/no_platform_maths.rs`: a world made with the app's settings calls the platform's maths zero times | `js_sin` made to call `f64::sin` for every argument: **15 495 calls**, `std_maths_ban` stays green (the function is on its list). `ln` inside `river_flow_thresh`: 3 calls, red | 21dc1ebee |
| 2 | `damaged_saves.rs` leaves the fixture's old frozen town out of the projects it writes | the old writer: probe 2 red, new: 14 of 14 | 69e2a1026 |
| 3 | four probe gaps (below) | mutants below | 2d9c920fb |
| 4 | `exit_check.judge` and the pin's editor condition | old judge 3 of 17 wrong, new 0; condition removed: red | 7ca6df684 |
| 5 | `gf0_bars` | see below | this commit |

## 1. The guard that counts
Built from the checker's `plat.rs`, as its own test file so that no other test is hooked: the test binary defines the C library's 38 `<math.h>` functions
(`sin` to `cbrt`, `f32` forms too), each counts and then calls `ucrtbase.dll`'s, so answers do not change. The linker takes the program's name before a library's.
A control inside the test runs first: ten kinds of call must be seen, **or the test fails** (a first version of the control passed vacuously: LLVM deletes a `sin`
whose answer is unused, so the control uses `black_box`). One world, 256 x 164 at 800 km, `params::defaults()`, `generate_terrain`, then the civilisation stages that are
plain public functions (slope, rock, soil, water access). 0.4 s.
**Windows only** (`ucrtbase` by name; elsewhere the file is empty; `dlsym(RTLD_NEXT)` would be the form for Linux and Android, not built). **Not covered:** settlement
sites, roads, sea lanes and town plans are assembled in `cartalith-godot`, a `cdylib` that no test file can link; the text scan alone guards them. Shaders: not covered.

## 2. The damaged-saves probe
`populated_2026-12-21.ctl` is untouched. The writer takes `entities/town_layouts.json` out of the documents before it writes `sound.ctl` (and asserts it was there). The sound
project then has no town drawn by rules 30; the build under test lays every town. Old writer: "a sound project opens with nothing to say" and "saved again it is sound" red, as the checker found.

## 3. Probe gaps (windowed, `C:/cw/sb_run`, scratch APPDATA, window lock)
- `_factioncolour_probe`: a world with `civ.border_friction` 0 (the raster line), Coastline on and off, through `refresh_territory`. Mutants in `viewport_host.gd`: raster not read **red (4 new)**,
  wrong flag always `false` **red (2 new; the first form, which regenerated, did not see it: the toggle repairs the texture)**, flag always `true` **red (2)**. Desktop, tablet, phone: the new section is green.
- `_regenflow_probe`, leg `begun`: a project is opened after a turn and must keep none of the stops. Mutant `s_turn_mark_outlives_the_turn`: **red, both branches** (43 checks, 2 failed); clean: 0 failed.
- `_popout_settings_probe`: the wait for the generation records a wrong window count once and goes on. Old probe, phone: "a world exists (1 polls)" and "place_editor_window opened" red; new: gone.
  **Still red on all three forms, before and after, and not mended:** the OS window count is 2 from the boot on (desktop 10, tablet 2, phone 1 reds).
- `_landmark_probe`: the engine has **10** kinds that read the viewshed, not 7 (`landmark.rs`, its `kinds` test pins the ten by name: Temple and Tomb since Ruling IW, Sacred mountain since 2026-11-12). The probe now names the ten.
  Old: "got=10 want=7"; mutant (one name dropped): red.
- **Found, not mended** (red on the unchanged probe at `602401a29`, desktop and tablet and phone): `_factioncolour_probe` "control: Recompute moved the engine's province lines -- 2 lines, then 2" (the control's premise does not hold on this
  world: 231 places, few cities and towns), and on the phone "pins on the map are drawn in the picked colour -- 0 px".

## 4. `exit_check`
`judge` read the first thread list after the first UNLOAD. Now every UNLOAD of `cartalith_godot.dll` needs its own `THREADS` line before any other LOAD, UNLOAD, CRASH or the process end, and all say 0.
`tools/exit_check_selftest.py` holds the checker's fifteen made-up logs plus two: the old judge **passes 3 wrongly**, the new 0 of 17. It is a script, run by hand; nothing in `cargo test` calls it.
`cartalith-godot/tests/library_pin_condition.rs`: every use of `GET_MODULE_HANDLE_EX_FLAG_PIN` in `src` sits under an `if` with `!...Engine::singleton().is_editor_hint()`; red with the condition removed, and with its `!` removed.
It reads text, not the running editor (the real reload needs two builds and an editor plugin, `refactor-r1.5-exit-crash-verify-2026-12-23/tools/ed.py`).

## 5. `gf0_bars`: the cause, and the replay mended
`GF0_GW=384 cargo test -p cartalith-godot --test params_it gf0_geology_harness::gf0_bars -- --ignored --nocapture`. Two causes, found by turning things off:
1. **The snowline.** The replay called `glacial_kernel` (one snowline share for every row); the app's world has `passes.glacial_ela` (Ruling IQ item 1, 2026-12-01), a snowline per row. The harness already had `glacial_replay` for it. Without the rows 21 533 of 94 464 cells differ.
2. **The volcanoes.** The B6 replay takes the glacial-off world's *final* field as the field the ice met. The late volcano stages (S21 to S24: flank-pit fill, domes and maars, craters, lava benches, calderas) run after the ice, on different land in the two worlds. With the rows right, 3 757 cells still differ; with `volc.count` 0, **0**.
**Mended:** the replay uses `glacial_replay`; the proof that it is the pass the world ran is made on the volcano-free twin (`glacial_twin_is_exact`); the ice mask of B6 uses the engine's snowline rows (it had used the share). The lowering and the bar's population are still measured on the app's world.
Result: 5 seeds x 3 extents at 384 wide: `test result: ok`, B6 prints (5.76 and 5.35 on the two worlds tried at 800 km). Red by: kernel passes + 1 (16 291 cells), and the old replay without rows (21 533 cells).
**Not mended:** `GF0_TODAY=1` (the orogen relief and the height remap on) still fails the same proof (4 523 cells): its post-ice stages are the late belt breach, the remap's coast guard and others, and `tail` is the harness's replay of those. The 2048 grid was not run. The ice mask change moves B6's population on every world (the app's `glacial_ela` is on): its numbers in `GEOLOGY_FIRST_SCOPE.md` were measured with the share.

## Not run
The full workspace suite; GT-world and GT-bench; the 2048 grid of `gf0_bars`; the popout probe's other windows; any device; no picture was opened.
