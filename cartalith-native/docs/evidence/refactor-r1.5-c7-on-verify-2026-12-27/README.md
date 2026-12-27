# Independent check of C-7's switch-on (`bd5ec76b7`, parent `e59c71c99`), 2026-12-27

**Verdict: all seven checks pass. This changes nothing about the branch: `r1.5-c7-on` stays unmerged and unpushed, because the owner has not approved C-7.** At the time of the check no remote branch held `bd5ec76b7` and only `r1.5-c7-on` did locally.

Built from the worktree `C:/cw/c5` into its own target `C:/cw/c4v2-target`, `-j 3`. Gate binaries use the builder's "quick" profile (release without LTO, 16 codegen units), not `--release`. Values: `values.txt`; scripts: `tools/`.

## 1. Completeness and "only the switch": PASS

- D-2's list is all there: app default, `PARAMS` row, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES`; no `LOADS_WHEN_ABSENT` entry; `WorldParams::defaults` stays `false`; `params_mapping` and the switch dump extended. The document set is the one `8c8a55665` touched, plus the two baseline files and the three knowledge fixtures. `LARGE_ITEM_RULINGS.md` is untouched, as the ruling is pending.
- Token diff of every `.rs` file with comments stripped: the only non-test code changes are the default, the row and the three list entries. No engine code changed (`lib.rs`: comments only).
- GT-switch (`switches.py` of the `-c7-fix-` folder on a fresh `switch_dump`): without the eleven keys all four dumps have R0's sha256; app `true`, engine `false`.

## 2 and 3. Reference values: PASS, PASS

Switch off = the same tree with `p.volc.young_after_ice = false` in `params::defaults` and the parent's `fh_r2_baseline.rs` and `g1_baseline.rs` put back (`tools/off.py`, restored to the byte).

| Gate | On | Off |
|---|---|---|
| GT-bench CPU | `14dcc0aee843d283/45f30fd714504dc8`, 46, 67 | `3656d9253a701518/0d494bae12c38067`, 46, 67 |
| GT-bench GPU | `fa89a9136fcc1ab4/babf422fb7e0c631`, 45, 61 | `92263429a11864e6/28e238d7b30d1603`, 45, 61 |
| GT-bench planet | `0365cfb0ff33d1c1/bc358b9650623306`, 49, 73 | `a0e150a7df257a30/009441c1bdcc4e8b`, 49, 73 |
| GT-lod | `47646743df22f7b0` | `4207cf25c14503fc` |
| GT-export / GT-info | `5b3b227ee250afb5` / `6744e633f182a2f8` | the same |
| `fh_r2` / `g1` | 7 / 5 passed on the new pins | 7 / 5 passed on the parent's pins |
| Knowledge fixtures | pass on the new | pass on the parent's; red on the new (seed 71077345) |
| GT-world | 1 925 lines, 0 differ from the builder's | 1 925; C-4's 1 918 all stand, plus the 7 new switch lines |
| GT-save (io and app) | `resave_gate --include-ignored` 5 passed | not run |

The app re-save records: with the one line `"volc.young_after_ice": true,` removed, each new `params.json` has exactly the parent record's length and digest (8 385, 8 314, 8 384) (`tools/removeline.py`).

## 4. Re-pinned expectations: PASS

- `fh_r2_baseline.rs`, `g1_baseline.rs`: with comments stripped only numbers and hashes changed, one for one (34 and 30 tokens). No assertion added, removed or loosened; no tolerance involved.
- The unchanged `fh_r2`/`g1` rows are (12345, 800), (404, 40075), (24601, 40075), and the census (rerun) gives 0 young volcanoes and 0 moved cells for exactly those three, and for GT-export's world.
- `layering.rs`: the four raised pins are tight; lowering each by one turns the ratchet red on all four (`tools/pins.py`). 13 passed.
- `stage_graph.rs`: `OPEN_STEPS` empty. `coast_detail`, `mrb_belts`, `gf0_geology_harness` hold the switch off (their ignored runs were not repeated).
- Knowledge fixtures: same keys; question counts 64, 63 > 64, 65.

## 5. Old project: PASS

The builder's pre-C-7 save of seed 9601 (copied; its library was not rebuilt) and the 2026-12-21 fixture, headless, under a scratch APPDATA.

- 9601: opened and saved, 40 of 41 members equal, `params.json` gains the one key. Regenerated with the switch off: 0 of 670 720 cells differ. On: 265 869 differ (5.68 % over 1 m, largest 1 609 m), towns 16 > 17.
- 2026-12-21: 50 of 51 equal, the eleven keys added; on against off 2 413 of 6 144 cells, towns 10 > 11. All numbers equal the builder's table.

## 6. The date-line test: PASS

`tools/m_dateline.py`, `cargo test -p cartalith-terrain --lib young_cones`: 9 passed; with `marks_without` on a map that does not go round, red (`young_cones.rs:265`); with a variant of my own that drops only the marks across the line, red (`:264`); 9 passed again. Source sha256 equal, `git status` and `git diff` clean.

## 7. The 9701 sheets: PASS

`tools/sheets_check.py`. Both sheets, three panel pairs: none black (at most 0.1 %) or flat (std 32 to 84); off and on differ in every pair (more than 30 of 255 in: 0.04 to 0.07 % of the whole map, 2.7 to 5.9 % close up). Each close-up was found inside the whole-map panel by correlation
(0.78 to 0.99): cells x about 510..612, y 589..655, which holds (560,633), and x 0..51, y about 116..150, which holds (8,133).

## The full suite

Not rerun. Log found outside the repository, `C:/cw/c7f_run/suite2.txt` (08:10, before the commit): `passed 7968 failed 0 ignored 259 binaries 92`, doctests 1 / 0 / 2. No file under `crates/` was newer than it when the check began.

## Not run

GT-coast, GT-trace, clippy, the builder's switch-on mutants, the ignored tests, any windowed run, timing, a device. No person has looked at the pictures.

The headless Godot runs took no window lock (`MISTAKES.md`: headless runs need none; another lane held it); the lock lines were removed from scratch copies of `save.sh` and `old_save.sh`.
