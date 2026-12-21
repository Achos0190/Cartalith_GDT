# Verification of the merged refactor tree `cbbc4b51` (2026-12-21)

Worktree `C:/cw/vmerge` (detached at `cbbc4b51`), `CARGO_TARGET_DIR=C:/cw/vmerge-target`, `-j 6`. No device, no push. Compared with `c096a431`:
R2-0 lane A fix round, R1.5 block B (FX-01, FX-04, FX-07, FX-09b/d/e), the duplicate audit. Verdict: **PUSH** (see the findings below).

| Gate | Output line | |
|---|---|---|
| GT-par | `par_test: OK  passed 7625  failed 0  ignored 238  binaries 84` (`gt_par.txt`). Names (`names_diff.py`, `test_names_by_binary.tsv`): 7 840 baseline, 7 863 now, 0 removed, 23 added (layering x13, resave_gate x5, switch_dump, world_digest x2, export_digest, info_tile_digest) | HIT |
| GT-world | two runs, 420 lines each, sha256 `a24bdcc1abe33e8a407d939fc283c45db692c86b66c97bfbc7f649da9db7cb7b` (`gt_world_runs.sha256`); `BENCHCHECK terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` | HIT |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60` (`gt_bench.txt`); timing TOTAL 8.8 to 10.5 s against R0's 6.7 s (reported, not gated; machine was not idle) | HIT |
| GT-switch | A `99490df0..`, E `5ec467e2..`, N `6e52791f..`, K `99df3498..` (`gt_switch.sha256`), full hashes equal `baseline/6_dump_sha256.txt` | HIT |
| GT-coast b1;c9 | 30 of 30 tuples equal `baseline/3_coast_digest_table.md` (`gt_coast_b1c9.txt`) | HIT |
| GT-layer | `13 passed; 0 failed` | HIT |
| GT-lint | `cargo clippy --workspace --all-targets` exit 0 (`gt_lint_asconfigured.txt`). Capped run against `7_clippy_capped.json`: 991 -> 988 unique; the 7 deny-by-default errors are gone; 4 diagnostics are new, all warnings (`gt_lint_vs_r0.txt`) | HIT (as configured); 4 new warnings |
| GT-deny | 12 vulnerabilities (zip x8, zstd x1, zstd-safe x2, zstd-sys x1), 0 yanked (`gt_deny_summary.txt`) | HIT |
| GT-save, io route | `resave_gate`: 4 passed, 1 ignored (the app route, which needs the windowed `_resavefix_probe`; not run) | HIT (io route) |

FX-01 mutants (`fx01_mutant.py`, restored in a `finally`, `git diff` empty afterwards): `if !minor_seats` KILLED (3 tests fail); the
tie-break flip `.then(b.0.cmp(&a.0))` -> `.then(a.0.cmp(&b.0))` SURVIVED the `city_states` unit tests (no equal-population
fixture; the line is unchanged by FX-01, so this is an older gap).
