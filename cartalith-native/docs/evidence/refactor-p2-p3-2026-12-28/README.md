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
