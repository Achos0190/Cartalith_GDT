# R2-0 lane B: G0-e1, G0-g, G0-h, G0-i, G0-j (2026-12-21)

Base `a3405de2` (local `claude/codebase-refactor`), worktree `C:/cw/g0b`, branch `r2-0-lane-b`, `CARGO_TARGET_DIR=C:/cw/g0b-target`.
Test-only: no product behaviour changed. No `Cargo.toml`, `tests/switch_dump.rs`, `world_digest.rs` or `resave_gate.rs` touched.
No `STATUS.md` / `OUTSTANDING_WORK.md` edit by this lane (three lanes would conflict; the coordinator records the step).

## Gate table

| Gate | Step | Command | Result | HIT |
|---|---|---|---|---|
| GT-has | G0-e1 | `sh tools/has_func_join.sh` (from `cartalith-native`) | 722 guards, 953 funcs, exactly the 12 known unmatched names (11 `_host_has` in `menus.gd`, 1 doc comment `erode_defaults` in `engine_bridge.gd`), exit 0 | HIT |
| GT-export | G0-g | `cargo test --release -p cartalith-godot --lib export_digest -- --ignored --nocapture --test-threads 1` | 12 artifacts, digest-of-digests `0ed3a02f77429031`, identical over two separate processes (`export_digest_run1/2.txt`) | HIT |
| GT-info | G0-h | `... --lib info_tile_digest ...` | 96 tiles (8 views x x1/x4/x16 x 2x2 block, levels z3/z5/z7), digest-of-digests `2c69715e08a2c163`, identical over two processes (`info_tile_digest_run1/2.txt`) | HIT |
| GT-time | G0-i | `SNAP_WORLD=world40k SNAP_REPS=5 ... device_stage_bench ...` | TOTAL median [min..max] ms: run 2 (quiet) `6362.4 [6335.3..6378.3]`, run 1 `6613.0 [6559.0..6740.1]`; tables in `gt_time_world40k_run*_table.md` | HIT (see caveats) |
| GT-layer | G0-j | `cargo test -p cartalith-engine --test layering` | 11 passed; 14 checker mutants all KILLED (`layering_checker_mutants.txt`) | HIT |
| GT-par | all | `python -I tools/par_test.py` | `passed 7619 failed 0 ignored 234 binaries 82` (R0: 7608 / 0 / 232 / 81); names vs `1b_test_names_by_binary.tsv`: 0 removed, 13 added (`par_test_summary.txt`) | HIT |

Added test names (13): the 11 in `layering.rs` plus `export_digest::export_digest` and `info_tile_digest::info_tile_digest` (both ignored).

## G0-e1 `tools/has_func_join.sh`
Method as `has_guard_join.md`, now a script: `LC_ALL=C`, `\r` stripped, empty-side refusal, exit 0 only when the unmatched set equals the embedded `EXPECTED` (the 12 names, each opened by hand at this tree). Verified under a CRLF copy.
Mutant: renaming `fn export_geojson` (a `#[func]` under a live `_has` guard) in a scratch copy of the source gives a 13th name, exit 1 (KILLED). Control green.

## G0-g / G0-h: the world and what is covered
`src/gate_world.rs` (cfg(test)): `generate_terrain` over `params::defaults()`, seed 810621, 14 plates, 384x246, 800 km, CPU, `resolve_peak`. It is a **generated world as the brief asks, not the plan's G0-d fixture** (that lands in another lane).
`export_digest` covers: `export_banded` PNG/BigTIFF/JPEG/Display-P3 PNG (antique look, which draws the plate frame) with a hand-built `RiverGeometry` through `export_raster::with_export_rivers` (the T3-0 seam), vibrant look, antique with no river (its digest must differ: asserted), the monolithic `bake_and_finish` + `pad_image` + `encode_picture_png`, `write_tiles` (2 tiles across at 1200 px, so `index.json` reads two columns), an `ExportSessionCore` overlay session, and `print_sheet::build` over the banded JPEG. Only file bytes are digested (no paths, no pid). Every artifact is asserted non-empty and non-uniform.
`index.json` embeds `CARGO_PKG_VERSION`: a crate version bump moves that one digest and nothing else.
Not covered (need `WorldGen`): delta fans, painted-river source, asset packs.
`info_tile_digest` uses `synthesize_info_tile` directly with flow/age/resistance attached; a `None` or a missing level fails, never skips; the three levels must be distinct.

Mutants (`mutant_peak_cell_*.txt`, rebuilt release, source restored byte for byte): raising the highest interior land cell by 0.01 in `gate_world` moves 12 of 13 export artifacts (only `index.json` is unchanged, correctly) and 21 info tiles (aspect, flow, slope). A first mutant (one cell at (200,100), +0.001) moved 11 export artifacts but **no info tile**: it lay outside the 2x2 blocks; recorded as a lesson, the peak-cell mutant is the one that counts. Note the elevation view did not move for +0.01 on the peak (its ramp quantises); slope/aspect/flow did.

## G0-i world40k arm
`SNAP_WORLD` was parsed by `env_usize`, so `world40k` fell silently to 0 (the region world). `snap_world()` now accepts unset/`0` (region), `1` and `world40k` (whole planet, the arm `1` always selected) and panics on anything else. The `CONFIG` line prints `world=`. Matches `coast_detail`'s world40k (40 075 km, 2048x1024, wrapped); seed 12345 and the default plate count are the bench's own, not `lod_tile_bench`'s 810621/36 plates.
Old arm unmoved: unset run prints `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60` (`gt_bench_unset_digest.txt`).
New record for world40k: `terrain=4e8658818fc66499 civ=bb8cd3c852e494a9 settlements=55 ways=83`, equal in both runs.
Timing caveats: run 1 shared the PC with another lane's `rustc` (CPU at 100% at launch), run 2 ran alone after the test suite finished. Run 2 is the one to compare; G0-k records its own. Run 2 used the release binary last rebuilt for the gate-world mutant (only `gate_world.rs` differs; the bench does not read it).

## G0-j `cartalith-engine/tests/layering.rs`
- **No TOML crate is in `Cargo.lock` and no `Cargo.toml` may be edited**, so the test carries a minimal strict parser (fails on any line or table header it cannot classify; handles `[target.<cfg>.dependencies]`, dotted `[dependencies.x]` and `x.key =` forms, multi-line values, `package =` renames, `[features]`, root `[workspace*]`/`[profile*]`).
- Rules enforced: 1 ranked (and dir == package), 2 normal edges strictly down, 3 dev edges strictly down **except** `gpu -> engine` and `gpu -> civ` (tagged T9; a stale allowance fails, so T9 must delete them), 4 leaves, 5 `godot` only in godot, 6 `wgpu` only in gpu, 9 `stage-trace` default-off (feature closure and dependency `features`; passes today because the feature does not exist yet, and is real: see mutants). Ranks are `CRATE_GRAPH_TARGET.md` §2 (render 7 and app 8 listed so their first manifest is held).
- Pending, reported not enforced: rule 7 (codecs `png tiff jpeg-encoder pdf-writer moxcms` are all in `cartalith-godot` only; assets depends on `image`, not `png`), rule 8 (26 `#[path]` includes in 11 test files, 2 cross-crate files; pinned in `KNOWN_PATH_INCLUDES`, add or stale entry fails; all three forms resolve through the including file's directory).
- **Ratchet**: Godot-free lines per file of `cartalith-godot/src` (129 files), 134 278 in total, ceiling pinned per file; growth fails and names the file, a fall passes and is printed. Method deviation from the brief, stated: §4.1's target column is a plan decision, not derivable from code, so the test applies §4.1's own marker definition to each **top-level item** and counts the items with no hit (so `lib.rs` counts 8 706 free lines and mixed files by their free parts). This is a lower bound, stable by construction. The ceiling includes this lane's new test files (`gate_world.rs`, `export_digest.rs`, `info_tile_digest.rs`) and the bench edit, which move with T3/T5.
- Mutants, in memory on the real manifests' text (`mutated`: exact-once replace): upward normal edge in four declaration forms (inline, `target` table, dotted table, dotted key, plus `package` rename and multi-line), same rank, upward dev edge, other crate using the gpu allowance, stale allowance, leaf gaining a dependency, `godot`/`wgpu` elsewhere, unranked crate, ranked-but-absent crate, `stage-trace` in default (direct, indirect, via `dep/stage-trace`, via a dependency entry), plus ratchet growth, a new Godot-free file, a new and a removed `#[path]` include. Control green first (`control_is_green`).
- Checker mutants on `layering.rs` itself (`layering_checker_mutants.txt`): 14 of 14 KILLED, source restored.

## For the merge (read this)
- **Lane A's new test files** (`switch_dump.rs`, `world_digest.rs`, `resave_gate.rs`) likely `#[path]`-include `../src/params.rs`: `path_includes_are_the_known_26` allows includes from exactly those three named files (`GATE_HARNESS_TESTS`) and lists them; any other new include fails. T1 deletes that allowance with the `params` includes. Any other new test file of lane A with an include would be red until listed.
- **R1.5 fixes that add Godot-free lines** to files in `cartalith-godot/src` will trip the ratchet; whether to raise a ceiling or put the lines elsewhere is the coordinator's call. Pins are not auto-lowered (headroom after a fall remains until someone lowers the number).
- Regenerate the ceiling: `LAYERING_PRINT=1 cargo test -p cartalith-engine --test layering godot_free_lines_never_rise -- --nocapture`.
- Disk: the C: drive was full (2.7 GB free) for part of this lane; the first dev build ICE'd with "not enough space". It freed up later; no result here comes from a failed build.
