# Evidence: low-level performance techniques (2026-12-07)

The measurements behind `PERFORMANCE_TECHNIQUES_RESEARCH.md` §7. Nothing here is built by the workspace. The
micro-benchmark crate and the edit scripts are kept so the runs can be repeated; they were never part of the tree.

| Path | What it is |
|---|---|
| `zz-perf-bench/` | The micro-benchmark crate (`Cargo.toml`, `src/main.rs`). It holds verbatim copies of the shipped loops at `7d88be13` (`stream_power_routing`'s fill and `MinHeap`, `build_routing_surface_with`, `gauss_blur`'s `box_h`/`box_v`, `road_dijkstra_multi` with `DijkstraHeap`, `jfa_dist`) beside each variant. It checks every output bit for bit against the copy, then times them interleaved. Usage: `zz-perf-bench <flood\|routing\|jfa\|dijkstra\|blur> <reps> <gw> <gh> <world 0\|1> [radius]`. To build it, copy it into a scratch workspace's `crates/`; it depends on `cartalith-noise` by path and on `rayon` |
| `apply_v1.py`, `apply_v4.py` | The exact literal edits that made the `v1` and `v4` stage builds. Run them from a scratch worktree's `cartalith-native/crates`, never the main checkout. Each asserts its occurrence count |
| `run_micro.sh` | Two passes (A, B) of every micro case, world 2048×1024 and region 2048×1311 |
| `run_stage.sh` | Three interleaved rounds of the five stage builds × two frames, 5 s apart |
| `stagecombine.py` | Pools the stage logs per build and frame, then reports median (min..max) and the change against `base`. Run as `python -I stagecombine.py logs` |
| `stagestats.py` | Per-log stage medians; used for the lone `base` runs |
| `logs/micro_*_{A,B}.log` | The micro-benchmark output, including the `bit-identical=` lines |
| `logs/stage_<build>_<frame>_r<round>.log` | The 30 stage runs, each with its `DIGEST` line |
| `logs/stage_combined.txt` | `stagecombine.py`'s output over those 30 runs |
| `logs/base_region.log`, `logs/base_world.log` | `base` alone, five reps per frame, earlier in the session at lower machine load |

The binaries were not kept (about 48 MB each); their MD5s are in the research document's §7.4. The machine was shared
with other sessions' builds during the stage rounds; §7.3 there says how that was handled and what it leaves open.
