# One seed, one world; and what a regenerate keeps (R1.5, 2026-12-27)

Base `8cbe0a3d6`, branch `r1.5-one-seed`. Godot 4.8, debug library. World: seed 4242, 384 x 246 cells, 800 km, all passes on.

## 1. Can the same seed give another world?

**On the processor, no.** 9 separate processes (1, 3, 8 and 16 threads; two in a window, seven headless) gave the same 33 towns and the same
height, climate, rivers, rock, borders, towns, ways and landmarks (`logs/digests.txt`), by every route: New World, New World
again, back after another seed, WORLD > Generate, Auto-populate, open and Generate. Seed 4243 differs in every field.

**Two real routes, both through a project that was open before; now closed.**

(a) A project keeps the path it was made on (`use_gpu`), and the GPU makes another world by design
(`DECISIONS.md` section 7a, Ruling HP). An open wrote that into the live table and nothing took it out again, so the next New
World was made on the opened project's path. With standard settings, after opening a project made on the GPU (the PC's default
until 2026-11-23), seed 4242 gave 30 towns on other land; the first field that differs is the height. The other way round too.

| 4242, New World | before | after |
|---|---|---|
| GPU off, after opening a GPU project | 30 towns, height `1ff9d4c6` | 33, `22e7b884`, as without the open |
| GPU on, after opening a processor project | 33, `22e7b884` | 30, `1ff9d4c6`, as without the open |

(b) Over a project from before the lake water balance, the New World form shows that box on. Unticking it wrote the value the
project already had, which was taken for an undo and not kept: Create made the world with the balance on, against the form (from
`3b080f966`, 2026-12-24; `_newworld_rules_probe` was red on it).

Fixes. (a) `params::DEVICE_CHOICE`. `restore_new_world_rules` gives a new world the user's own choice for the GPU as it does for the
generation rules; the New World form names the change, and a run that fails puts it back. A project generated again keeps its
own path. Two more of the same kind: the refusal over the video memory limit now asks the path the new world will use
(`EngineBridge.generate`), and "Reset generation parameters" no longer switches the preference off until the next start
(`WorldGen::reset_params`). (b) `WorldGen::choose_new_world_rule`, called by the form. No generation code changed.

**One race in the labels, mended.** With Names off, a label run that still waited for the markers' table came after the switch had
cleared the labels, so the world had 36 labels or none by which came first (since 2026-11-30).
`CartographyWorkspace.clear_generated_labels` now ends a waiting run.

**Not faults.** New World takes over the size and the settings of the open project, on purpose: the form shows the size, the WORLD
dock the dials. Ids of
towns are never dealt twice, so Auto-populate gives the same towns new ids, and the tombs other founders
(`raised_kinds.rs::founder_name` draws by the city's id). The landmark list is empty after a Generate until its pass runs.

**The "40 to 45 towns" were the probe's.** `_autopopulate_probe` called `SpinBox.apply()` right after it had set the seed and the
size, which reads the old text back: four runs had the seeds 916429, 511246, 167919 and 981580 at 2 048 cells
(since `99566ee5c`, 2026-11-12). It now checks the world it got, and leaves out what follows an id.
`_newworld_sync_probe` had the same lines.

## 2. Can a regenerate lose the user's work?

`regen_keep_gate.rs` had two reds and `_regenkeep_probe` one. Built at the suspects and their parents:

| Red | Turned red by | Verdict |
|---|---|---|
| `a_dial_moved_and_put_back_loses_nothing` | `975861b36` (the ground follows the climate) | **a real loss, small; fixed.** With the dial back, province 1 was 8 and landmass 1 was 2, so the notes on them stayed off, though the text was kept |
| `a_save_from_before_the_record_keeps_its_data` | `805a023f6` (the causal tail) | outdated: nothing is lost. The fixes move the old ground, some named places wait and are told. With the fixes off the rows are the old three, and the test holds both |
| "no false frozen-town warning on open" | `64db2f4aa` (town rules 31; now 32) | outdated: the fixture's town is of rules 30, so the warning is true. The step now asks that it is given exactly then |

Fix: a region that a note names and the new world does not have is written down with its number and what it is known by (a
province's seat, a landmass' shape), also in the save, and gets the number back when it returns: `regen_keep::AwayRegions`. A
recompute and Auto-populate leave those numbers alone, and now also keep the number of a landmass that did not change.

**Left, told in `OUTSTANDING_WORK.md`:** a region whose shape really changed stays off; two landmasses whose coasts both moved
can swap numbers at a recompute; a picked journey with a point its mode never could cross loses its middle stops.

## 3. What was run

| What | Result |
|---|---|
| `_oneseed_probe` on the base, GPU off / on | 3 reds (10; 11 twice) / 3 reds (08, 10, the reset) |
| the same on this branch | 0 / 0 |
| `_regenkeep_probe`, then `regen_keep_gate` | 0 reds; 6 passed |
| `_regenkeep_cases_probe` | 0 reds. It had 7 on the base: old expectations, green on the base's checks once the refactor's ground fixes are off; mended |
| `_newworld_rules_probe` | 0 of 182. It had 10 on the base and hung: 2 are route (b), the rest old expectations; mended |
| `_autopopulate_probe`, desktop / tablet | 0 of 96 / 0 of 101 |
| `_newworld_sync_probe`, desktop / phone | 0 / 0 |
| `_resavefix_probe`, then `resave_gate --ignored` (old saves written again) | 1 passed, no byte differs from the record |
| Mutants (`tools/mutants.py`, `logs/mutants.txt`) | 21 of 21 killed. In probes: `apply()` put back, red; the label fix out, red (the probe forces the order); the form's call out, 5 reds |
| GT-bench, GT-bench planet, GT-lod | unchanged: `14dcc0aee843d283/45f30fd714504dc8`, `0365cfb0ff33d1c1/bc358b9650623306`, `47646743df22f7b0` |
| `par_test.py` | 7,973 passed, 0 failed, 259 ignored |

Not run: a device; a map of 2 048 cells through all routes. The tablet and phone forms of the rules probe and the phone form of
the Auto-populate probe came with the join (section 4).

## 4. Joined with `r1.5-merge14` (small shell batch d, the world rename)

Both lanes had mended the same two faults. One mend of each is left:

- **Lake water balance:** the one here, `WorldGen::choose_new_world_rule`. Batch d's way (`_lake_choice` in the form, sent as
  `request["lake_balance"]` and written in `EngineBridge.generate`) is out. What it also covered needs no code of its own: a
  window built again for another form reads the choice from the engine, and the notice and the hint are lists of what differs, which
  the balance then does not. `_newworld_rules_probe` now asks for all three, and turns the screen round on the tablet and phone.
- **Names off:** batch d's. It ends the waiting run too, and also reads the label sizes again, which that run would have done.

The typed world name and the regions that wait live in two members of the save and do not meet in the code. The keep probe now
types a name, and has a leg that saves while the dial is away, opens that save and puts the dial back; the gate holds it to
the world before, as it does the leg without a save.

The four pins raised here fit the joined tree. Seven others in `layering.rs` were 60 lines above the count since before both
lanes; they are lowered to it.

| What, on the joined tree | Result |
|---|---|
| `_newworld_rules_probe` desktop / tablet / phone | 0 of 198 / 200 / 200 |
| `_autopopulate_probe` desktop / tablet / phone | 0 of 96 / 0 of 101 / 0 of 101 |
| `_newworld_sync_probe` desktop / tablet / phone | 0 of 133 each |
| `_rename_world_probe` desktop / tablet / phone; `_worldname_probe` | 0 of 73 / 73 / 80; pass |
| `_nwlook_probe` shrink desktop / tablet / phone; `_newworld_items_probe` | 0 of 12 each; 0 of 70 |
| `_oneseed_probe`, GPU off / on; `_regenkeep_cases_probe` | 0 / 0; 0 |
| `_regenkeep_probe` and `regen_keep_gate`; `_resavefix_probe` and `resave_gate` | 0 and 6 passed; 0 and 1 passed |
| Mutants (`tools/mut_j.py`; the form's call) | 2 of 2 killed, control green; the call out, on the tablet: 11 of 200 red, each new check among them |
| GT-bench, planet, GT-lod | unchanged, the values above |
| `par_test.py` | 7,975 passed, 0 failed, 259 ignored |

## 5. After the independent check (`../refactor-r1.5-one-seed-verify-2026-12-27/`)

**1. Which places wait in the old save is pinned again.** `a_save_from_before_the_record_keeps_its_data` holds the seven by id and
name (`WAITING_IN_THE_OLD_SAVE`, with the reason and with the changes that brought them), the whole report in its order, every
old place on the map or in the list, and no waiting place on whose cell a settlement stands.

**2. The probes compare again which towns a road joins,** by the towns' cells and names (`_autopopulate_probe`, `_oneseed_probe`).

**3. Seed 99: the ground was the same as before, so it was a fault. Mended.** Not in `AwayRegions` but in what it leans on, the
town's id. Town 2 stood at (48,122). At +25 degrees it was found by its name one cell on, at (49,122); at -25 another town
stood on that cell and took the id 2 by the cell. Back home nothing said any more that (48,122) had been town 2: it got the id 108, and
province 2 was not known. Now the place where a named town was first named is kept once its id has moved on
(`PlaceRecord::homes`, `homes` in the save; replaced in section 7), and the town goes back to it before any other rule. Both the cell and the
generated name must be the same. It does not when the town that has the cell by now is itself named or edited, nor when it carries an
edit itself, because that may have been made on the other town: then it waits and is told, as before.

| Away and back | before | after |
|---|---|---|
| The check's own probe, six seeds, 36 returns | one note off (seed 99) | none off, none wrong |
| `_os_walk_probe.gd`: 48 seeds, each through three random climates and sea levels and home; the seat's cell and name, the landmass' shape and the ground's hash compared | not run | 408 of 408 notes right, none wrong, the ground the same 48 of 48 |
| the same with every second seat renamed first | not run | 406 right, none wrong, 2 wait with their edit |

**What this got wrong** (found by the final check; mended in section 7): a note is filed by the id, so one written while the id
stood for the other town went home with it, onto a town it was not written on. Before this mend that note was detached and listed.

**4. The log of the 7,975 is gone** (deleted with the scratch folder). Its first line read: `par_test: OK passed 7975 failed 0
ignored 259 binaries 92 wall 576s (workers 3, threads 3/6) doctests 1 passed / 0 failed / 2 ignored (19 runs)`.

Mutants (`tools/mut_h.py`, `logs/mutants.txt`): 15 of 15 in the unit tests; 4 of 4 through the app: one more place waits, a
waiting place not reported, a place neither on the map nor waiting (the gate), a road that joins another town (the probe).

## 6. Joined with `r1.5-merge14` at `3f0443974` (the bar refit and the names after their check)

No conflict; one Lake water balance mend and one Names-off mend are left, as in section 4. The pins in `layering.rs` are exact (141,661).

| What, on this tree, with a library built from it | Result |
|---|---|
| `layering` | 13 passed |
| `_regenkeep_probe`, then `regen_keep_gate` | 0; 6 passed |
| `_newworld_rules_probe` desktop | 0 of 198 |
| `_rename_world_probe` desktop / tablet / phone | 0 of 73 / 73 / 80 |
| the same, `--bar`: 1600x900, 1000x700, 880x560; tablet at 100, 150 and 200 % | 0 of 41, 38, 38; 0 of 37, 34, 34 |
| `_oneseed_probe` (before the join) | 0 |
| Unit tests of the regenerate, the names, the print sheet, the timelines | 134 and 29 passed |
| GT-bench, processor | unchanged: `14dcc0aee843d283/45f30fd714504dc8`, 46 towns, 67 roads |

The bar leg is for the desktop and the tablet: a phone has no menu bar, so there it finds no button and is red (22 of 37) by what it
asks. The phone's own check, the pill with a name of 48 letters, is in the routes above. Log: `logs/join_3f0443974.txt`.

Not run here: the full suite (the independent checker runs it on this commit), a device.

## 7. A note never opens on another place (after the final check)

**The fault.** The final check wrote notes while the dial was away. On seeds 99 and 654 a town's id stood for another town by then, and
back home the note written on that one opened on the first: 1 and 2 cells off, another name, not listed. Section 5's mend did that.

**The cause, and the mend at the root: one id is never dealt to two towns.** Two places are the same when they have the same cell, or the same
generated name within the planner's stop radius. A chain of such steps leads anywhere: (48,122) "Hurngarn...", its name on (49,122),
then that cell under the name "Sevjuniana". So a town that carries an edit, or that something names, now keeps **every** place it has stood at
(`PlaceRecord::earlier`, `earlier` in the save; `homes` is gone, it never shipped), and its id goes only to a place that is the same as each of
them (`regen_keep::match_places`). Any other town gets an id of its own, and so do its province and the notes on both. The first one waits, its
notes detached and listed, and is found again at home by cell and name. A record with every note was not needed: whatever was
written on the id, in any of those worlds, still stands on the place it was written on. Unnamed towns are matched as before.

Whether it could go wrong in this way, kind by kind:

| Filed by | Kind | Could it? |
|---|---|---|
| the town's id | notes, map pictures, timeline decisions, imported events, conflicts, frozen town layouts and the pins in them, the user's edits, recorded years, removed roads | **yes, all**; closed by the one rule |
| the seat's town id | provinces: all of the same, their given names, conflicts on a province | **yes**, through the seat; closed by the same rule |
| the province's number | the same, after a recompute | **yes**: a province that a recompute, Auto-populate or a border redraw took off the map was forgotten, and the pass after it could give its number away. It waits now (`keep_province_ids`) |
| the landmass' number | notes, pictures, timeline entries | not at a regenerate (known by its exact shape). **Yes at a recompute**: two whose shores were both sculpted could swap numbers (an open row, closed). A moved shore is recognised when only one pair is alike (a quarter in cells and in each bound, a judgement); otherwise the number waits (`keep_landmass_ids`) |
| points | journeys | **yes, though no id is in them:** a route is laid again to the town of the same id, so it followed the id to the other town, and one whose town was away was taken for the town now on that cell. Its ends count as naming their towns now, and an end that waits is on record (`PlaceRecord::awaited`, `journeys_wait` in the save) |
| points or their own words | map pins, points of interest, icons, hand-drawn routes and ways; label edits (kind, name, cell) | no |

**A detached note is always listed.** The waiting list left notes out until a regenerate had run in the session: after a reopen, or a recompute
alone, a detached note was nowhere to be seen. It lists them always now (`regenerate_unfitted`).

**Two things that the gate found in this round's first form.** `regen_keep_gate` had two reds. A recompute wrote down every region it took
off, a regenerate only those that something names, so a regenerate that changed nothing changed the save. Nothing can come to name a region that is
not on the map, so the save writes only the named ones (`WorldGen::named_regions_away`). The other was the gate's own expectation: after a dial
moved and put back, the save now holds `earlier`, which is the record this mend rests on. The gate still compares everything else, and
asks of `earlier` that it is there and names only towns of the user's world.

| Check | Before (`704d5ef5b`) | Now |
|---|---|---|
| The final check's own probe, seeds 99 and 654 | 4 notes on another town or province | none |
| the same on 20 seeds, notes that open on another cell | 4 | 0 |
| `_os_notes_walk_probe.gd`: 48 seeds, up to five worlds each; notes written, edited and deleted in every one, towns renamed and deleted, recompute or Auto-populate in between, a province's seat deleted twice in a row, a save and a new engine before each | 171 wrong, 5,333 detached and not listed, 4 home notes off, of 38,925 looks | 0, 0 and 0 of 38,925 |
| `_os_journey_probe.gd`: seed 99, a journey to that town | 4 of 18 red | 0 |
| Seed walk of section 5, plain / with every second seat renamed | 408 right / 406 right, 2 wait | 408 right / 408 right |

"The same place" is the rule above, so a note stays when its town's cell has another generated name in the next world. The final check's
probe prints those as "WRONG ... 0 cells apart" (94 and 46 lines on its 20 seeds, as many as before); they are the town on that very cell.
The cost: a town that something names is held to more places the more worlds it goes through, so a note comes off sooner when a dial is moved far
and often. It is listed, and it is back when the world is.

**Small ones.** U+FFFE and U+FFFF, the two characters beside the control characters that YAML forbids, are taken out of a typed world name, and an
older name that holds one is written with a space (`naming::unprintable`). `_rename_world_probe -- --bar` on a phone says why it skips, exit 0.

| What, on this tree, with a library built from it | Result |
|---|---|
| `_regenkeep_probe`, then `regen_keep_gate` | 0; 6 passed |
| `_resavefix_probe`, then `resave_gate` | 0; 1 passed |
| `_regenkeep_cases_probe` | 0 reds |
| `layering` | 13 passed; the pins are exact (141,818) |
| All tests of `cartalith-civ` and `cartalith-godot` | 4,260 passed, 0 failed, 241 ignored |
| GT-bench, processor; planet | unchanged: `14dcc0aee843d283/45f30fd714504dc8`; `0365cfb0ff33d1c1/bc358b9650623306` |
| `_regenflow_probe`, desktop | 0 of 560 |
| `_autopopulate_probe`, desktop | 0 of 97 |
| `_rename_world_probe`, desktop; the same with `--bar`; `--bar` on the phone | 0 of 73; 0 of 41; SKIPPED with the reason, exit 0 |

Mutants (`tools/mut_r.py`, `logs/mutants_round4.txt`, on the final sources): 29 of 29 in the unit tests, 10 of 10 through the app (the walk with 12 seeds,
the journey probe, the keep gate).

The runs' last lines: `logs/runs_round4.txt`. Not run: the full suite (the coordinator runs it at the merge), a device, the phone and tablet forms but for `--bar`.

## 8. How to run

`_oneseed_probe.gd` (its header) makes the worlds; `tools/digest.py DIR/*.ctl` prints a digest a field. `tools/run.py` starts one
Godot with a scratch APPDATA; `tools/rk.sh` runs the keep probe for the gate; `tools/bis.sh` built the suspects;
`tools/mutants.py apply | run | restore`; `tools/mut_j.py` for the joined tree, `tools/mut_h.py unit | app` for section 5 (of the form that section 7
replaced, so it no longer applies);
`tools/mut_r.py unit | app` for section 7; `tools/_os_*_probe.gd` go beside `project.godot`. The paths in them are this lane's.
