# REFACTOR_PLAN P-2 and P-3 (2026-12-28, branch `rr-p2-p3-gates` from `265b43232`)

PC, Windows, `CARGO_TARGET_DIR=C:/cw/t8-target`, `-j 3`, two other lanes running. No device, no app build.

## P-2: the export gate reads lakes and volcanoes as the live export does (test files only)

| Gate | Before (`before_*.log`) | After (`export_1/2.log`, `info_1/2.log`; two runs equal) |
|---|---|---|
| GT-export, gate world | `82f074e56500130f`, 12 artifacts | `b3f946c6e31d7eb8`, 12 artifacts |
| GT-export, young-volcano world (seed 71077345) | none | `7ce07033861fa30c`, 12 artifacts |
| GT-info, gate world | `6a1dcb2133c099f2`, 96 tiles | unchanged |
| GT-info, young-volcano world | none | `f98fd61616075ed9`, 96 tiles |

**What moved in the gate world's value.** 11 of its 12 artifacts differ (every picture, the session PNG and the PDF);
`tiles/index.json` does not. With every P-2 change to the drawing taken out again the value is `82f074e56500130f`
exactly (`p2_mutants.txt`, the appended `all_old`), so nothing else moved it. Each part moves it on its own
(`tools/p2_mutants.py`, digests of the gate world): no volcano index `26f69b7f243167da`; no world facts on the
appearance `1c440e4e0ddfb73f`; the bare lake flood (L-08) `8ffc5ae21bc097ab`, young world `b30967264b10df8c`; one lake
forced by hand `9316fc56f15b3185`, young world `9351beeb15fb9c2a`.

**The young world's premises** are asserted by the test (a young stratovolcano or shield; a lake inside a volcano's
crater rim; lava reaching pixels). The first two mutants above and `premise_seed` (the second world at the gate world's
seed) turn it red. The seed was chosen by a throwaway census at 384 x 246, 800 km: 4 young stamped stratovolcanoes and
shields, 94 lava flows on 143 cells, two maar lakes, 468 cells whose water class differs between the two lake rules.

**Not covered:** the shaded valley field, delta fans, painted rivers and asset packs need a `WorldGen`.

**Clippy** (`clippy_before.txt`, `clippy_after.txt`, `-p cartalith-godot -p cartalith-engine --all-targets
--cap-lints warn`): 529 unique before, 526 after; removed `very complex type` (`tests/layering.rs`), two
`unnecessary cast` in `export_digest.rs` and one in `info_tile_digest.rs`; none added.

## P-3: the gate repairs

| Repair | Shown green | Mutant, red |
|---|---|---|
| GT-android, `cargo ndk -t arm64-v8a check -p cartalith-godot` | `android_check.log` (exit 0) | a type error inside `cfg(target_os = "android")`: desktop check exit 0, GT-android exit 101 (`android_mutant.txt`) |
| `tools/gate_check.py`: no gate passes on an empty or shorter output | `--selftest` 97 of 97; R0 logs against themselves | three, one per count test (`gate_check_selftest.txt`) |
| `run_probe.py` records `dll_sha256`; `frame_gate.py --rust-step` | `frame_gate_selftest.txt` 67 checks; `dll_probe.txt` | same-library check removed, and the flag ignored (`frame_gate_mutants.txt`) |
| `cartalith_engine::APP_VERSION` for the five `env!` sites | `version_text.txt` | `version_text.txt`, last block |

The sixth `env!("CARGO_PKG_VERSION")`, in `cartalith-io` `project.rs` (the save's `generator`), stays: io ranks below
the engine. All crates are version `0.1.0` today.

## Gates

On the final code of both commits together:

| Gate | Result |
|---|---|
| `cargo test -p cartalith-engine -p cartalith-godot` (debug) | 2881 passed, 0 failed, 221 ignored, 23 binaries (`crate_tests.log`) |
| GT-layer (both layering tests) | 13 and 2 passed; three pins raised for the test-only lines of P-2 |
| GT-export, GT-info | the values above, two runs each, release |
| GT-lod | `2d44bfec8c8e10c4`, three processes (`lod.log`) |
| GT-bench, processor | `terrain=24528f73409c9c9e civ=ff9e8355f4956a62`, 45 towns, 64 ways (`bench.log`) |
| GT-save, io route and app route | green (`save.log`, `save_app.log`) |

**Not run:** the full suite, GT-par, GT-gold, GT-coast, GT-switch, GT-world, GT-base, GT-frame on real GUI cells (only
its selftest and one headless probe's hashes), GT-bench GPU, GT-time.

## After the independent check (2026-12-28)

The check (`../refactor-p2-p3-verify-2026-12-28/`) failed three points. Each was read at the symbol and holds. Where
the text above says otherwise (values, the 97 cases, "different hashes"), this section replaces it. Logs: `check/`.

| Gate | Before (`4937e04fc`) | Now |
|---|---|---|
| GT-export, gate world | `b3f946c6e31d7eb8`, 12 artifacts | **`b068ddb301d8e8a7`**, 15 (two runs, equal) |
| GT-export, young world | `7ce07033861fa30c`, seed 71077345 | **`aff8e4ee53fe0682`**, seed 1, 15 (two runs, equal) |
| GT-info, gate world | `6a1dcb2133c099f2` | unchanged (two runs) |
| GT-info, young world | `f98fd61616075ed9` | **`48d99273bbd7034f`**: the seed changed, nothing else (two runs) |
| GT-lod | `2d44bfec8c8e10c4` | **`63f56503fe5b8124`** (three processes, equal) |

Only test files and tools changed; no product code.

**1. What the export gate now draws** (`gate_world.rs`, "The live export's and tiles' set-up"): the session's NPR block
(multi-sun on), no save flag and no river ink for a generated world, the painted river (`river_field::PaintSource`,
chosen by the live `export_river_inputs`), the valley-shaded height, lakes by `water_bodies_at`, a satellite picture.
Kept as cases: a stroked river (a grid past the painted field's budget) and a loaded save's flag. The young world's seed
is 1, because 71077345 had only maar lakes, which take no acid tint; the test asserts a lake cell that does.

`export_render_with` and `appearance_rebased` are `WorldGen` methods, which a test cannot call, so their composition is
**copied**. One shared set-up function is a product change, left to T3-0, which cuts there.

| One-line change (`tools/export_mutants.py`, `check/export_mutants.txt`) | GT-export |
|---|---|
| lava opacity; acid tint; lake colour; lake area floor; painted river; valley fill; multi-sun; coast edge | each moves both digests |
| the valley **re-cut** along a drawn line | unchanged, and no export can move it: it runs only under a look that strokes (`recut = !rivers_as_water`), which no shipped look does. `valley_shade`'s own tests (GT-par) hold it |

**GT-info** has none of the three gaps: its tiles are data views that read `field` (never the shaded height) and draw no
river and no relief light. **GT-lod** had all three and now draws them (`lod_tile_bench.rs`); its times no longer
compare with older ones.

Still not gated here: the traced river network and delta fans (`WorldGen`), asset packs, forced lakes, cell and colour
paint, a whole planet in the export digest.

**2. `gate_check.py`.** `run GATE RECORD LOG` runs the gate's command and checks the log: one command. New reds: a
binary that died without a summary; a bench log that is not the record's world (GT-time needs `world40k`); another
gate's log for `layer` and `trace`; a log older than a `.rs`, `.wgsl` or manifest. Entries: `gold` (as `par`), `deny`,
`android`, each run here or by the self-test; no entry, with the reason printed: `lint`, `func`, `has`, `frame`.
GT-save's app route still needs a window and is run by hand. `--selftest` 167 of 167; six mutants red
(`check/gate_check_mutants.txt`); the check's own cases re-run (`check/gatecheck_cases_after.txt`: its `layer` record
is now refused, being no layering log, and R0's time log fails GT-time, naming no world).

**3. The library.** `run_probe.py` hashes it once the lock is held and again after the run (a change is an ERROR, and
`--rust-step` reads no hash from it); refuses one linked before a source file it is built from was written (link stamp
or file time, the earlier, so a plain copy does not look new; `tests/`, `benches/`, `examples/` do not count); records
`commit` and `dirty`. `--src` names the source when the runner is not in its tree. **A different hash proves nothing by
itself**; only the same hash is evidence (red). `--selftest` 9 of 9, five mutants red (`check/library_mutants.txt`);
`frame_gate_selftest.py` 68 checks, its new mutant red (`check/frame_gate_after.txt`). If a `#[cfg(test)]` module under
`src/` is edited after the build, the refusal asks for `lib.rs` to be touched: cargo would not relink otherwise.

**Gates on this code:** `cargo test -p cartalith-godot --lib` 1637 passed, 0 failed, 75 ignored; layering 13 and rng 2
(three pins raised); GT-deny and GT-android green through `gate_check.py run`; clippy on the two crates 526 unique,
none added or removed. **Not run:** the full suite, GT-bench, GT-save and the other world gates (no product code
changed), any real GUI probe with the new `run_probe.py` (self-test only).

## After the recheck (2026-12-28)

The recheck of the mend passed all three points and listed smaller gaps. They are closed here, before RR-1 records.
Tests and tools only. Where the section above gives other values, this one replaces it. Logs: `check/gaps/`.

| Gate | Before (`f7538c288`) | Now |
|---|---|---|
| GT-export, gate world | `b068ddb301d8e8a7` | **`f6dac009c2e44602`**, 15 artifacts |
| GT-export, young world | `aff8e4ee53fe0682` | **`0ef0dc37d036bde2`**, 15 |
| GT-export, planet world | none | **`fb343df8d21a5e29`**, 2 (the banded PNG and the overlay session) |
| GT-lod | `63f56503fe5b8124` | **`cc9cbd4d43d24963`** |
| GT-info | `6a1dcb2133c099f2`, `48d99273bbd7034f` | unchanged |

- **Delta fans** (both gates): a hand-built run into the sea, the first one `river_delta::delta_fans` grows a fan from,
  drawn through the live gate (`fans_drawn`) and painted source (`gate_world::delta_fans_of`).
- **The grid raster** (GT-lod): `gate_world::screen_grid`, a copy of `build_color_texture`'s context and loop, gives the
  tiles their local-contrast band.
- **An acid lake** (GT-lod): a third world, the young-volcano one under the satellite look, seen on a tinted lake cell
  and on the delta mouth.
- **A planet** (GT-export): a whole world at 40,075 km, 384 by 192.

| One-line change (`tools/export_mutants.py`) | Moves |
|---|---|
| lava, acid tint, lake colour, lake area floor, painted river, valley fill, multi-sun, coast edge | GT-export; all but coast edge also GT-lod |
| the tiles' local-contrast band halved | GT-lod only |
| delta fan widths halved | all three export worlds and GT-lod |
| the delta fans' reach, 1.6 to 1.2 | the gate world's export only: not a fan the other pictures reach |
| planet latitude in the export's sampler | the planet export and GT-lod's planet; neither regional export |
| the planet's wrapped relief neighbours | the planet export only |
| the valley re-cut (no shipped look) | nothing, as before |

`check/gaps/export_mutants_first.txt` holds the first twelve; its "planet latitude" line named the integer-row function,
which only the tiles read, so that line and the fan reach are marked not as named. `export_mutants_sharper.txt` is the
run of the mutants named above.

**`run_probe.py`** exits 0 only for a PASS. It refuses a library that is not byte for byte the build in `--target`
(env `CARTALITH_GUI_TARGET`, else `CARGO_TARGET_DIR`, else `<src>/target`) or whose `cartalith_godot.d` names a file
outside `--src`, and records `built_tree`. The library itself names no folder, so cargo's dep-info is the proof.
`--selftest` 17 of 17, nine mutants red (`check/gaps/library_mutants.txt`). Not run with a real GUI probe.
**`gate_check.py`** without `run` prints that the log's age was judged by file time only.

**T3-0** (`REFACTOR_PLAN.md`): no GT-frame probe compares bytes written by a live export method, so its row now asks
for them, with `_exportoptions_probe.gd` as the driver. That probe was not run here.

Still not gated: asset packs, painted cells, colour paint, forced lakes, the traced river network.

**Run on the merged tree** (`a27f910a5` merged in, `8f2b09f70`): `cargo test -p cartalith-godot --lib` 1637 passed, 0
failed, 75 ignored (`rock_column_tests.rs` gains the row for the gates' copy of the grid raster); layering, GT-export,
GT-info and GT-lod each twice through `gate_check.py run`, the values above both times. Two lints in `lod_tile_bench.rs`
(a no-op cast and borrow) were fixed after those runs and its digest read again in a debug build (`lod_after_lint.log`,
the same). Three line pins of the gate files and one of `rock_column_tests.rs` raised. **Not run:** the full suite,
GT-bench, GT-save, GT-deny, GT-android (no product code and no manifest changed).

