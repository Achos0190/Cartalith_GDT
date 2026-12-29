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
