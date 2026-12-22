# Verification by reading of C-1 and the C-2 preparation (2026-12-22)

Read at `a1f1c6f1b` (code `184f00443`) against `0cdc6bbf3`. **Nothing was compiled or run in Rust or Godot.** Five Python scripts read the
sources and the committed records; their outputs are beside them. `inline_diff.py` and `lib_diff.py` import `tok.py` from
`refactor-t8-verify-2026-12-22/`, over an `old/` copy of `0cdc6bbf3`'s sources.

**Verdicts: C-1 MERGE. Preparation MERGE** (no product change found that moves a value). Fixes 1 and 2 below belong in the C-2 lane's
first commit, before it edits a driver; fix 3 before any switch-on.

| # | Point | Verdict | Evidence |
|---|---|---|---|
| 1 | Moved text | CONFIRMED | `inline_diff.txt`: both drivers with every stage inlined, 9 008 old tokens, 8 777 equal. Each other run was read: S7 moved, `Here`, `Routing::of`, new trace rows, repeated `let (gw, gh)`, `as_deref()` dropped, `passes.any()` moved into S20h and S20i, `record_usage` after the coast hold (a device counter; the hold is CPU only). No float expression, evaluation order or draw changed. `any()` is exactly the OR of the seven toggles, so S20a to S20g run when they did |
| 1 | `Here` | CONFIRMED | S18 `!carve or force` = not (`carve and !force`); S19e `rock.on`, still inside the carve gate; S20b and S20c are the old conditions verbatim. The trace row prints the same `ran` |
| 1 | C-1 | CONFIRMED | S6 takes `field` alone by `&mut`, S7 is not handed it; 17 recorded worlds, 1 316 lines equal sorted, only S7's row moved (`records.txt`) |
| 2 | Routing | CONFIRMED | `Routing::of` holds the three expressions the refresh used; `roughness_for` and `fill_tilt_for` are pure in `p`, and `p` is `&` for the whole run. The one caller outside generation is `staleness::recompute_stale`, through the wrapper, on the same live `p` as before, so an edit or an opened project gets what it got |
| 3 | Two tails | CONFIRMED | `tail_causal` equals `tail_reference` token for token (1 203), same signature; the switch is read once; no other crate names it |
| 4 | Order rules | PARTIAL | None is false in the order it protects; C-2 breaks none of the 34 `both` rules. Four are not causes, and real causes are missing (below) |
| 5 | Scan | PARTIAL | The 27 statements hide no process. Three forms still pass unseen, two without even a file diff (below) |
| 6 | No `PARAMS` row | CONFIRMED, and D-2 itself is REFUTED on one point | below |
| 7 | Five doc comments | NOT SETTLED | The T8 README has no point 7 and no list; it was never committed. `fa456bbb0` corrects six statements, all true at the code: who calls the stages; the exception to "does not compile"; `GenState`'s two empty values; which climate the ice reads; who reads S17; currents on by default |
| 8 | Gates | CONFIRMED | Logged tree `b811ce7d` is `184f00443`'s, `a7ff64de` is `e804693d2`'s; only evidence came after. Every gate §2 requires of each step is there. GT-world: 7 of 420 lines differ from lane A's, all `params`. Not run, and said so: GT-save's app route, GT-lod, progress probes. The reference worlds "before each commit" have no log |
| 9 | Rock boundary | PARTIAL | below |

## Point 4: the rules

- **Not causes:** `S5 < S6` (who frees a buffer; the compiler already holds it); `S23b < S23c` (row numbering, I-8); and two reference-only
  lines that describe that order. `S19h < S20b` is also untrue where S20b does not run (rock processes on: the ice is S19e, before S19h) or
  where S19h does not (no carve).
- **C-2 breaks** only the three `reference` lines, as it should.
- **Missing and true today, in both orders** (`rules.txt`: no rule or chain covers them):
  `S13 < S16` (the first climate is of the settled land); `S15 < S19a`; `S19a < S19g1` and `S19c < S19g1` (rivers are traced on the eroded land);
  `S20g < S20h` (clamp after the last pass; only one ignored world sees it); `S20b`, `S21`, `S22`, `S23b` `< S23d` (nothing may pool an active
  crater again, S23d's own doc). `CAUSAL_ORDER_DESIGN.md` §4.2.
- **C-2 must add:** velocity `<` climate on eroded `<` S20b `<` S19f; clamp `<` water sites `<` S23b; S20b, S22, S23b, S23e and S24
  `<` S19g1; S19g `<` closing refresh; S19g `<` S23c.
- The floor of 34 lets the reference lose three rules, and later the causal order as many as C-2 adds. Pin the exact count per order.

## Point 5: what still passes unseen

`scan_holes.py` transcribes the scan; it first reproduces the real driver's 22 stages and 2 plain statements.

1. **`if p.carve_rivers { .. } else if .. { kernel(..) }`.** `block` handles only `else {`; an `else if` tail is dropped in silence. No test
   fails, no file line changes. The doc's "none is skipped" is untrue.
2. **Work inside an argument.** `products` reads the first name only: `s.sea_level + f64::from(st.rainfall[0])`, or
   `&st.rainfall.iter().zip(&st.temperature)..collect::<Vec<_>>()`, scan as the plain value. No diff.
3. **A progress mark moved.** Marks are skipped, so C-2's new places for them are held by nothing in the suite.

Also, by reading: a sub-driver's arguments are not looked at (`tail(p, &settled, None, ..)` passes; the ignored worlds would show it).
Of the plain statements only `belt_frame` does a little work: on a world map it makes the planet frame and applies `belt_zones`. Harmless.

## Point 6: old saves

**Traced.** `save_state` writes every `PARAMS` row. `apply_saved_state` writes `LOADS_WHEN_ABSENT`, then the save's own keys, an explicit
`false` included. So a row that ships while off puts `false` into every project saved meanwhile, and `rules_behind` never offers an update,
because it lists absent keys only. The lane is right.

**D-2's other half does not hold.** It says a key outside `LOADS_WHEN_ABSENT` keeps "`params::defaults`'s: on". It keeps the **live table's**
value, and nothing resets that table on open: the only `self.params = params::defaults()` after start is `reset_params`. `restore_new_world_rules` walks only
`LOADS_WHEN_ABSENT`. So one save with an explicit `false` switches the fix off for every older project opened after it and for every New World,
until restart, and each of those then saves `false`. GT-world cannot see it: its reopen starts from fresh defaults.

**What must happen, for `gen.causal_tail`, `volc.age_weathering`, `crater.own_age`, `volc.young_after_ice`, and any switch C-4, RX-07, RX-08,
CO-10 or C-8 turns out to need:**

| Commit | Content |
|---|---|
| Switch added, off | The `WorldParams` field only. **No `PARAMS` row** |
| Before the first switch-on, once | `apply_saved_state` ends by setting each key of a new list `R15_FIXES` to `defaults()`'s value, whatever the save says; also on its early return for a save without the native block. Test: open a save with `false`, then one without the key; both must read on. The list and the reason go into D-2 |
| Switch on | `defaults()` on, the row, `NOT_OFFERED`, `param_catalogue::EXCLUDED`, `JS_PATHS`, `R15_FIXES`, all together. Never in `LOADS_WHEN_ABSENT` |
| Rollback | Takes the row out with the switch. A revert that leaves the row writes `false` again |

C-7 waits for OG-2, so its row must not exist before the owner's yes. **`crater.age`** is a stored number that changes meaning at C-6b: 0.50 is the
default and stays the middle, so most saves are right, but a stored 0 must read as "slowest", never "no wear". No other switch was added by
R1.5 so far: `causal_tail` is the only new field.

## Point 8: GT-world and new switches

The `params` line folds `format!("{p:?}")` whole. Print one line per field instead, as `switch_dump.rs::flatten` does
(`WDIG|route|params.<field>|digest`), and compare by line name: every recorded line present and equal, every extra line the step's own key.
Do it in its own commit, recording old and new form on one tree.

## Point 9: the rock boundary

- **Fair:** few cells show another rock. The share is of all land, though; of the land that has two beds it is 0.09, 0.58 and 0.17 %. "Nearly always
  the harder cap" holds for two worlds; on the belt world it is 87 % (1 126 of 1 287).
- **Not fair: "the fix is not free".** Typical moves are 1 mm to 2 m. The large ones look like rivers taking another cell, which any tiny change of
  the land can cause. No such control was run.
- **Likely cause, not proved.** Karst lowers exposed limestone by up to 15 m and halves its runoff, so a changed cell can flip a flow direction or
  the channel threshold. `carve_channel_network` then cuts, at each diagonal step, one neighbour (the lower of two) down to the river's floor:
  in a belt with 1.56 km cells that can be a whole valley side. **Second candidate:** a lava dome. Its footprint must be free of river cells, so a river moved
  by one cell moves the dome; at that cell size it is at least 4.7 km wide and 700 to 1 400 m high. The belt breach is not it (50 m cap).
- **To settle it at C-8:** print the five largest cells, the first stage whose trace differs there, and whether `chan` or the volcano table changed; and run
  a control that lifts one cell by 1 mm.

## Fixes

1. `stage_graph.rs::block`: after the gate's block, fail on any rest that is not empty and not `else { .. }`.
2. `products`: accept only a path (`a.b.c`, with `&` or `&mut`), optionally ending in `.as_ref()`, `.as_deref()`, `.as_mut()` or `.is_some()`. That
   covers every argument in the drivers today (`scan_holes.txt`, last line; `Here(..)` and progress marks are handled apart). List sub-driver
   calls as plain statements, and progress marks in the generated rows.
3. D-2 and `apply_saved_state`, as in point 6.
4. The missing order rules, and an exact count.
5. GT-world per field (point 8).
6. Words: the header's "Anything else fails", `block`'s "none is skipped", and the README's "the fix is not free".

## Not settled without building

That the committed gates reproduce; that fixes 1 and 2 compile; the cause in point 9; the point 7 list.
