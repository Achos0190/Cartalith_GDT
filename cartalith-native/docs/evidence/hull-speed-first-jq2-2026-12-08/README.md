# Ruling JQ item 2 (2026-12-08): the planner recommends the faster hull

Evidence only; `cartalith-native/docs/STATUS.md` holds progress.

**The rule.** Under Ruling IP's hull table (`JpPlan::hull_table_io`, the flag a journey already carries and saves), the offered
river stretch's recommended hull is the **fastest fitting hull** (least days on the stretch); cost breaks only an exact tie in
days. Before: the cheapest hull within `RECOMMEND_MARGIN` = 10 % of the fastest. A journey without the table (a saved older
journey) keeps the old rule. Code: `river_stretch::jp_recommend(ranks, speed_first)` with
`RECOMMEND_MARGIN_SPEED_FIRST` = 0.0, called with `plan.hull_table_io` by `jp_river_offers_bounded`,
`jp_plan_full`'s hull choice for a leg with no hull of its own, and the shell's bridge call. The planner's stretch note says
"the fastest" or "the cheapest within 10 % of the fastest" by the same flag.

**Why this rule.** It is the owner's wording (recommend the faster hull among those that fit) in its simplest form: one margin
constant changed from 0.10 to 0.0 where the table is on, the old behaviour untouched elsewhere. The alternatives (a larger
cost-vs-days weighting, a per-party threshold) invent a parameter nobody asked for.

**No section 7p switch for it.** A recommendation is advice shown in the planner, not generated world output: no raster,
save, civilisation figure or golden reads it, and the journey flag that scopes it already exists and is saved. An older
journey keeps its recommendation because its flag is off.

## Census (`measure_current_model_im6`, `HT_HULLS=1 HT_GRID=1`, same worlds before and after)

Shares of the recommended hull per party size (cargo 0 kg, offers 10 at 2048 x 2048):

| party | before | after |
|---|---|---|
| 4 | Dugout 78 %, River Barge 22 % | Dugout 10 %, Longship 70 %, River Barge 20 % |
| 12 | Longship 10 %, Raft 30 %, River Barge 30 %, River Galley 30 % | Longship 70 %, River Barge 30 % |
| 40 | Flatboat 30 %, Longship 40 %, River Barge 30 % | Longship 70 %, River Barge 30 % |
| 150 | Flatboat 44 %, Keelboat 22 %, River Barge 33 % | unchanged (only the hulls that carry 150 are fitting, and the fastest of them was already chosen) |

Pooled over every cell (2048): before Dugout 15.6, Flatboat 21.9, Keelboat 6.2, Longship 14.6, Raft 6.2, River Barge 29.2,
River Galley 6.2 %; after Dugout 2.1, Flatboat 12.4, Keelboat 6.2, **Longship 50.5**, River Barge 28.9 %. The 384 world: before
Longship 18.8, after 64.7 %. Raw lines: `grid_*_before.txt`, `grid_*_after.txt`. H3 (no depth refusal) and H4 (no Flatboat or
Raft upstream) hold in both.

**Reading it.** The Longship is the fastest fitting hull on most legs it fits (the GRIDV rows of the census show 0.76 d against 0.78 to 0.91 d
on the longest leg), so the faster-hull rule makes it the recommendation for most parties it carries. That is the rule doing what
was asked; whether the table's Longship is too good is a table question for the owner, not a rule question. The River
Galley, Raft and Dugout nearly drop out of the recommendations: they are never fastest.

## Mutants (`mutants.txt`)

Passing `false` always (the rule ignored), the margin 0.0 changed to 0.10, the planner's own call site passing `false`, and the
cost tie-break dropped are all red. **Passing `true` always at either call site survives** (J4, J6): on the test fixture the old
four-hull table's Longship beats every other hull by more than 10 %, so the old rule and the fastest agree there (probed over
river orders 3 to 8, party sizes 1 to 40 and both directions); a unit test of `jp_recommend` on ranks built to differ covers
the function with both flags, the wiring of the flag-off side is what has no end-to-end witness.
