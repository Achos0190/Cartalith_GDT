# Two owner decisions: the device's asset library, and a card before a map is replaced (2026-12-30)

Ruling LC items 80 and 81. Branch `r2-cards`, on `d9f945088`. No plan step.

## 1. An open no longer leaves its empty slots in the device's asset library (item 80)

**Chosen: they are lent.** What a project brings that holds no picture on this device (a custom slot, a tag or a rule on an empty slot,
a place in a collection) is in the library **while the project is open** and is never stored on the device; the next world, import or open
does not find it. Leaving it out from the start would take something from the user: the asset library window lists only the slots the library
has, so a project's empty custom slot could be filled only by making a slot of exactly the same name and set by hand, without its tags and rule.

- **A lent slot becomes the device's own** the moment a picture comes into it (imported by the user, or brought by the project), or the user
  changes it, puts it into a collection or adds a slot of its name. It keeps the project's name, set, tags, rule and places in collections,
  and is not lent again while the project is open, also when the picture is taken out or the collection deleted.
- **What the device had stays**, empty or not. Empty slots that older opens left are there still: they cannot be told from the user's own.
- **A save writes the project's record whole as before**: `held_record.rs` is not changed (only its prose), and a Generate that keeps the
  user's data keeps what is lent.
- **Pack details:** the merge already let the library's own name and author win, and a blank one fill nothing. One gap closed: a licence of
  spaces only could replace the device's "CC0".

Code: `AssetDB::merge_library_file` notes what it lends (`Lent`); `AssetDB::keep_slot` strikes a touched slot and its places off that list,
called by every change of the library itself; `AssetDB::own` is the library without what is still on it; `asset_store.rs` stores `own()`;
`world_art::let_go` makes `own()` the library where another world takes the place (`WorldGen::absorb`, `load_save`).
`SAVEFILE_COMPAT.md` §16.5, "Opening".

## 2. A card before a cut-out region or an imported picture is replaced (item 81)

Title **"Replace this map?"**, the text first:

| The open map | Text |
|---|---|
| cut out of another | "This map was cut out of another one. Generate replaces it with a different map. Cancel keeps the open map as it is." |
| from a picture | "This map was made from an imported picture. Generate replaces it with a different map. Cancel keeps the open map as it is." |
| and its land is older too (item 78) | "... Generate replaces it with a different map, made by today's rules. Cancel ..." |

With work of the user's on it, the same text stands on top of the list "This is lost if you go on:", and the answer is "Generate without my
work"; that card said before "This world was cut out of another one, so generating makes a different one" under the title "Regenerate this
world?". It is the card and the place in the flow of item 78 (`regenerate_cards.gd::ask`), so there is one card, never two. After a yes the
world is an ordinary one and is not asked about again; an ordinary world is asked nothing. It holds for a map made in this session and for one
saved and opened. Code: `regenerate_plan`'s new key `replaces` (`"region"`, `"import"`), `regenerate_cards.gd::warning`.

**Every way to a Generate** meets in `WorldWorkspace._regenerate_live`, which asks:

| Way | In the drive |
|---|---|
| the WORLD dock's "Generate world" | a real click |
| Ctrl+R (twice) | real keys, desktop |
| File ▸ Generate world; the tablet's World menu; the phone's MENU row | through the menu, as a finger or mouse does |
| the command palette and the quick bar (they send the menu row's id) | the id |
| each dial and switch of the dock that generates | the switch's handler |
| the tool bar's Generate and the update card (`app._run_pipeline`) | the call |
| the assistant's Apply, and its Undo and regenerate (`_regenerate_after_apply`) | the call |
| "The map is centered ▸ Regenerate now" (`_regenerate_live`) | read, not driven |

Two starts do not pass it. "Generate again" after a failed run: there is no open map then. **New World's Create**, with its picture import and
region cut: a cut or imported map counts as unsaved, so Create asks its own question ("unsaved world") first. Over a saved one it asks nothing,
as over any saved project; the file stays. That is not changed (the backlog line is open).

## Proof

(As built. For item 1 after the check, and the gates of the final tree, see "After the check".)

- **Item 1, Rust:** `an_open_only_lends_what_holds_no_picture`, `a_lent_slot_the_user_uses_is_the_devices`, `a_blank_licence_replaces_nothing`
  (`cartalith-assets`); `an_open_projects_empty_slots_are_not_stored`, `a_projects_empty_slots_go_with_it` (`cartalith-godot`).
- **Item 1, the app's own path:** the `populated` gate (`_resavefix_probe.gd::_elsewhere`) now also sees the slot while the project is open
  and no longer after New World or after the next open. Each of the two `let_go` calls in `lib.rs`, put back to the parent's, fails one of
  these checks.
- **Item 2:** `godot-project/tools/rules_question_drive.gd`, step 10 (`RQ_PART=replaced` runs it alone).
- **Red on the parent:** `an_open_projects_empty_slots_are_not_stored` (the store holds the project's 3 slots and its pack name; the other Rust tests call
  functions the parent does not have); the `populated` leg (one failure: the slot is still in the library after New World); the drive's step 10
  with the parent's shell and engine: 39 failures on desktop, 36 on tablet and phone, the first being that no card comes and the run starts.
- **Mutants** (`mutants.py`; logs `mutants_rust.txt`, `mutants_card.txt`): 16 in Rust, 6 in the card (desktop), all red. One was green in the first
  round (a record without rules); a case was added.

## Gates

On the final tree, parent `d9f945088`.

| Gate | Result |
|---|---|
| names, layer, lint, save, has, surface, func, save-app | OK. `surface`: two new functions (`surface.list`). `layer`: four pins raised, each with its reason |
| par, gold | OK, 7,423 passed, 0 failed, 226 ignored; both records written anew (before: 7,418), from this tree before it was committed |
| populated | OK: 66, 65 and 20 members equal to the parent's build; nothing lost on another device |
| keep | OK, the nine windowed and three headless probes |
| `_assetstore_probe` (`assetstore_run.py`, five phases) | 52 checks each on desktop, tablet and phone, green, unchanged |
| `check_faults.gd` (`refactor-r2-assetrec-2026-12-30/`) | its 19 lines equal the parent's |
| the whole `rules_question_drive.gd` | PASS: desktop 136, tablet 141, phone 141 checks |
| screen cell `regenflow` desktop, `frame_gate.py --ref gui2 --ref gui3` | 12 frames and 10 saves equal, 583 check lines there. The cell reports one new error line, the panic the probe forces: `regen_bridge.rs:109`, recorded at line 108. The parent's source has it at 109 too; with that number set back the cell passes. No frame shows the new card: the probe never generates over a cut-out or imported map |
| `rules_card_drive.gd`, `bank_offer_drive.gd`, desktop | PASS, 17 and 34 checks |

No check expected the empty slots in the device's library, so none was changed for it. `mutants.py` of `refactor-r2-assetrec-2026-12-30/`
names the old call `world_art::hold(…, "", …)` in `lib.rs`; it is `let_go` now, so two of its mutants no longer find their text.

**Not run:** a device; the other screen cells.

## For the owner

The card, one picture per form: `card_desktop.png`, `card_tablet.png`, `card_phone.png` (the cut-out region).

## Independent check

**Item 80: FAIL.** Two faults, both in `AssetDB::own` (`library.rs`): a lent place (collection name, slot) is never given to the
user, whatever he does (`keep_slot` removes `lent.slots` only, `drop_collection` and `AssetCollections::add` do not touch `lent.places`).

1. **A collection of the user's own is lost.** Open a project with a collection "Green" (its empty slot, a built-in empty slot).
   Delete... "Green", make "Green" again and put the same slot in. After the next world: "Green" is gone, and a custom slot with it.
   The built-in slot loses its place the same way. Narrow (same name, same slot), but the user's work goes without a word.
2. **A lent slot the user keeps loses the project's places.** Tag it, or add a slot of its name: the slot stays on the device, its
   place in "Green" does not. Section 1 above says it "keeps the project's name, set, tags, rule and places in collections"; that
   holds only for a slot that gets a picture (or is renamed). `a_lent_slot_the_user_uses_is_the_devices` compares the slot alone.

Small: a slot collected and then taken out again by deleting that collection is lent again (the text says it "becomes the device's
own"). Not found, in 60 random walks of 25 steps (open A, open B, another world, picture, tag, collect, delete, rename, add by
name, save; the store written and read by a new library after every step): a lent slot or place left in the stored index once its
project was gone (apart from a renamed one, which is the user's), a user's older empty slot removed, a record not whole after a save
(an empty collection included). The walk and the four directed cases were a temporary test in `asset_store_tests.rs`, not committed.

**Item 81:** read in the code, no way to a Generate found that passes no card: `engine_bridge.generate` has one caller
(`generate_checked`), reached by New World's Create (its own question) and `_regenerate_now`; "Generate again" runs only with no open
map. `world_origin` is saved and read back.

**Item 81: PASS.** `rules_question_drive.gd` with `RQ_PART=replaced` green on desktop and phone, with one check added in a copy:
on the saved and reopened cut-out piece, every way again, closed by Escape, leaves the map digest, `world_dirty` and
`unsaved_work()` as they were. Not driven: a yes whose run then fails, an undo after a yes, tablet.

**Five mutants.** Red: a device's older empty slot taken for a made one. Green, so not pinned by a test: a project's empty
collection comes into the library (and so into the device's store); `own()` keeps the lent list; (desktop drive) the plain card
says "Your own work is kept" instead of "Save the project first"; (desktop drive) a yes on a replaced map takes the path of a
rules answer (`take_rules` with nothing to take, likely harmless).

**Gates**, parent `d9f945088`: names, layer, lint, par (7,423 passed, 0 failed, 226 ignored), save, func, save-app, populated OK.
`func` was first refused because a mutant had touched a source after the build; rebuilt, it passed. Not run: keep, has,
surface, gold, the screen cells, a device.

## After the check

Item 80 is mended. **One rule in place of a comparison:** what the user touches stops being lent at that moment, the slot and its places in
collections alike (`AssetDB::keep_slot`), and only another open can lend it again. `own()` compares nothing any more; it takes out what is
still on the list. The changing calls of `AssetDB` strike the slot off themselves: a picture coming in, `slot_meta_mut`, a rename, a deletion,
`clear`, and the new `AssetDB::collect`, which `batch_collect` uses in place of `AssetCollections::add`. Deleting a collection needs no
call: what the user puts into a new one is struck off then.

| Point of the check | Test, red before |
|---|---|
| a collection deleted and made again, with the same slots | `a_collection_the_user_makes_again_is_the_devices` |
| a slot tagged, renamed or added by name keeps its places in the project's collections | `a_lent_slot_the_user_uses_is_the_devices`, which compares the places too |
| a slot collected, then the collection deleted | `a_slot_the_user_collected_stays_the_devices` |
| an empty collection of the project's; `own()` keeping the list | `an_open_only_lends_what_holds_no_picture` |
| the plain card's advice | the drive's step 10, a check more |

`random_walks_keep_exactly_what_the_user_touched`: 50 walks of 40 steps (open one of two projects, another world, picture in and out, tag,
collect, delete a collection, rename, delete a slot, add by name), compared after every step with a plain note of what is the device's. Red
before (walk 0, step 5).

**Changed with the rule:** a slot whose picture the user takes out again stays on the device as an empty slot; it was lent again before.

**Mutants:** 25 in Rust and 7 in the card, all red (`mutants_rust.txt`, `mutants_card.txt`). Left as the check found it: a yes on a replaced
map that takes the path of a rules answer (likely harmless, says the check).

**Gates**, final tree, parent `d9f945088`:

| Gate | Result |
|---|---|
| names, layer, lint, save, has, surface, func, save-app | OK. `surface`: one function more (`collect`); `layer`: the pin of `world_art.rs` 5 lines up, its test |
| par, gold | OK, 7,426 passed, 0 failed, 226 ignored; both records anew, from this tree before it was committed |
| populated, keep | OK; as in the table above |
| `_assetstore_probe`, five phases | green on desktop, tablet and phone, 52 checks each |
| `rules_question_drive.gd`, step 10 alone | PASS, 60 checks each on desktop, tablet and phone |

The windowed runs used a library built before one line of a test was changed for the lint gate; no line of the app differs. **Not run
again:** the screen cells, `check_faults.gd`, the drive's other steps; the app's scripts did not change. **Not run:** a device.
