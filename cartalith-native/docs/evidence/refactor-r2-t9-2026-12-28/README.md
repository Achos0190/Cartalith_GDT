# R2 step T9: no crate depends on one above it, its tests included (2026-12-28)

Branch `r2-t1`, after T1. No value moved.

| Commit | What | List |
|---|---|---|
| T9 | by `git mv`, text unchanged: `cartalith-gpu/tests/affordance.rs` (207 lines), `examples/affordance_gpu_compare.rs` (316) and `examples/flow_downstream_settlements.rs` (229) to `cartalith-civ`; `multi_gpu.rs`'s `a_full_8192_generation_on_the_integrated_gpu_completes_or_falls_back` (55) to `cartalith-engine/tests/integrated_gpu_8192.rs`; the two dev-dependencies and `layering.rs`'s allowance for them go | [`t9.list`](t9.list) |
| `move_check` | it reads a program's name in a kept record's form: `rr_gates.py` cuts the build folder, and no `testprogram` line could match | none: a tool |
| prose | comments, documents, `par_test.py`'s seed time | [`t9-prose.list`](t9-prose.list) |
| evidence | this folder; two rules for the steps to come in `REFACTOR_PLAN.md` | none: documents |

`move_check commits <parent> <commit> --list <list>` is GREEN for both lists; every line has its reason.

## Proof, on the tree of the `move_check` commit; only documents came after

| Gate | Result |
|---|---|
| `par`, `gold` | 7712 passed, 0 failed, 259 ignored: the record. 62 programs, from 61: the engine's test has its own |
| `names` | the record's 7845 names, 7971 with copies, and 259 ignored; `records/names.list` names the one that changed program and the one renamed |
| `coast` | the 90 digests |
| `bench`, `switch`, `world`, `save`, `save-app`, `export`, `info`, `lod`, `func`, `has` | the record |
| `layer`, `deny`, `android` | pass; `layering.rs` rule 3 without an exception |
| `lint` | the list, 1049 findings |

**The moved tests, by name:**

- `cartalith-civ`, `affordance::affordance_kernels_match_cpu_on_real_worlds`: passes, on the graphics card (3 s).
- `cartalith-engine`, `integrated_gpu_8192::a_full_8192_generation_on_the_integrated_gpu_completes_or_falls_back`: passes, and it did find the
  integrated card: `8192² on "AMD Radeon(TM) Graphics": 67.2 s, gpu stages that completed = ["plate_assignment", "base_field_blur"]`.
- The two examples compile; they were not run (timings and a comparison for a reader, no gate).

**Awake:** `an_upward_dev_edge_fails` puts the removed edge back in memory, `cartalith-gpu` on `cartalith-civ`, and rule 3 reports it. The
reader's fix without its `(`: `v15` red.

## To know

- The engine's test reads the device type by its printed name, as the plan says, because only `cartalith-gpu` may name `wgpu`. Under another
  name it would skip and pass, and no gate shows the printed line. Since the check: `multi_gpu.rs::the_integrated_card_prints_its_name` pins the
  name in the crate that may name `wgpu`, and the test itself is red when a card's type begins with `Integrated` and is not that name.
- `layering.rs` and `crate_layering.rs` both stay (Ruling LC item 74).
