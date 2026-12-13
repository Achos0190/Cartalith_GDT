# The warm step after a generate, off the busy path (2026-12-12)

From the OnePlus 6T pass (`../device-6t-2026-12-12/README.md`, defects 1 and 2). Desktop only; the 6T was not re-run.
STATUS "The warm step after a generate" says what changed; `PERFORMANCE_BENCHMARKS.md` section 15 has the tables.

- `series_region_base_vs_fix.txt`, `series_planet_base_vs_fix.txt`: the final change against `origin/main` `925e6b5f`,
  interleaved (base, fix, base, fix ...), one `tools/warm_cost_drive.gd` run each in the real desktop shell
  (`fennara_drive.py --shell desktop`, 1600 x 900). Region: seed 483920, 800 km, 2048 x 1024, villages on, 5 pairs.
  Planet: seed 763854, 40 075 km, 2048 x 1024, 36 plates, 3 pairs. `LOAD_BEFORE` is the CPU % sampled just before each
  run: other agents were running throughout.
- `series_region_base_vs_fix1_no_cache_warm.txt`: the first try (job started, the shared caches not warmed): the
  map's refresh grew by 0.3 to 0.7 s because it rebuilt the town water and its kin on the main thread.
- `series_region_base_vs_fix3_global_pool.txt` (and `p3` in the STATUS entry): the towns on rayon's global pool: the
  main thread's own parallel loops queued behind the job (handlers 2.1 to 4.4 s), and a job that finished inside the
  handlers landed inside `roads(false)` before the caller stored its answer (245 roads left `pending`). Both fixed.
- `town37_passes_instrumented.txt`: temporary pass timers (not kept): seed 483920's slowest town (tid 37 at 2048 x
  1024 from the save) is 15 distinct layout passes of 60 to 190 ms, no pass repeated, no single slow stage.
- `viewport_refresh_split_base.txt`: `ViewportHost.refresh` after a generate on the base, split by temporary prints in
  a scratch copy (not kept): the colour texture 490 ms, the river line labels and faction colours 229 ms.
- `*_base.jpg`, `*_fix.jpg`: the settled map at the fit after the markers were re-read exactly; the map area is
  identical (pixel diff 0 in the region frames, 91 px in the planet's left dock's stage-time text only).
