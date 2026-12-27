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

# Final check at `704d5ef5b` (2026-12-27, after rounds `f052b4b07` and `08a0ed19f`)

**PASS with notes.** No product code changed by this check. Library: debug build of the head (`15:16:59`, `cargo build` called
it fresh); mutants were built into a second copy and the source restored.

| Point | Result |
|---|---|
| 1 `homes` | no note written at home lands elsewhere; one kind of note written while away does (below) |
| 2 the two gates | both red under my own mutants |
| 3 top bar | PASS, 8 sizes; the builder's `--bar` leg on a phone needs a skip |
| 4 names | PASS, one edge: U+FFFE |
| 5 documents | match the tree; no finished row left open seen |
| 6 generation, ignored gates | unchanged; 6 and 1 passed |
| 7 full suite | 7,978 passed, 0 failed, 259 ignored, 92 binaries (`logs/suite_704d5ef5b.txt`) |

## 1. A town's first place (`tools/_v_homes_probe.gd`, `logs/walks.txt`)

20 seeds, four processes each (save, restart, reopen between worlds), away and back through two dial changes.

- Notes written at home: none wrong. With deleted notes, moved or deleted seat towns and Rename all: 236 town, 113 province
  and 35 landmass notes right, 5 detached (deleted seats), no deleted note back.
- With "Center landmasses" in both away steps: 311 town and 139 province notes right; 16 landmass notes detached and listed
  (the waiting shapes are not turned, already a row). The 9 "WRONG" landmass lines in the log are the probe's: it compares
  shapes, and the map is still turned (same rows, cell counts within 0.2 %).
- A project from an older build (the 12-21 fixture): no wrong note.
- **The wrong attachment.** Seeds 99 and 654: a town's id stands for another town while away, and the user writes a note on
  that town or its province (town `Sevjuniana` 49,122; `Saesaesilvelrest` 159,42). Home again, that note opens on
  `Hurngarngarnhaskcairn` (48,122) or `Crungarnridge` (160,40), with the home note, and nothing lists it. With the `homes`
  loop switched off in the same build, both notes of each pair are detached and listed. So the mend gets the home note back
  and takes the away note with it. It follows from one id and two notes; the builder's "a limit that was there before" is not
  quite so: before, that note was listed, not moved.
- A first run of this walk attached one file for every note, so an away note relabelled the home one; `n1`/`n0` in the log are
  the runs with a file a note.

## 2. Gates

- `a_save_from_before_the_record_keeps_its_data`: the name test taken out of `match_places` (any town within the radius) ->
  4 places wait instead of 7, red.
- `_autopopulate_probe`: road ends given as the town's index instead of its id -> `ways` differs, red (control green).

## 3. Top bar (`tools/_v_bar_probe.gd`, `logs/windows.txt`)

1000x700, 880x560, 1600x900, tablet 100/150/200 %, names: generated, 2, 13, 48 (Latin, W, CJK), 24 emoji: every button on
screen, none overlapping another or the name, the pencil opens the field. Phone (1080x2340 and 956x2030 at density 2.8125): app bar buttons and
pencil right.
The builder's `--bar` leg on a phone: 22 of 37 red, confirmed. It should skip with a reason and exit as skipped; a small mend.

## 4. Names (`tools/_v_names_probe.gd`, `tools/check_names.py`, `logs/names.txt`)

Colon, `#`, quotes, backslashes, brackets and other YAML marks read back from the front matter with PyYAML, and survive a
reopen. U+2028, U+2029, U+0085 become a space; invisible-only names are refused and the old name stays; emoji with joiners,
Devanagari and Persian joiners are kept. Edge: a name holding U+FFFE is accepted and the front matter is then not valid YAML.

# Third check, at `cbf47b3ea` (2026-12-27, after the repair `29ee10e65`)

**PASS with notes.** Walk probe `tools/_v_walk2.gd` (its own identity rule: same cell, or same or user-given name nearer than
max(3, grid width / 90) cells); `tools/batch.sh TAG SEEDS [--turn]` runs it. Logs: `walk2_`, `saves_`, `gates_`,
`gate_mutants_`, `suite_cbf47b3ea.txt`.

| What | Result |
|---|---|
| Full suite, `-j 3` | 7,979 passed, 0 failed, 259 ignored, 92 binaries; doctests 1 / 0 / 2 |
| GT-bench processor; planet; lod; export; info | `14dcc0aee843d283/45f30fd714504dc8`; `0365cfb0ff33d1c1/bc358b9650623306`; `47646743df22f7b0`; `5b3b227ee250afb5`; `6744e633f182a2f8`: all as at `704d5ef5b` |
| `regen_keep_gate` / `resave_gate`, `--ignored` | 6 passed (`gate_mutants_`, row `none`) / 1 passed (`resave_cbf47b3ea.txt`) |
| Seeds 99, 654 and 20 new, 3 rounds of 2 changes and home, a save and a new engine between | 21,543 note looks: **0 wrong, 0 unlisted**, 0 deleted notes back; conflicts and frozen towns 0 wrong |
| 6 new seeds, wrapped world, Center landmasses among the changes | 5,637 note looks: 0 wrong, 0 unlisted; 4 journey-end looks moved (below) |
| Imported Chronos events, 6 seeds | 372 looks: 0 wrong, 0 unlisted |

**Home notes off at home: 49 of 386.** 9 towns the user deleted, 40 after Auto-populate, which gives every town a new id
(the same at `704d5ef5b`; also with no dial change at all). Without Auto-populate 7 off, all deleted; dial changes only: 0 off.

**Same cell, another name (item 2).** About one attached town or province note in five, seen in a changed world, stands on a town
with another generated name (1,309 of 5,949). It is the same spot, so by the port's rule the same place. The waiting list says
nothing (0 of 1,309). The town's note list shows the file name only; the note panel's "Attached to" line shows the old name.
The `704d5ef5b` library does the same.

**Same name nearby (item 3).** Strictly closer than max(3, grid width / 90) cells: about 9 km on an 800 km map, about 440 km on a
40,000 km world. Two towns of one name in one world: none in 311 towns at 256 cells and 192 at 1024. The generator does not
forbid it.

**Gate (item 4).** Red for: an added `journeys_wait`, an extra field, a renamed town, a `homes` key, `earlier` naming a
stranger, `earlier` gone. **Green** for: `earlier` rows with another cell and name, and every row 50 times over. So of
`earlier` only its presence and its ids are held.

**Journeys (item 5).** No end followed to another town on a plain map. On one of six turned seeds (200003) two routes came home
as 3-point stubs with both ends on one town, listed until reopen as "1 unreachable leg"; the `704d5ef5b` library does the
same to journey 2 on the same save (it keeps journey 3, whose town it no longer finds). A five-journey turned case
(`_v_turnj.gd`) did not reproduce it: 30 journeys clean, both libraries. Journey rows are not listed after a reopen, as before.

**Lost against `704d5ef5b`.** Dial-only walks on 8 seeds detach about as many notes (597 town notes against 599 at home). A project
*saved* by `704d5ef5b` while away: its `homes` is not read, so 2 of its notes (seeds 99, 654) stay off at home where that
build put them back; and notes it had already put on another town stay so while away. That build never shipped.

**Saves (item 6).** The 2026-12-21, pre-substrate and legacy fixtures open, regenerate, save and reopen. `settlements.json`
18.7 kB, 27 kB at home after 40 dial changes (file about 950 kB), 30 `earlier` rows for 15 towns, at most 3 a town.

**Item 7.** Older than the branch: `926d06b9`'s own comment says `civ_delete_settlement` leaves the stored seat index stale, and
`get_provinces` hands it on there too.

**Not run:** a device, windowed forms, the builder's probes, a product-code mutant.
