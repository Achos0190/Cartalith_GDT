# R2-0 lane B verification (2026-12-21), verifier worktree C:/cw/v0b on `r2-0-lane-b` (ae71a402)

Verdict: MERGE (two low findings, below, none blocking).

| # | Claim | Result | Evidence |
|---|---|---|---|
| 1 | non-test change only `snap_world()` in device_stage_bench; 3 new modules test-only | CONFIRMED | `git diff a3405de2 HEAD -- crates/cartalith-godot/src/lib.rs`: each of `gate_world`, `export_digest`, `info_tile_digest` is preceded by `#[cfg(test)]`; only other non-test-file change is `device_stage_bench.rs`, itself a `#[cfg(test)]` module. No `.gd`, no `Cargo.toml` touched. |
| 2 | unset `SNAP_WORLD` digest | CONFIRMED | `DIGEST terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60`. `SNAP_WORLD=world4k` panics (`is not one of 0, 1 or world40k`); `SNAP_WORLD=world40k` prints `CONFIG world=world40k gw=2048 gh=1024` and `terrain=4e8658818fc66499 civ=bb8cd3c852e494a9 settlements=55 ways=83`. |
| 3 | `has_func_join.sh` | CONFIRMED | `guards 722 funcs 953 unmatched 12`, the 12 names, exit 0. Own mutant on a scratch copy (`fn export_geojson` renamed): 13th name, exit 1; restored: exit 0. |
| 4 | digests | CONFIRMED | export `0ed3a02f77429031` over 12 artifacts; info `2c69715e08a2c163` over 96 tiles (release, `--ignored`, own build). Own export mutant (hand-built river width 2.5 -> 2.6): 10 of 12 artifacts move, `banded_png_antique_noriver` and `tiles/index.json` do not (correct), digest-of-digests `0b73f0bef4e1ec96`: KILLED, source restored. |
| 5 | layering | CONFIRMED | 11 passed. Own mutants (`layering_mutants.py`, real manifests edited, restored): vault(0) -> spatial(1) normal dep: `rule 2` red; spatial dev-dep on knowledge (same rank) in `[target.'cfg(unix)'.dev-dependencies]` as `x.path =` dotted key: `rule 3` red; a 27th `#[path = "../src/lib.rs"]` include in a scratch test file: red, names the file; cross-crate include: red. `git diff` empty after (Cargo.lock restored by explicit-path checkout). |
| 6 | TOML reader | PARTIAL | Parses all 21 workspace manifests (root + 20 crates; `[target.'cfg(windows)'...]` and `[target.'cfg(target_os = "android")'...]` read); unknown headers (`[lints]`, `[package.metadata..]`) and unclassifiable lines are `Err`, loud. Two silent gaps found, see Findings. |
| 7 | par_test | CONFIRMED | `par_test: OK passed 7619 failed 0 ignored 234 binaries 82`; names (`--list` of every test binary, hash stripped, doctests excluded): 0 removed, 13 added (11 layering, `export_digest::export_digest`, `info_tile_digest::info_tile_digest`). |
| 8 | Ruling BK | CONFIRMED | every fn/const/test in the five new files carries a doc comment naming what it protects, or its source/judgement. |

## Findings (not blocking)
1. `layering.rs` does not resolve `[workspace.dependencies]` renames. With root `foo = { package = "cartalith-spatial", path = ... }` and `cartalith-vault` `foo.workspace = true`, cargo builds and `layering` stays 11/11 green although vault(rank 0) now depends on spatial(rank 1). Latent today (the root has no `[workspace.dependencies]`). Fix when one is added: map `x.workspace = true` / `{ workspace = true }` to the root entry's `package`, or fail when the root has any `[workspace.dependencies]` entry with `package =`.
2. Rule 8's scan reads only lines that begin with `#[path`; `#[cfg(test)] #[path = "../src/lib.rs"] mod x;` on one line is not seen (27th include, exit 0). The 26 known all sit on their own line, so today's pin is right; a later include in that form would evade it.
3. Timing (GT-time) not reproduced to the recorded spread: my world40k, 5 reps, machine shared with other lanes, median 8006.9 ms [7414.7..8094.4]; the lane's quiet run is 6362.4 [6335.3..6378.3]. Digest identical. Load, not a defect; G0-k should record its own on an idle machine.
