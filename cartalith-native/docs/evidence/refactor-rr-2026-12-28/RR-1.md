# RR-1: the engine records that the clean-up is judged against (2026-12-28)

The day's account of RR-1, not kept up. **To run a gate, use [`README.md`](README.md).**

Step RR-1 of `REFACTOR_PLAN.md` §3.4. Branch `rr1-records`, worktree `C:/cw/t8`, `CARGO_TARGET_DIR=C:/cw/t8-target`.
Recorded on `74e6ea24d`; `f057cf090` was merged before the last GT-func and GT-has runs (only GDScript, gate tools and
documents differ, so the engine values hold). No product code was changed. PC: Ryzen 7 9800X3D, RX 7800 XT.

**The records are in [`records/`](records/).** Each is the run's log cut to the lines a comparison reads
(`rr_gates.py --compact`), LF. Two runs of every gate gave equal values, with one exception that is not a value (below).

## For a step's builder

From `cartalith-native/`, with the step's own `CARGO_TARGET_DIR`. The required set (plan §2):

```
python -I tools/rr_gates.py <run folder> par gold coast bench switch world save lint names
python -I tools/rr_gates.py <run folder> --proj <project copy>/godot-project save-app func has
```

The step adds the gates its files reach, by the names below. `--list` prints every name. A run writes
`<run folder>/<gate>.log`, runs a `gate_check.py` gate through it, and compares the value lines with `records/`; it is red on a
missing, extra or changed line. It judges no timing. `--proj` wants a copy of `godot-project/` with its `*.import` files, two
`--headless --import` passes and this tree's `cartalith_godot.dll` in `<copy>/target/debug/`. On this PC set
`RAYON_NUM_THREADS` (about 5 with another gate run beside) to keep the load near 70 %, but not for `time` or a timing.

## The gates

Time is the second run's, or the only quiet one, with the build done; the first build of the release tests took 10 minutes.

| Gate (`rr_gates.py` name) | What it runs | Value | Time | Record in `records/` |
|---|---|---|---|---|
| GT-par (`par`), GT-gold (`gold`) | `tools/par_test.py` | **7712 passed, 0 failed, 259 ignored, 61 binaries**; doc tests 1 passed, 2 ignored. Goldens are among them | 3 to 5 min | `par.txt`, `gold.txt` |
| GT-par names (`names`) | `cargo test --workspace -- --list`, and `--ignored`; `move_check tests` | 7971 listed (7845 distinct names), 259 ignored, 80 programs | 1.5 min | `names.txt`, `ignored.txt` |
| GT-coast (`coast`) | `coast_detail`, 90 digests | the 90 of `refactor-r1.5-merge10-2026-12-23/coast_digests.txt`, unmoved (below) | 14 to 16 min | `coast.txt` |
| GT-bench processor (`bench`) | `device_stage_bench` | `terrain=24528f73409c9c9e civ=ff9e8355f4956a62`, 45 towns, 64 ways | 1 min | `bench.txt` |
| GT-bench graphics card (`bench-gpu`) | the same, `SNAP_GPU=1`; this PC only | `terrain=9c1bd25fc52c3dd4 civ=107303fa4112b4af`, 46 and 59 | 1 min | `bench-gpu.txt` |
| GT-bench planet (`bench-planet`) | the same, `SNAP_WORLD=1` | `terrain=94f1d385f5e84499 civ=d2e3de4f7ce48f94`, 49 and 73 | 1 min | `bench-planet.txt` |
| GT-base (`base`) | `fh_r2_baseline`, `g1_baseline` | 7 and 5 pass; 2585 `G1`, `EA row`, `G1CMP`, `IA`, `M*`, `BLD` lines | 3 min | `base.txt` |
| GT-switch (`switch`) | `switch_dump` | the four dumps without the fifteen `R15_FIXES` keys have R0's sha256 (`99490df0`, `5ec467e2`, `6e52791f`, `99df3498`) | 5 s | `switch.txt` |
| GT-world (`world`) | `world_digest` | 1960 `WDIG` lines, the volcano go-live's | 20 s | `world.txt` |
| GT-save io (`save`) | `resave_gate` | 4 pass; 79 member lines | 5 s | `save.txt` |
| GT-save app (`save-app`) | `_resavefix_probe` in a window, then the ignored test | equals the committed `*.app.tsv` | 10 s and the window lock | `tests/fixtures/resave_gate/` |
| GT-func (`func`) | `_func_shape_probe` through `run_probe.py`; `compare_shapes.py` | 542 lines (271 calls, with and without a world) | 7 s and the window lock | `func_shape.tsv` |
| GT-has (`has`) | `has_func_join.sh` | the 8 known names; 731 guards, 975 functions | 5 s | `has.txt` |
| GT-export (`export`) | `export_digest` | `f6dac009c2e44602` (15), `0ef0dc37d036bde2` (15, young), `fb343df8d21a5e29` (2, planet) | 15 s | `export.txt` |
| GT-info (`info`) | `info_tile_digest` | `6a1dcb2133c099f2` (96), `48d99273bbd7034f` (96, young) | 3 s | `info.txt` |
| GT-lod (`lod`) | `lod_tile_bench`, three processes | `cc9cbd4d43d24963` in each; renewed at R2 T3-0 with a planet's seam in it: `4b3500e86d805ddb` | 3.5 min | `lod.txt`, `lod_digests.txt` |
| GT-lint (`lint`) | capped clippy against `tools/clippy_list.tsv`; clippy as configured | 1050 findings, 171 different; as configured exit 0 | 1.5 min | `tools/clippy_list.tsv` |
| GT-deny (`deny`) | `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` | 5 s | `deny.txt` |
| GT-layer (`layer`) | `layering` and `crate_layering` | 13 and 2 pass | 5 s | `layer.txt` |
| GT-trace (`trace`) | `stage_graph`, and `stage_reference` (release, ignored) | 20 pass | 1.5 min | `trace.txt` |
| GT-android (`android`) | `cargo ndk -t arm64-v8a check -p cartalith-godot` | exit 0 | 10 s | `android.txt` |
| GT-time (`time`) | `device_stage_bench`, `SNAP_WORLD=world40k`, 5 repetitions | see below; never compared by the script | 1 min | `time.txt` |

## What was not the same twice

- **GT-base:** `g1_baseline`'s positive-control line ends with the seconds it took, and `fh_r2_baseline`'s lines come from
  several threads in changing order. No value differed. The script drops that ending and compares the lines in any order.
- Timings, as always.

## GT-coast: nothing moved since 2026-12-23, and why that says little

All 90 digests equal merge10's record. The harness holds every later world change off in each arm
(`coast_detail.rs::world_params`): `relief_reads_rock` (C-4), `volc.young_after_ice` (C-7), `volc.height_limit`,
`volc.lava_course` and `sea_floor_earth`. So the switches the plan asked to turn off once are already off, and there was no
moved line to explain. **GT-coast does not see those five**; `bench`, `world` and `base` run the app's settings and do.

## Times

`device_stage_bench`, median [min..max] ms of 5 repetitions. **The machine was never proved quiet for a whole GT-time run:**
another lane (`C:/cw/rr2`) ran windows at times, also while `C:/cw/.quiet_wanted` stood (15:31 to 15:36).

| Run | planet 40 075 km (GT-time) | region 800 km, processor | graphics card | planet bench |
|---|---|---|---|---|
| 1, 15:26, no window seen before it | 8793 [8512..8882] | 9357 [8238..9702] at 15:28 | 7923 [7814..8188] | 7764 [7733..7953] |
| 2, straight after | 8520 [7854..9606] | | | |
| 3, 15:31, a window seen after it | 8847 [8150..9039] | 8269 [8120..8438] at 15:33 | 9033 [9012..9184] | 7767 [7615..8718] |
| 4, straight after, load 76 % after it | 8905 [8784..9076] | | | |

**The planet is slower than G0-k's record of 2026-12-21, 6362 [6335..6378] ms** (`refactor-r2-0-2026-12-21/lane-b/`), by
about 2.2 to 2.5 s in all four runs. By stage, G0-k then today's four medians: Tectonics 2056 against 2724 to 3123; Erosion 304 against
1064 to 1251; Climate 775 against 166 to 214; terrain 3862 against 5066 to 5535; civilisation 2500 against 3341 to 3740. The stages
were reordered and new ones added in between (R1.5); how much of the rest is the machine was **not** measured. The times
above are the "before" for R2 and R3; compare a step with its parent on the same day.

## Changed in this step, none of it product code

- **`tools/clippy_list.tsv` written again** (1055 findings to 1050). Gone: one `clippy::type_complexity`
  (`cartalith-engine/tests/layering.rs`) and four `clippy::unnecessary_cast` `i32` to `i32` (`export_digest.rs` two,
  `info_tile_digest.rs` one, `lod_tile_bench.rs` one). New: none.
- **`tools/rr_gates.py`** is new: `gate_check.py run` checks only that a run has as much output as its record, not the
  values, and has no `lint`, `func`, `has`, `names`, app save or bench arms. Checked red on an altered export digest, a
  changed save method and a shortened shape list.

## Found

- **GT-func was red before this step and nobody had run it:** `WorldGen.choose_new_world_rule` (added by `b67cbadeb`,
  "one seed") was not in `_func_shape_list.txt`. `rr2`'s commit in `f057cf090` adds the row; this step's records were
  compared again after that merge.
- **One `#[func]` of 945 is outside GT-func:** `PopoutClose.hold`; the probe's `CLASSES` does not name its class. Not added.
- **GT-coast is blind to the five switches above.**
- **The planet's time**, above.
