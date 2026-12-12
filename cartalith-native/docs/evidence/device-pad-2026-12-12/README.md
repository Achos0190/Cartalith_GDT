# Pad 3 device pass, 2026-12-12 (agent-run over Wi-Fi adb)

Brief: owner, 2026-12-12, "Don't be afraid to use the adb devices for testing and benchmarks". Device: OnePlus Pad 3
`OPD2415`, Android 17 (`ro.build.version.release` 17), 2400 x 3392 panel (screencap 3392 x 2400 landscape), density 420
overridden to 356, installed `v.26.12.09-001` (`versionCode 261209001`), battery 73-74 %, not on a charger. Only `adb -s
192.168.1.22:44999`; the 6T was never addressed. No install, uninstall, clear or force-stop; the app's saves were not touched.

## The blocker: the Pad was locked behind its credential for the whole pass

At the start `mWakefulness=Asleep`, `isKeyguardShowing=true`, `deviceLocked=1` (`dumpsys trust`, `dumpsys window`).
`KEYCODE_WAKEUP` woke the panel and a swipe-up did not dismiss the keyguard; every screencap is solid black
(`lockscreen_black_frame.png`, extrema 0..0: the secure bouncer is not captured). The keyguard was polled every 10 to 20
seconds for about 65 minutes and never cleared. Working round a credential is forbidden (`ANDROID_BUILD_SCOPE.md` 2.1), so
**every row that needs the app on screen did not run** (see "Not run"). What needs no screen did run.

## Rows

| Row | Result | Evidence |
|---|---|---|
| Quick bar `+` and `...` chip on the tablet: the font half (`/system/fonts` pulled, `font_coverage.py`) | **PASS** | `/system/fonts` 224 files pulled; `/product/fonts` does not exist on this device (adb: "failed to stat"), nor `/system_ext/fonts`, `/vendor/fonts`, `/my_product/fonts`. `font_coverage_pad_out.txt`: **0 `NONE` lines**, 80 candidates, the same 80 codepoints as `_glyphcover_probe.gd`'s `SYSTEM_FALLBACK_OK`, which also lists U+270B that the tool's scan does not report (not investigated), so no glyph the shell draws is empty on the Pad's fonts, U+FF0B aside (already replaced in the shell). The Noto CJK `.ttc` files are excluded by design (the tool's header). |
| Quick bar `+` and `...` chip: the visual half | NOT RUN (locked) | |
| Tablet sharpness at 356 dpi (palette glyphs, navpad, menus) | NOT RUN (locked) | |
| Android vault connect, four checks (scratch vault) | NOT RUN (locked) | scratch vault staged: `/sdcard/CartalithPadScratch/` (`vault_scratch/`: `Annals of Varrowmere.md` with a ```chronos block of 3 spans, 3 moments, 5 points, 3 ranges, and `Scratch note.md`), not connected |
| Vault timeline as the world's own | NOT RUN (locked) | same scratch vault |
| Ruling IF: select, drag, resize, hide a settlement name; hold card | NOT RUN (locked) | |
| CQ-5, F5b edge sliders, Pin size law look, Label manager on the tablet | NOT RUN (locked) | |
| Benchmark: the `RAYON_NUM_THREADS=1` column | **DONE** (numbers below) | `bench/` |
| Benchmark: in-app `bridge.last_generate_ms`, absorb, first draw, 3 runs | NOT RUN (locked; the app cannot be driven) | |

## Benchmark: `device_stage_bench` on the Pad, seed 483920, 2048 x 1311, `use_gpu` off

What this is and is not. The standalone test binary (`cargo ndk -t arm64-v8a test --release -p cartalith-godot --lib
--no-run`, worktree at `origin/main` `f86a8895`, 9 m 50 s), pushed to `/data/local/tmp`, run by `pad_matrix.sh` (3 interleaved
rounds, 45 s before each run, `SNAP_REPS=1 SNAP_WARM=0 SNAP_SEED=483920`, default 8 Rayon workers against
`RAYON_NUM_THREADS=1`), then deleted from the device. **It is not the installed APK** (`12.09-001`) and not the app's own
timing: it is the engine's `generate_terrain` plus `compute_civilisation` at the app's defaults, which is what the
November Pad rows measured. Pad idle, screen locked, on battery, no app in front.

| run | threads | terrain | civilisation | total |
|---|---|---|---|---|
| 1 | 8 | 22.06 s | 14.37 s | 36.43 s |
| 2 | 8 | 28.51 s | 18.15 s | 46.65 s |
| 3 | 8 | 19.78 s | 16.03 s | 35.81 s |
| **median (min..max)** | **8** | 22.06 (19.78..28.51) | 16.03 (14.37..18.15) | **36.43 (35.81..46.65)** |
| 1 | 1 | 46.02 s | 60.11 s | 106.13 s |
| 2 | 1 | 41.06 s | 77.57 s | 118.63 s |
| 3 | 1 | 40.22 s | 53.32 s | 93.54 s |
| **median (min..max)** | **1** | 41.06 (40.22..46.02) | 60.11 (53.32..77.57) | **106.13 (93.54..118.63)** |

- One worker is about 2.9 x the eight-worker median in total (terrain 1.9 x, civilisation 3.7 x). Busy cores 0.46 to 0.52
  with one worker, 1.3 to 2.6 with eight: the pool is far from saturating eight cores, as in November.
- **The digest is the same on all six runs: `terrain=834e044a4d04f128 civ=81b7d652b963afd3`, 43 settlements, 65 ways.** The
  thread count moves no output. (Seed 12345, one run, `bench/out_def_seed12345.txt`: terrain `9b2a4a8a45c5dba0`, civ
  `8721bb698ca67e81`; not comparable with November's `632b22ed... / 65905050...` because the generator changed since.)
- Per-stage rows are in each `bench/out_*.txt`. Tectonics dominates the one-worker terrain run (26 to 30 s of its 40 to 46 s).
- **A finding, not explained:** the 8-worker total at seed 12345 is 32.4 s, against 15.69 s on 2026-11-15 (`PERFORMANCE_BENCHMARKS.md`
  12.6, "after" binary `5721443c`). So the seed is not the cause. Between the two lie 27 days of generator changes (Earth
  hypsometry, more stages, `urban_snap_inputs`) and a different device state (then plugged in with the screen on, now on
  battery, locked). This pass cannot tell which; it needs the November binary run beside this one in one session.
- Thermal: `pad_matrix.sh`'s own temperature line is not usable (it took the maximum over every `mValue` in
  `dumpsys thermalservice`, including its history section; it read 57.0 on every line). The only trustworthy readings are
  from after the last run: `CPU0..7` 41.3 to 45.5 degC, `GPU0` 36.3, skin 35.0, battery 21.8, `Thermal Status: 0`, battery
  level 73 %, governor `walt`. No throttling was observed or measured during the runs; none can be ruled out.

## Device state left

`svc power stayon usb` was set at the start and reset with `svc power stayon false` (`stay_on_while_plugged_in` reads 0;
the value before is unknown, the Pad was not plugged in). `/data/local/tmp` is empty again. `/sdcard/CartalithPadScratch/`
(two notes) is left for the next pass and is safe to delete with Files. The Pad is awake and still locked.

## What the next pass needs

The owner unlocks the Pad and keeps it awake (Settings > Display > screen timeout, or plug in with `stay awake while charging`);
then `adb -s 192.168.1.22:44999` takes everything in "Not run". The scratch vault and `cap.py` (screencap, down-scaled to
1600 px for viewing, with an optional 1:1 crop) are ready.
