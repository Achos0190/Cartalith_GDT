# The asset library's record survives an open and a save (2026-12-30, branch `r2-assetrec`)

The data loss PT-2 found (`refactor-r2-pt-2026-12-30/`): open a project on a device that has none of its library's
pictures, save it, and `library/assets.json` is gone. Base `fef869a3d`, since joined with `e70ec6e50`. No plan step, no
change to the file format. **State:** built, checked twice (FAIL each time), **mended after the second check** ("After the
second check", last); that state has not been checked again. The parts before "Independent check" say what holds now.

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
  Each picture the project names is matched with one of the library's **once and for good**, at the open or when it comes in.
* `library.rs`: a library's picture remembers what it was called before and where it stood (`LibraryItem::former`). That is
  the device's own: its store (`index.json`, a field an older build reads past) has it, a project and a pack never do.
* `cartalith-godot`: `world_art.rs` `hold` and `document` lend it the session's pictures; `project_bridge.rs` holds the
  record in `project_open` and again in `asset_library_restore_document`, writes the document through it, and writes the
  project's embedded pictures that did not go into the library back out; `asset_bridge.rs` tells it of every picture that
  comes in (`add_picture`, the one way), of a move, an undo, a rename, a deletion and a clear; `lib.rs` `load_save` and
  `absorb` replace it by that of a project without a record, `regen_bridge.rs` carries it over a Generate that keeps the
  user's data, and gives it back to the library when that Generate fails.
* The shell: the Undo of a REFINE verb says that it is one (`as_remove_item`'s third argument), and a save that kept a
  record of another version says once that the user's pictures are not in it (`app.gd` `_write_project`).
* Every save goes through `project_engine_built_documents`, so an autosave, a recovery save and Save As write the same.

## What holds, before and after

"Lost" is what the next save lacked.

| # | Case | Before | Now |
|---|---|---|---|
| 1 | None of the pictures here | the whole document lost | the project's own text, byte for byte, at every save |
| 2 | Some here, some not | the missing items' records lost, their neighbours stayed | they stay, after those that are here (`img`, which only tells items apart, is numbered anew). Bring the picture back, under its name or with its key: it is that item from then on, one record, and what the user then does with it (delete, replace, rename, move) counts, in that session and later |
| 3 | The device has the slot under another rule, tags, scale, or has a pack name of its own | the device's values went into the project | the project keeps its own, field by field; what the user changes after the open is written. The device's library is not changed by it |
| 4 | All here, and the library says the same | the library's text | the same bytes |
| 5 | Two projects after each other | the first one's empty slots and collections, which the open leaves in the device's library, were written into the second if the device held any picture | left out, unless the user touches them; slots of the device that hold a picture are written as before. A leftover collection keeps only slots that are in the file, and goes when none is |
| 6 | A new world or an imported heightmap after an open | the record did not reach it. **Found on the way:** an imported world took the outgoing project's unknown files along (`carried_foreign`) | neither does, and with a picture on the device its empty slots and its collections do not either. The pack's name, author and licence, and the tags and rule of a slot that holds a picture, are the device's by then and go along, as before (question 2) |
| 7 | The user deletes an item, a slot or a built-in slot's contents, or clears the library | deleted | deleted, also a picture that was brought back; a rename takes the missing pictures' records along; a clear leaves what this build could not show. The Undo of a REFINE verb is no deletion: what was missing before it is missing again |
| 8 | A project of a newer app | unknown fields, families and second records of a slot lost; a document of another shape lost | all kept; the document written back as it was, with its embedded pictures. **What the user adds then has no record** (below) |
| 9 | An embedded picture the device did not take (its own pin stands there, or the picture is damaged) | record and picture lost | both stay |
| 10 | A Generate that keeps the user's data | lost, as in 1 | kept; after one that failed, too, with what the user did to the library meanwhile |
| 11 | All pictures here, some renamed or moved, or their slot renamed, while the project was closed | right | one record a picture: the project's own name and slot, as in row 3, until the user touches it, or the slot it stands in (name, tags, rule, collections), with the project open; then it is where the library has it, with that slot's values, and the project's old slot stays, empty |

**How a picture is recognised.** A record has a name, a slot and a transform; a key (`h`, a digest and the size) only when
the world places the slot, so that the file embeds the picture. There is no size, source or digest otherwise, and to add one is
a change to the format. Of the 3,060 projects under `C:/cw` none holds a record of the library, so this is from the code. By
its key when it has one; else by its present name in the project's slot; else by a name and slot the device remembers for it,
the latest first.

**What it cannot do.**

* Something the user deletes while the project is closed looks like something this device never had: its record stays in the
  project.
* A picture renamed or moved **by a build before this one, by an older build in between, or on another device** is not
  recognised: the project's record stays beside the library's own. Once: the number does not grow with opens and saves.
* **A picture of the device's own whose name, now or once, in the same slot is that of a project's picture that is not here is
  taken for that one.** Names repeat between devices (a pack's picture is called after its slot, a batch rename gives
  `Name_01`). Nothing is lost while the user leaves it alone; when it is deleted, renamed or moved, the project's record goes
  along, and a new scale becomes the record's. A record without a key cannot tell the two apart, and before this change it was
  lost at the first save in any case. A digest in every record would solve it: a change to the format, for the owner
  (`OUTSTANDING_WORK.md`). Case D of `check_faults.gd` prints it.
* A missing picture that the user brings back under another name is a new one, and its record stays. Two pictures without a
  key that were called alike in one slot are told apart by which had the name last.
* A `library/assets.json` this build cannot read (another shape) is written back whole, so what the user adds to the library
  with that project open has no record in it. A second place for it would be a change to the format, and a merge could spoil
  what the newer app reads. The save says so, once a file. One that is no JSON at all is still left out at the open, with a
  warning.
* A value the user sets back to what the device had at the open reads as not edited.

## Questions for the owner

1. **Where the device and the project differ, whose value goes into the project?** Now the project's, until the user
   changes it with the project open: nothing it held is lost. The other answer: a slot tagged anew while the project was
   closed goes into it at the next save, as it did.
2. **Should an open go on filling the device's library** with the project's empty slots, collections and blank details
   (Ruling FR)? Not changed. A save no longer needs it, and the slots pile up over many projects. The pack's name, author
   and licence and a slot's tags and rule still reach the next world this way.

Found, not changed: a blank pack licence is read as CC0 at an open, by the device's library and, when all is here, by the
next save (the reference does so too, and case 4 is to stay byte for byte). Where the project's record is written, a blank
one stays blank.

## Proof

From `cartalith-native/`, `CARGO_TARGET_DIR` set to the tree's own target; `<copy>` and `<parent copy>` made by
`refactor-rr-2026-12-28/gui/make_copy.sh` from this tree and from `e70ec6e50`. All of it on the first mended state, `b37996f7c` (what is new since: "After the
second check"); the
mutants and `_custompins_probe` ran just before two rewordings for the lint (one `if` in `copy_item_from`, one line of a test).

* **22 Rust tests**: 16 in `held_record.rs`, 5 in `world_art.rs` for the session's part, 1 in `asset_store_tests.rs` (a former
  name survives a restart and stays on the device). One of them walks: 50 random orders of 40 steps, of bring back, undo,
  import, delete, replace, rename (of pictures and of slots), move, delete a slot, open, save, another world, against a model
  that knows each picture by a number; more than 200 pictures are brought back in them, and after every save each picture must
  be in the file once, in the slot and under the name the model says.
* **The probe**, `_resavefix_probe.gd --elsewhere <archive>`, which the gate `populated` runs in 3 s on this tree's library:
  113 checks green. `_library_edits` holds the cases of `check_faults.gd` and more: brought back, then deleted, replaced,
  renamed, moved, undone, each saved, opened and saved again; after a Generate and after one that failed; three rounds of
  renaming and one of moving with another world open; a project without a record; a new world; a placed pin that is deleted; a
  record of another shape. **Red on the build the check saw (`c4598a06c`): 18**, all in the new part (two of them ask
  for an answer that build does not give, `library_left_out`); **on the parent (`e70ec6e50`): 24**. The last case, the
  undone one, cannot run on either: they have no such argument.
* **102 mutants, all red**: `python -I mutants.py <target> <scratch> <copy>` (88 by the Rust tests, 14 by the probe; output in
  `mutants.txt`, about 7 min; it leaves a build with the switches in `<copy>` and the target, so build again after it). Two
  runs before it: one worth nothing (a mutant without a switch, so its control was red and the script stopped; it now refuses
  such a one at the start), and one with 16 survivors: 13 showed tests that looked at names only or not at all, two were not run
  at all (a wrong filter), and one showed a condition that could never matter, which is gone.
* `_assetstore_probe` saves a project with a record of another shape through the shell twice: the word about the left out
  pictures comes once.

| Gate | Result |
|---|---|
| `rr_gates.py <out> names layer lint par save has android surface --parent e70ec6e50 --surface-list surface.list` | 8 of 8 OK, `par` in a run of its own. `par` is the whole suite: **7,417 passed, 0 failed, 226 ignored** (7,407 and 10 new ones; `names`: none gone), doctests 1 passed |
| `rr_gates.py <out> func save-app populated keep --parent e70ec6e50 --proj <copy>/godot-project --parent-proj <parent copy>/godot-project` | 4 of 4 OK; `keep` 12 cells |
| `gold`, and `par` again, on the commit `b37996f7c` | 2 of 2 OK, the same numbers; both records are written anew from this run |
| `_assetstore_probe` (five phases), desktop, tablet, phone | 49 checks each, green |
| `_albatch_probe` desktop, phone; `_assetmove_probe` on the three forms; `_assetsearch_probe`; `_refine_probe` desktop, phone; `_libexit_probe` | green |
| `_custompins_probe` on this tree and on the parent | the same on both: phone green (104), desktop 5 of 102 red, tablet 1 of 104 red, the same lines (a row in `OUTSTANDING_WORK.md`) |
| `--check-only` on `_resavefix_probe.gd` and the four changed scripts of the shell | no parse error |

**The ratchet.** The logic is in `cartalith-assets`, which has no Godot; what grew in `cartalith-godot` are the calls and the
tests that need the session, and each pin in `layering.rs` has its reason beside it (`asset_bridge.rs` +25 and +27,
`asset_store.rs` +9, its tests +34, `regen_bridge.rs` +1, `world_art.rs` +101 and +247, tests but for a few lines).

**Not run:** a device; an open and a save through the shell's own dialogs; the screen cells of the asset library's window (the
shell's change there is one argument of two calls).

## Independent check (2026-12-30): FAIL, two faults to mend before the merge

The check's own words, of the state before the mend; "this build" is `6967a7561`.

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

## After the check (2026-12-30): the two faults mended, not checked again

| | What `check_faults.gd` prints now | How |
|---|---|---|
| **A** | delete: `hill2`; replace: `better`, `hill2`; rename: `Village_01`, `hill2`; move: `hill1` in the other slot, `hill2` | a record is matched with a picture of the library once, at the open or when the picture comes in, and from then on follows it by its hash (`HeldRecord::arrived`, `moved`). When that picture is gone, the user took it out |
| **B** | the project's two records after each of the three rounds, byte for byte | each picture remembers its former names and slots (`LibraryItem::former`), and a record is looked for among them too, the latest first |
| **C** | the odd document alone, as before | kept, stated above, and said at the save |

* **The parent is not wholly the measure for A:** there `hill2`, which is not on the device, is lost.
* **The three wiring mutants.** "Not told which slots the world places" is red now (the placed pin's record must name its key).
  "Held as an empty text" is gone as a fault: `HeldRecord::new` reads an empty text as a project without a record, and the
  mutant of that line is red. **"Held before the pictures are restored" is still green, and harmless now:** a restored picture
  comes in by `add_picture` like any other, so its record is matched then. Tried once, by hand: with the two calls swapped all
  113 checks of the probe stay green, the deleted pin's among them. So there is no test that is red for it.
* **The smaller ones:** 4 is mended for empty slots and collections, not for the pack's own fields (question 2); 5 is mended; 6
  is as it was.
* **What came with it:** a picture that comes in by a pack, a duplicate or a refined variant is matched like an imported one; the
  Undo of a REFINE verb is told apart, as with A's mend it would have counted as a deletion; a Generate that failed held the
  record where the library's changes did not reach it, and now gives it back.

**What a second checker should look at first**

1. `held_record.rs` `HeldRecord::merged`, the line `let stays`: a picture that was moved to another slot while the project was
   closed is written where the *project* has it, and is left out where it stands, until the user touches it. That is row 11, and
   the first question's answer applied to slots.
2. Other ways a library's picture changes than the ones that tell the record (`add_picture`, `move_item`, `batch_rename`,
   `undo_item`, `forget_held`): one that was missed would show as A did. The walk knows only the verbs it does.
3. The device's `index.json` with `former` in it, opened by an older build and then by this one: the older one drops it, and the
   first limit then holds.

## Second check (2026-12-30): FAIL, two smaller faults

On `76cae5077` (code `b37996f7c`) against `e70ec6e50`. A, B and C are mended as described. Two faults came with the mend of B:
one keeps a change of the user out of the project, the other can lose a record. Neither grows, and the device's library is
never harmed. `check_faults.gd` shows both, on either build (its cases D and E are new).

| | Finding | This build | The parent |
|---|---|---|---|
| **E** | **A slot's change does not reach its pictures.** All pictures here; custom slot "Oak" is renamed "Beech" while another world is open; the project is opened, and the user tags "Beech" or renames it "Elm" | the file has the changed slot **empty**, and the picture still in "Oak" without the tag, at every later save too. On another device the user's slot is an empty one | the changed slot with its picture, and an empty "Oak" |
| **D** | **A former name claims another device's picture.** The project's `hill` is not here; the device has a picture of its own that was once called `hill` in that slot and is `Castle_01` now | the project's record is taken for that picture. Delete it, and the record is gone; rename or move it, and the record goes along; rescale it, and the project's `hill` gets that scale | the record is lost at the first save in any case |

* **E**, the cause: `HeldRecord::merged`, `let stays`, compares the picture's own record with what it was at the open. The slot
  it stands in is not in that comparison, so its name, tags, rule and collections do not count as "the user touched it". It
  contradicts row 11 ("until the user touches it with the project open"). A picture that is itself renamed, moved or rescaled is right.
* **D**, the cause: `HeldItem::ago` asks only for the name and the slot. Names repeat between devices as a rule: a pack's picture
  is called after its slot (`hill`), a batch rename gives `Name_01`. The user sees `Castle_01` and is not told that it stands for
  `hill`. The build of the first check kept that record. The same happens with the **present** name (the device's own `hill` is
  deleted with the project open), there since the first version; the first check did not say so, and no limit above does.

**Small, no reason to fail**

1. The same picture twice in one slot, under two names, changed while the project was closed: each record is compared with the
   other copy's start (`merged` finds a picture by its hash alone), so the device's values replace the project's. None is lost. As on the parent.
2. The word about a record of another version comes again when the user saves two such files in turn: `_library_told` holds one path.
3. Every round of E leaves one more empty slot in the file; the parent does that too.

**1. The ways a library picture changes**, from the code

| Way | Tells the record |
|---|---|
| import, folder, pack, pack merge, sheet slicer, line art, seamless, a REFINE verb (done again too), duplicate, a pin, an embedded picture | `add_picture` |
| delete, replace; a slot emptied by a pack, a merge or the slicer that replaces | nothing, and nothing is needed: a matched picture that is gone was taken out, a missing one stays |
| move; Undo of a verb | `move_item`; `undo_item` |
| batch rename of pictures, scale and pan | nothing: seen at the save |
| rename of a slot or a pin; delete of a slot, emptying a built-in one; clear | `renamed`; `forget_held`; `cleared` |
| a slot's tags, rule, collections | nothing: seen at the save for the slot, not for a picture that is written elsewhere (**E**) |

**Walks** with a new model that knows each picture and its former names (two devices with their stores on disk; New World,
restart, failed open, Generate with the keep, pack, merge, duplicate, REFINE and undo, all of the above; every save made twice):
30 free walks, 77 saves, none bad; 133 aimed ones (changes while closed, open, changes, save), 2,074 saves: E, small finding 1,
and three saves where the model was wrong (read one by one). On the parent the model is red at once.

**2. The wrong record?** Two pictures that swapped names while closed: the two records stay as they were. The same name in three
slots, moved around while closed: right. Another picture imported under a missing one's name is taken for it, as stated. Else D.

**3. The device's store.** Written by this build with former names, opened and saved by the parent, opened by this one: every
picture, slot and collection there, no crash. The parent drops the former names; the project's records then stay beside the
library's, once, not more at the next save. A store written by the parent: the same.

**4. `let stays`:** right for a picture; wrong for its slot (E).

**5. The warning's flag:** set for an unreadable record with a picture in the library; not without one, not for a readable
record, not for a New World after it. The shell's part was read, not run.

**Six mutants of the check's own** (control green): a former name looked up oldest first, a move that leaves the record's slot,
a name checked against the old slot: red. **Three live, and each does harm:**

| Mutant | What it does |
|---|---|
| `arrived`: copies counted as one | the same picture twice in a slot, one brought back: three records for two |
| `renamed` does not change `here.uid` | after a rename of the slot the project's own scale is replaced by the device's |
| `new`: a key kept per slot, not per picture | a placed pin with two pictures: the second is written twice after an open and a save |

**Gates** on `76cae5077`: `names par save` 3 of 3, `populated keep save-app` 3 of 3. The suite: **7,417 passed, 0 failed, 226 ignored**.

**Not run:** a device; the shell's own dialogs; the builder's 102 mutants; a Generate that fails (the probe has it); the slicer,
the folder import and line art were read only.

## After the second check (2026-12-30): E mended, D stated, not checked again

* **E.** `HeldRecord::merged`, `let stays`: the project's record stays in the project's slot only while the user has changed
  neither the picture nor **the slot it stands in**. The slot is compared with what it was at the open: its own record
  without its pictures (name, tags, rule) and the names of the collections that list it. So importing something else into it does
  not count, nor does a change of another slot of the same collection. A renamed slot has a name the open did not know, and
  counts. `check_faults.gd`, case E: `beech_01 ["oak1"]  oak []`, then `elm_01 ["oak1"]  oak []`, as on the parent.
  The project's old slot stays, empty, as there (the check's small finding 3).
* **D** is a limit ("What it cannot do"; `SAVEFILE_COMPAT.md` §16.5; a line in `OUTSTANDING_WORK.md`), and `check_faults.gd`
  prints it as one.
* **The warning of C** is said once for each file, also when two are saved in turn: `app.gd`, `_library_told` is a set of paths.

| Test | What it holds |
|---|---|
| `a_changed_slot_has_its_pictures` (new) | after a rename with another world open: left alone and another slot changed (the project's record stays); tagged, collected, collected with others, taken out of a collection, its collection renamed, renamed again, deleted (the slot has its pictures; deleted, both are gone); three saves and opens each. The app has no verb for renaming a collection, so the test drops it and makes it anew. A changed rule is seen by the same comparison as a tag and has no step of its own |
| two steps more in `a_picture_put_back_is_not_taken_for_a_missing_one` and `the_project_keeps_its_own_values_until_the_user_changes_one`, one in `a_name_the_picture_never_had_here_needs_the_key` | the three mutants that lived: copies counted as one, `here.uid` in `renamed`, a key kept per slot |
| the walks (`world_art.rs`) | the model knows the rule. Chance never came to such a slot in 50 walks, so after each reopen the walk saves, then tags one if there is one; the test fails when none was |
| `_resavefix_probe --elsewhere`, four checks; `_assetstore_probe` R16 and R17 | E through the library's own calls; two files of another shape saved in turn, twice |

**Mutants:** the 97 of the Rust tests, run again whole because the walks changed: all red (`mutants.txt`), the nine new ones among
them (six on the comparison of the slot, three from the check). The 14 of the probe were not run again; their lines are as they
were. By hand, in a project copy: with one path held instead of the set, R17 is red.

| Gate, against `e70ec6e50` | Result |
|---|---|
| `names layer lint save has surface` | 6 of 6 OK, on the sources of `f9d4dacf3` just before the commit |
| `func save-app populated keep`, windowed | 4 of 4 OK; `keep` 12 cells; the other-device leg of `populated` has 122 checks |
| `par gold`, on the commit `f9d4dacf3` | 2 of 2 OK: **7,418 passed, 0 failed, 226 ignored**; both records are written anew from this run |
| `_assetstore_probe` (five phases), desktop, tablet, phone | green |
| `check_faults.gd` on this build and on the parent; `--check-only` on the three changed scripts | cases as above; no parse error |

**Not run:** a device; the shell's own dialogs; the asset library's window.
