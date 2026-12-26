# Decisions owed after the refactor (owner, 2026-12-21)

Owner, 2026-12-21, asked about the lake loss: *"Write the decisions into a file for after the refractor"*. This file holds
the owner decisions parked until the codebase refactor (`CODEBASE_REFACTOR_PROPOSAL.md`) lands. It is a list of open
questions, not status: what is built is in `cartalith-native/docs/STATUS.md`, what is left is routed by
`OUTSTANDING_WORK.md`. Ask the owner each question after the refactor, with the evidence named; each "assumed" line is
the default used meanwhile, not a ruling. Move a question to `LARGE_ITEM_RULINGS.md` once it is answered, and delete it here.

## Settled since this list was written: do not ask again

Ruling LC items 43 to 54 (owner, 2026-12-23) answer none of the five questions below, but they settle these, which could otherwise be asked after the refactor:

- **The new generation order, with 42 % less lake area and more snow on a 150 km map,** and other land when an old project is regenerated: accepted (item 43). This is a second cause of lake loss, apart from question 1's.
- **The land's fit at a planet's date line,** with mostly new towns, roads and names on a regenerated planet: accepted (items 43 and 44).
- **When the towns read the real rock:** after the rock column has its sediment cover, not before (item 43).
- **The generation settings without a control** get none for now (item 43).
- **The look:** the rich palette for Natural Vibrant (item 46), calm plains although they gain hardly any detail between 4 and 16 times zoom, the sea coloured by depth in metres (item 47), and the pale edge along the coast, which stays (item 48). Ink, Watercolor, Print, Atlas and Cel / Toon follow the look.
- **Town plans that change once** so that every device draws the same town: accepted (item 49).
- **The sediment cover, with lower belts in places,** goes live once its checks have passed; only worse mountains bring it back (item 49).
- **How far the split of the Godot layer goes:** the safe way first; the full design is a step of its own after it (plan row T5-2, item 50).
- **A very old project that is generated again** takes today's rules for the land (item 50).
- **A caldera below the sea** stays a bay or a lake, at most 300 m deep (item 51).
- **A river or a road may move by a cell** for the same seed, for the sake of one world on every device (item 52).
- **The sediment cover is live** with the mended arches, in one switch-on with C-8 and C-9 (item 53), and **one name for a lake across the date line** (item 54).

**The figures in questions 1 and 2 are older than the new order.** Measure both again on today's worlds before asking.

## 1. Lake loss under the causal belts

With CB-9's causal belts on, net lake area is about 19 % lower. The lakes mostly move rather than vanish: CB-8's
dissection (`belt::dissect::dissect`) and the late breach (`breach_belt_pits`) drain or relocate belt hollows (lake
trace `238ec842`; Ruling LA (an), (ao), (aq)).

- **Options:** (a) accept the loss; (b) exempt deep belt hollows from CB-8 and the late breach, together with the
  high-basin lane of Ruling LA (aq) (one Opus xhigh lane with BR-6; proposed threshold 100 km² and 50 m, a labelled
  judgement to be checked against a source).
- **Recommended:** (b).

## 2. Generation-time cost of the causal belts (CB-T)

CB-9 generation takes 1.53 to 3.22 times as long as with the belts off, against the 1.5x bar. About 82 % of the extra
time is CB-8's per-step Priority-Flood routing (`Router::route`, 120 steps; `d9643be7`, the CB-9 verifier's profile).

- **Options:** (a) route every few steps instead of every step; (b) a linear-time flood (Barnes 2014); (c) accept and
  raise the bar for belts.
- **Assumed (owner did not answer, 2026-12-21):** speed it up after the refactor with (a) or (b), then re-measure; no
  change before it.

## 3. The 8K export-size estimate

The export dialog's estimate over-states 8K exports by 28 to 53 % (predates CB-9; `d9643be7`).

- **Assumed (owner did not answer, 2026-12-21):** refit it after the refactor (small, Sonnet).

## 4. A Rust GUI instead of the Godot interface

The owner asked whether a Rust-based GUI would change a lot, since little of Godot is used. Advice given: study it,
but not inside the refactor; the refactor's thin-Godot-layer rule keeps the option open.

- **Assumed (owner did not answer, 2026-12-21):** a study after the refactor, not a build.

## 5. The moat at the mountain foot (CB-8's toe fall)

Since `81b2c2c3`, CB-8's cut fades out past the toe faster than the foreland falls away, so 0-2 km past the toe the
ground tilts back toward the range (800 km 71077345: 54 % of cells, 11-14 % before CB-8; 3 200 km 12345: 32-35 %,
3-5 % before). `ae0bfd11`'s `slope_away` (carry the inward cut outward, max over eight neighbours) cleared it but drew
straight escarpments up to 347 m and straight 45° river runs where carried cuts meet; a weighted mean brought the moat
back. **Reverted for the build (owner, 2026-12-21: "Revert it, build"; Ruling LA (at)).** Evidence: CB-8 evidence README
sections 16-19 (`cartalith-native/docs/evidence/causal-belts-cb8-rust-2026-12-20/`).

- **Options for the redesign:** (a) carry the cut down the drainage (along `rec`) rather than by distance; (b) limit how
  fast the carried cut may change sideways; (c) accept the moat.
- **Recommended:** (a), one Opus lane with an Opus check, measured on the counter-slope bands and a straight-step count.
