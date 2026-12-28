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
