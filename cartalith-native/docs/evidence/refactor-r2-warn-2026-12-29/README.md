# The warning before an older project's first Generate (Ruling LC item 78, 2026-12-29)

Owner: "Always warn". RR-5 took 34 switches of the older land rules out, so a Generate on a project whose land was made before today's
rules gives other land, whatever the tick boxes say. Branch `r2-warn`, on `1a72dfa8b`.

## What the user reads

- On the card that Generate shows: **"Generate makes new land by today's rules, so the land will change. Cancel keeps the open map as it is."**
  It stands at the top of whichever card is shown: the tick-box question, "Regenerate this world?", or, where neither would be shown, a card
  of its own titled "New land for this world" with "Your own work is kept. Towns and roads can move; what no longer fits goes to the waiting
  list.", Cancel and Generate. There is never a second card.
- The "Mountains, rock, volcanoes and ice" box now says **"Mountain heights, ice, volcanoes, coasts and limestone country follow the newer
  rules."** It no longer says that the land itself is made by newer rules: the land changes with the box unticked too.

## Which projects are warned

A project **opened from a save** (never a world made in this session) whose land either

- **lacks `substrate.sea_floor_settled`**. The record is written by every Generate since 2026-12-28 and by nothing older, so this is every save
  of every release up to v.26.12.24, a save of the old app, a save without a substrate, an imported picture saved and opened, and a region cut
  from any of these; or
- **has the record but holds one of the removed land rules as `false`** (regenerated on the branch between 2026-12-28 and RR-5 with the
  "Mountains" box unticked or a switch off).

A confirmed Generate ends it, also after saving and opening. Cancel changes nothing. An imported picture is warned because it cannot be told
apart from an older project; a Generate on it does make other land. `geology_model: false` alone does not count (this build writes it itself as
the witness of the project's age), and neither does `volc.gully_by_kind` (the app's default is off).

Nothing new is needed to read a save: the warning reads the record and the keys a save already has. One key is written that was not before:
`gen.causal_tail: false`, only on a project whose only sign is a removed rule held off and that has not been generated yet, so that the sign
survives a save. An older build reads the key as it reads any save and forces it on (`SAVEFILE_COMPAT.md`).

Code: `rules_question.rs` (`RulesAge::land_is_older`, `REMOVED_LAND_KEYS`), `regen_bridge.rs::regenerate_plan` (`older_land`; no new
`#[func]`), `regenerate_cards.gd::ask`, `app.gd::take_rules`.

## Tests

- `cargo test -p cartalith-godot rules_question`: nine, three of them new. Mutants, each red: the record ignored; the session test ignored;
  the witness counted alone; `volc.gully_by_kind` in the list; the answer keeping the old sign; the mark not written.
- `godot-project/tools/rules_question_drive.gd` (windowed, real clicks; `RQ_SAVE` the 2026-09-28 project, `RQ_OLD`
  `resave_gate/populated_2026-12-21.ctl`): PASS on desktop, tablet and phone. It presses Generate on a project with boxes, on a save without
  the land record and no boxes (the card of its own), on one with a removed rule written in as off, and on the old fixture (the "Regenerate this
  world?" card); Cancel leaves the map's digest as it was; no warning on a world made in the session, after a Generate, or after saving and
  opening. Shell mutants, desktop, each red: `must_ask` ignoring `older_land` (5 failed); `take_rules` not answering a project without boxes
  (the sign stays after the Generate).
- `rules_card_drive.gd` (desktop, phone) and `bank_offer_drive.gd` (desktop): all PASS.
- Frames for the owner, not looked at by the builder (the drive judges them: the warning is inside the card, shows all its lines, both answers
  are on screen, 44 dp on touch): `<form>_warning.png` (the tick-box question at the land box) and `<form>_card_only.png` (the card of its own).

## Gates

From `cartalith-native/`, `tools/rr_gates.py`, two jobs, on `1a72dfa8b` with this change.

| Gate | Result |
|---|---|
| names, lint, switch, has, world, save | OK against the records; no world record moved |
| func, save-app | OK (no new `#[func]`, no new key in the dumped shapes) |
| par (full suite) | 7,398 passed, **2 failed**, 226 ignored: both are the Godot-free line pin of `rules_question.rs` (below) |
| layer | **red on that pin**; with `("rules_question.rs", 368)` read as `459` in `cartalith-engine/tests/layering.rs`: OK, 15 tests |
| GT-frame, `regenflow` | desktop, tablet, phone and the phone shots PASS. Against RR-5's own runs of the same code, one picture per run differs, `6_older_project`, by the warning; its card text is the only one that changed, and desktop's 10 saves are equal member by member |

**Left for the merge:** `layering.rs` belongs to another lane while this is built, so its pin is not edited here. The one line:
`("rules_question.rs", 368)` to `459`, with "+91: Ruling LC item 78, which older land is warned before a Generate, and its three tests".

## Also in this change

What RR-5's independent check left (its README, "Independent check"): the seven unnamed bars are named there; `hypsometry_ih` now holds its
recorded median (882 m within 15; red with the median target at 500 m or 600 m, not seen at 350 m); the 0.0075 land-share bar is kept at its
value, its comment says which seeds miss it, and it does turn red with the late breach's deep-sea rule dropped; `crater_own_age` and
`caldera_sea` say which seeds do not hold; `SAVEFILE_COMPAT.md`; `volcanic_sub_kind`'s text.

Not done: nothing holds `npr.lava_course = true` (it needs a Godot object).

## Not run

No device. No export. No save of an owner was opened.

## Independent check (2026-12-29, tip `c1d1b273d`)

**PASS for the ruling: no older project was found that a Generate changes without the warning, and the saves are safe.** One silent case
lies outside the ruling's words and needs a decision (1). Nothing was mended.

**Findings, by weight**

1. **A region cut from a map of today's rules, and a picture imported in this session, are replaced by other land with no card at all.** The
   region is silent also after saving and opening; the imported picture is warned then. The engine knows both cases (its plan says "this world
   was cut out of another one, so generating makes a different one") and the card is not shown for it. It was so before this change, and the
   land is not older, so "older project" does not cover it; read as "land that a Generate changes must never go unwarned", it fails.
2. **New World's Create over an open, saved older project runs at once, without a card**, also at the project's own seed. It starts a new
   project and leaves the file alone; it asks only when there is unsaved work. This page did not say so.
3. After a run that failed and is started again with "Generate again", a project whose only sign is a removed rule held off, and which has no
   boxes, stays "older" (by the code path and the engine; no failed run was made in the app). It is then warned once too often.
4. Needless warnings: a map of today saved as a flat `.zip`; a removed switch held off that does nothing on that world (58 of 99 such saves).
5. The close x of the card (the shared card header's, not this change's) is 24 dp on the tablet, 44 dp on the phones; Cancel and Generate are 44 dp on all three.
6. "Your own work is kept" also stands on the card where the project holds nothing of the user's.
7. `hypsometry_ih` does not see a median target lowered to 350 or 400 m, nor one raised to 440 or 460 m: all read 882.1 m. 500 m reads 910 and 600 m reads 1 001,
   both red, as the comment says.
8. RR-5's table of the seven bars gives the main bar of each rightly but leaves out three moves in the same tests: `hypsometry_ii`'s skirt (under 0.97 of the
   older remap's, now under 1.43 of the skirt without a remap), and in `caldera_sea` two checks dropped (no sea became land; nine in ten sunk cells
   were the coast hold's own).

**What was run**

- *Who is warned* (headless; the engine libraries of ten builds, 12-21 to the tip; the height data compared before and after a Generate at the same seed
  and size): 33 removed switches off, `volc.gully_by_kind` on, and none, on 3 worlds, 105 saves: none wrongly silent, and no warning after the
  Generate or after saving and opening it. A world of 12-28 07:24, of both builds before RR-5, of RR-5 and of the tip is the same land for the same seed:
  silent, rightly. Worlds of 12-21, 12-23, 12-26 and eight older fixtures: warned, still warned when saved before a Generate; the land
  changes. `project_382945a_garrison_2_5.ctl` is warned, but the harness could not regenerate it. A lane build of 12-28 02:48, never merged, is
  silent although its land changes.
- *Saves*: 49 projects as project and as flat zip, saved by RR-5's build and by the tip: 66 of 98 differ, only by the added `gen.causal_tail:
  false`, and they are the 33 switch-off projects; the other 32 are equal in every member. The key lives through 4 rounds of open and save. Four
  older builds on 3 projects each open a save with the key as they open one without it: same land, same next save (12 of 12).
- *Routes* (windowed, real clicks and keys; desktop, tablet, phone, phone 393): the dock button, Ctrl+R once and twice, the menu row, a dial, a
  switch, the assistant's Apply, another width, grid and seed, the tool bar, two old fixtures: one card each with the warning, and no run. On touch the menu row and, on the phone, some presses of
  Generate went through the handler, not a finger. Cancel, Escape and the x leave
  the map's digest, settings, undo history and New World form as they were; a save before and after is equal in all 40 members. A click outside leaves the card
  up and runs nothing. 71 checks a form: desktop and both phones all passed; tablet 4 failed, all finding 5. A second drive (cuts, pictures, an undo and a redo standing, the phone's
  large-world question after the yes): 27 and 31 checks, all passed. Presets and wizards have no Generate of their own.
- *Texts and layout*, by script: every line whole, inside the card, no overlap, the card on the screen. The land box's sentence matches its rule list.
- *Bars*: in a scratch copy, `hypsometry_ih` red without the remap, the coast hold, the volcanic weight. The land share on seeds 1, 2, 3, 6, 8, 9, 10
  (0.3017 to 0.3114), `crater_own_age` on 18 worlds and `caldera_sea` on 8 read what the comments say; the share test is red without the
  deep-sea rule (0.3124). RR-5's table against its diff: finding 8.
- *Gates*: `names layer lint par save switch func has world` 9 of 9, windowed `save-app` OK. `par` 7 386 against 7 383: the three new tests of
  `rules_question` (`land_without_the_newest_record_is_older`, `a_removed_land_rule_held_off_is_older_land`,
  `the_older_land_is_remembered_until_a_generate`).

Not run: a device, an owner's save, an export, mutants of the warning itself, `hypsometry_ih` with the switch on by default.
