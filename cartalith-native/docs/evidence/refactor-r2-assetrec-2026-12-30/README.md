# The asset library's record survives an open and a save (2026-12-30, branch `r2-assetrec`)

The data loss PT-2 found (`refactor-r2-pt-2026-12-30/`): open a project on a device that has none of its library's
pictures, save it, and `library/assets.json` is gone. Base `fef869a3d`. No plan step, no change to the file format.

## The cause

A save wrote the **device's** library as the project's record. The project's record names pictures; the pictures are the
device's (Ruling FR), and a save embeds only those its world places (Ruling GW). So the open made the slots with nothing
in them, and the save wrote what stood there: with no picture on the device no document at all (the reference writes none
for an empty library), with some of them a document without the others. It was never only the case of the row: **every
item whose picture is not here lost its record at the next save**, and the device's own values for a slot went into the
project.

## What changed

* `crates/cartalith-assets/src/held_record.rs` (new): the open project's record (`HeldRecord`), kept beside the library
  and never in it, and `document`, which lays it over the library's record at every save. Its head says what a save writes.
* `cartalith-godot`: `world_art.rs` `hold` and `document` lend it the session's pictures; `project_bridge.rs` holds the
  record in `project_open` and again in `asset_library_restore_document`, writes the document through it, and writes the
  project's embedded pictures that did not go into the library back out; `asset_bridge.rs` tells it of a rename, a deletion
  and a clear (the two copies of the picture re-keying in `batch_rename` and `pin_update` became one function);
  `lib.rs` `load_save` and `absorb` drop it, `regen_bridge.rs` carries it over a Generate that keeps the user's data.
* Every save goes through `project_engine_built_documents`, so an autosave, a recovery save and Save As write the same.

## What holds, before and after

"Lost" is what the next save lacked.

| # | Case | Before | Now |
|---|---|---|---|
| 1 | None of the pictures here | the whole document lost | the project's own text, byte for byte, at every save |
| 2 | Some here, some not | the missing items' records lost, their neighbours stayed | they stay, after those that are here (`img`, which only tells items apart, is numbered anew). Import the picture again, under its name or with its key: one item, with the values the user gives it |
| 3 | The device has the slot under another rule, tags, scale, or has a pack name of its own | the device's values went into the project | the project keeps its own, field by field; what the user changes after the open is written. The device's library is not changed by it |
| 4 | All here, and the library says the same | the library's text | the same bytes |
| 5 | Two projects after each other | the first one's empty slots and collections, which the open leaves in the device's library, were written into the second if the device held any picture | left out, unless the user touches them; slots of the device that hold a picture are written as before |
| 6 | A new world or an imported heightmap after an open | the record did not reach it. **Found on the way:** an imported world took the outgoing project's unknown files along (`carried_foreign`) | neither does |
| 7 | The user deletes an item, a slot or a built-in slot's contents, or clears the library | deleted | deleted; a rename takes the missing pictures' records along; a clear leaves what this build could not show |
| 8 | A project of a newer app | unknown fields, families and second records of a slot lost; a document of another shape lost | all kept; the document written back as it was, with its embedded pictures |
| 9 | An embedded picture the device did not take (its own pin stands there, or the picture is damaged) | record and picture lost | both stay |
| 10 | A Generate that keeps the user's data | lost, as in 1 | kept |

**What it cannot do.** Something the user deletes while the project is closed looks like something this device never had:
its record stays in the project. A value the user sets back to what the device had at the open reads as not edited. A
`library/assets.json` that is no JSON at all is still left out at the open, with a warning.

## Questions for the owner

1. **Where the device and the project differ, whose value goes into the project?** Now the project's, until the user
   changes it with the project open: nothing it held is lost. The other answer: a slot tagged anew while the project was
   closed goes into it at the next save, as it did.
2. **Should an open go on filling the device's library** with the project's empty slots, collections and blank details
   (Ruling FR)? Not changed. A save no longer needs it, and the slots pile up over many projects.

Found, not changed: a blank pack licence is read as CC0 at an open, by the device's library and, when all is here, by the
next save (the reference does so too, and case 4 is to stay byte for byte). Where the project's record is written, a blank
one stays blank.

## Proof

From `cartalith-native/`, `CARGO_TARGET_DIR` set to the tree's own target; `<copy>` and `<parent copy>` made by
`refactor-rr-2026-12-28/gui/make_copy.sh` from this tree and from `fef869a3d`.

* **12 Rust tests**: 9 in `held_record.rs` (cases 1 to 5, 7 to 9, and that a record is found under the uid the merge files it
  under) and 3 in `world_art.rs` for the session's part (rename, delete, clear; a ground candidate with a missing picture;
  embedded pictures that were not taken). The parent has no such functions, so "red on the parent" is the mutant
  `nothing-held`, which writes what the parent wrote: 10 of the 12 are red. The other two hold what must not change: the
  uid rule, and case 4.
* **The probe**, `_resavefix_probe.gd --elsewhere <archive>` (new): the populated project opened on a device without its
  pictures, saved twice, a Generate with the keep, a newer app's record with a refused picture, a record this build cannot
  read, a plain load, a new world, an imported heightmap. Here 35 checks green; **on the parent's library 6 red**: the
  record after each save and after the Generate, the later record and its picture (twice), the imported world. The gate
  `populated` runs this leg now, on the step's side.
* **58 mutants, all red**: `python -I mutants.py <target> <scratch> <copy>` (49 by the Rust tests, 9 by the probe; output in
  `mutants.txt`, about 8 min; it leaves a build with the switches in `<copy>` and the target, so build again after it). An
  earlier run was worth nothing: one mutant was always on, so everything read red, its own control run included. With that
  mended seven mutants lived; the tests that catch them were added, and one of them showed that a slot the user puts into
  a collection was left out (mended).

| Gate | Result |
|---|---|
| `rr_gates.py <out> names layer lint par save has android surface --parent fef869a3d --surface-list surface.list` | 8 of 8 OK. `par` is the whole suite: **7,406 passed, 0 failed, 226 ignored** (7,394 and these 12; `names`: none gone), doctests 1 passed |
| `rr_gates.py <out> func save-app populated keep --proj <copy>/godot-project --parent-proj <parent copy>/godot-project` | 4 of 4 OK: `populated` compares 66, 65 and 20 members with the parent's, each also after an open and a save; `keep` 12 cells |
| `_assetstore_probe` (five phases), desktop, tablet, phone | 47 checks each, green |
| `_custompins_probe` | phone 104 green; desktop 5 of 102 red and tablet 1 of 104 red, **line for line as on the parent** |
| `_albatch_probe` desktop, phone; `_assetmove_probe` on the three forms; `_assetsearch_probe`; `_libexit_probe` | 13, 14; 25 each; 13; 3 and 2: green |
| Screen cells `fgui2_walk` desktop, tablet, phone (the cells that open the library's window) against `rr_ref/gui2` | 3 of 3 PASS; they hold check lines, no pictures |
| `--check-only` on `_resavefix_probe.gd` and `shell/app.gd` | no parse error |

**The ratchet.** The logic went into `cartalith-assets`, which has no Godot; three files of `cartalith-godot` grew by the
calls and by the tests of the session's part, and their pins in `layering.rs` are raised with the reason beside them
(`asset_bridge.rs` +25, `regen_bridge.rs` +1, `world_art.rs` +101, most of it tests).

**Not run:** a device; an open and a save through the shell's own dialogs on the tablet and the phone (the probe calls the
functions the shell calls; the shell's code did not change, but for a comment).

## Independent check (2026-12-30): FAIL, two faults to mend before the merge

Checked on `6967a7561` (the mend joined with the working branch) against `e70ec6e50`. The loss itself is mended: no record
lost, nothing of one project in the device's library or, but for finding 4, in another project. But what the user takes
away or renames can stay in the project's record. The parent does not do that.

`check_faults.gd` (`godot --headless --path <project copy> --script <it> -- --out <empty folder>`, scratch APPDATA) prints
A, B and C on either build.

| | Finding | This build | The parent |
|---|---|---|---|
| **A** | **What the user deletes comes back.** The project's picture is not here; the user imports it again and, in the same session, deletes, replaces, renames or moves it | the record is written again beside the user's: delete: `hill1` still there; replace: `better`, `hill1`; rename: `Village_01`, `hill1`; move: in both slots | right for that picture |
| **B** | **Ghost records on one device.** All pictures are here; their names are changed (Batch rename; a move to another slot does the same) while another world is open; the project is opened and saved | 2 pictures, then 4, 6, 8 records after three such rounds, without an end. The library shows 2, so the user can take the others away only by emptying the slot | always 2 |
| **C** | A record this build cannot read (another shape) is written back whole, so what the user adds to the library with that project open gets no record; a placed pin's picture is in the file, but another device takes nothing from it | the odd document alone | the user's record; the odd one is lost |

* **A**, the cause: `HeldSlot::merged` takes a picture that was brought back out of `absent` only for the one save, never
  for good (`&self`), so once it is gone from the library it reads as missing again. It contradicts rows 2 and 7. It does
  not need a save in between. A picture that was here at the open, or came back in an earlier session, is deleted for good.
* **B**, the cause: an item without a key is found by its name only, so a renamed one reads as another picture. The first
  limit above speaks of deletion alone; and such a project, with all its pictures here, is no longer saved as the parent
  saves it (case 4).
* **C** is a choice more than a fault (either record could be lost), but it is a limit and is not stated.

Smaller:

4. **Row 6 holds only on a device without a picture.** With one, a New World after an open still takes the project's empty
   slot, collection and pack name into its save, as on the parent (`merge_library_file` leaves them in the library). The
   second question above decides it.
5. **Row 5, collections:** a second project can get the first one's collection, which then names a slot the file does not
   hold. The parent wrote the slot too. Harmless at the open.
6. **Case 4 is not always the same bytes:** a record that writes whole numbers (`1`, not `1.0`), or a blank licence, keeps its
   own text at the first save. The values are the same, and the second save changes nothing more.

**The three limits the README states are true**, each tried. More: B, C, and "deleted while the project is closed" also
covers a picture that was renamed or moved.

**What was done**

* **Random walks** with a model of their own (40 steps, two devices with their stores on disk: opens of five kinds of project,
  saves, Save As, autosave, New World, imported map, Generate with the keep, failed opens, the user's edits, a restart;
  every save made twice and the device's library compared): 300 walks with 1,031 saves, none bad, but there the Generate was
  refused; 120 of them again with 69 real ones, 410 saves, none bad. 50 more that import again and then delete, rename or move: 117
  saves, 19 bad, all A; the same without that step: none. On the parent the model calls 309 faults in 171 saves.
* **Failed opens** (rubbish, cut off, missing, a refused version): the open project's record stays. Cancel on the older-land
  card makes no engine call. A Generate forced to fail at `replay` and at `settle`: the record is back after the next one.
* **Every way a world is replaced**, by reading and by the walks: `load_save`, `project_open`, `absorb` (New World,
  heightmap, region cut-out), the Generate with the keep, `close_world`: each drops or sets the record.
* **Bytes:** a project whose pictures are all here, placed or not, and eight old saves without a record: every member equal to
  the parent's, and to a second open and save. Projects saved by this build open in the parent's; there it loses what it always lost.
* **Two devices** A, B, A: the same document each time, but for a blank licence that becomes CC0.
* **The probe's new leg:** 35 green here, 29 green and 6 red on the parent, the six named above. `populated` does compare.
* **The pins** are exact: each one lower turns `layering` red by one line. The reasons stand beside them.
* **`_custompins_probe`:** desktop 5 of 102 red, tablet 1 of 104 red, the same lines on both builds. True as stated.

**Eight mutants of the check's own** (control green; the Rust tests and the probe, as in `mutants.py`):

| Mutant | |
|---|---|
| a deleted slot keeps its own record, less the missing pictures | red |
| every item is compared with the first one's hash | red |
| a slot the device does not know is written as an ordinary one | red (probe) |
| **a project without a record is held as `""`, not `{}`** | **green**, and it loses every record of what the user adds to such a project |
| **the record is held before its pictures are restored** | **green**; a deleted pin comes back |
| **the save is not told which slots the world places** | **green**; a placed pin's picture is in the file, its record does not name it |
| a slot with no missing picture counts as missing one (an emptied ground candidate stays) | green; small |
| the order of the pictures the device refused and the library's | green; no difference found |

The walks catch the three in bold: tests are due for them, all in `project_bridge.rs`.

**Gates** on `6967a7561`: `names layer lint par save has android surface` 8 of 8, `func save-app populated keep` 4 of 4,
`gold` 1 of 1. The suite: **7,407 passed, 0 failed, 226 ignored**. The records of `par` and `gold` are written anew.

**Not run:** a device; the shell's own dialogs; the phone's `_custompins_probe`; the builder's 58 mutants again; the region
cut-out (read only).
