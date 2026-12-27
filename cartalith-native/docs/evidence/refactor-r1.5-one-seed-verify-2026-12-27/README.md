# Independent check: one seed, one world (`063d66d39` against `53611711a`, 2026-12-27)

No product code changed by this check. Libraries: head debug `13:44` (the head commit is `13:45`; `cargo build` called it
fresh), base and two-fix mutant built by me from scratch copies. Own probes: `tools/` (scratch, run under a scratch APPDATA).

| Point | Verdict |
|---|---|
| 1 diff, assertions | PASS with notes |
| 2 the 40 to 45 towns | PASS |
| 3 GPU choice | PASS |
| 4 regions that return | PASS with notes; no note on a wrong region |
| 5 typed world name | PASS |
| 6 reruns, mutants | PASS; builder's suite log not found |

## 1. The diff

Behaviour changes: a new world takes the user's GPU choice (also the video-memory refusal); a parameter reset keeps it; a
box ticked on the New World form counts; batch d's `lake_balance` request key is gone; noted provinces and landmasses that
go away keep their ids (new save members `away_provinces`, `away_landmasses`); a recompute and Auto-populate keep them and an
unchanged landmass's number; a noted province's seat town keeps its id too. No generation code is changed. The Names-off fix
is in the base, not in this diff (this diff adds its probe leg only).

Gates:
- `regen_keep_gate`, old save: **looser.** With the fixes on, any number of places may wait; only "one row each" is held.
  Here 7 rows. The exact old rows are still held with the fixes off. The town warning leg is as strict as before.
- `_autopopulate_probe`: ids and tomb founders left out; so is which two towns a road joins (`town_a`, `town_b`).
- `_regenkeep_cases_probe`: the landmass leg now lets province rows stand beside the landmass ones; each row's words held.
- `_newworld_rules_probe`: stricter. `_regenkeep_probe`: additions; its fix list equals `params::R15_FIXES`.
- `layering.rs`: the seven lowered pins equal the counts now. Four pins were raised (+10, +26, +41, +91), with comments.
- Wording: the New World notice calls the GPU choice one of the "current generation rules".

## 2. The towns

Base probe, seed and size logged, 3 runs: seeds **733758, 449498, 323611 at 2 048 cells** (asked 4242 at 192); 43, 46, 45
towns. Mended probe, seed 4242, 4 processes: identical digests (8 towns at 192). All legs on desktop: 96 checks, 0 failed.

## 3. GPU choice (shell; Preferences row and Create pressed by their signals, not a pointer)

| World of 4242 | Digest (ground) |
|---|---|
| processor, fresh / after a GPU project | `512d5b58` / `512d5b58` |
| GPU on, fresh / after a processor project | `25aed0f9` / `25aed0f9` |

Regenerate keeps each project's path; a failed heightmap import, a cancelled unsaved-world card and a memory refusal leave the
open project's path; off then on over a GPU project gives a GPU world. All checks held.

## 4. Regions

Six worlds (seeds 24601, 7, 4242, 99, 11, 31415), a note on every province and landmass, a process restart while away: dial
straight back; a second sea or climate change; recompute; Auto-populate; sea, recompute and Auto-populate chained. **No note
opened on another province or landmass at any step.** All came back, except:
- seed 99, climate +25, then -25, then back: the note on province 2 stays off and is listed. Its seat town returns under a new
  id (108, not 2); the waiting record of town 2 stands one cell away (49,122, not 48,122), the likely cause. Town matching is older
  than this change; the base gives none of these ids back.

The base library opens a new save and ignores the two members (its re-save drops them). The committed older save opens;
notes written after its first regenerate survive away and back. Not tried: deleting or adding a note while away,
"Center landmasses" while away (listed as left), a sculpt then recompute.

## 5 and 6

Typed name: kept over two same-seed regenerates and a reopen (shell), and at every step of section 4; a New World does not
take it. `regen_keep_gate --ignored` 6 passed; `resave_gate --ignored` 1 passed; `_regenkeep_probe` and
`_regenkeep_cases_probe` PASS; `_oneseed_probe` 0 fails with GPU off and on; `_newworld_rules_probe` 0 of 198 / 200 / 200
(desktop, tablet, phone); `layering` 13, `params_mapping` 68, `--lib regen` 42 passed. GT-bench CPU
`14dcc0aee843d283/45f30fd714504dc8`, planet `0365cfb0ff33d1c1/bc358b9650623306`, GT-lod `47646743df22f7b0`.

Red when reverted: GPU choice (`restore_new_world_rules` without it): shell probe 3 fails, `params_mapping` 1; the away record:
`a_named_region_gets_its_id_back_after_worlds_without_it` fails and the away probe loses 6 of 7 provinces; the form's call:
`_newworld_rules_probe` 9 fails.

Full suite not rerun. The claimed 7,975 passed: **no log of it found** under `C:/cw` (the one suite log there is from 06:34,
before this branch head); only the builder's README states it.
