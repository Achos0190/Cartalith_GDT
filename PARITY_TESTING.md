# Parity testing

> **The comparison with the HTML is over (Ruling LE, owner, 2026-12-22).** RR-4 (2026-12-28) made the numbers our own record and RR-5
> (2026-12-29) took the HTML's path out of the generator. This page says what the tests hold now and how a number may move. The second half
> is history: how the port was proved against the JS engine, and which later changes of the source it knows.

## What the tests hold

**Our own results at the app's settings.** A test that pins a number pins what `params::defaults`, the settings of a new world, makes or, for
one function, what the app's code returns for the inputs written in the test. No expected value is compared with the HTML any more.

- **Whole worlds.** `cartalith-engine/tests/fixtures/stage_reference_app.txt` holds nine worlds stage by stage (`stage_reference.rs`); the gates of
  `REFACTOR_PLAN.md` §2 hold worlds, saves, exports, coasts and zoom tiles, with one record set in `docs/evidence/refactor-rr-2026-12-28/`.
- **Functions.** Many tests are still named `golden_*`. Their values were first taken from the JS engine; the ones that stayed are those whose
  code the app runs, and they are our record now. `docs/evidence/refactor-rr4-2026-12-28/sorting.tsv` says what became of each of them.
- **`WorldParams::defaults` is a constructor, not a standard.** It holds the original's plain settings, `params::defaults` is built on it, and
  no world of the app is made at it.
- Many of these tests run a table of cases: such a test stops at the first case that fails, and the cases after it do not run. The last case it
  printed is the one that failed; mend it and run the test again before you call the others good.

## How a number may move

1. **A red test means: find the cause.** Never widen a tolerance and never write a record again to make a test green.
2. **A change that is meant to move a world writes the record again in its own commit** and says which lines moved and why. A change of what the
   app makes needs an owner ruling (`DECISIONS.md` §7p).
3. **No switch is made to keep an old result.** The new behaviour replaces the old one. A switch exists when a user may choose, or when a project
   that is opened must keep behaving as it did (`params::LOADS_WHEN_ABSENT`).
4. **Prove that the test sees the code.** Swap the constant or the branch, and the test must go red.
5. **Tolerance.** Height, temperature and flow each have their own; the reason stands beside it. Whole worlds are compared byte for byte, which
   holds on one platform and, for the generator, across devices, because the maths goes through `cartalith-jsmath` (`JS_SEMANTICS_AUDIT.md`).
   The graphics card's paths are judged by the same principle and an equal or better picture (`DECISIONS.md` §7a).

Every test runs under plain `cargo test` with no Godot present; that is why no engine crate may depend on `gdext` (`ARCHITECTURE.md`).

---

# History: how the port was proved

Until RR-4 the port had to reproduce the JS engine's numbers at fixed seeds, within a tolerance per field: Rust and V8 differ on the same formula,
and the pipeline is long, so bit identity did not survive the change of language. The values were read out of the frozen snapshots in
`reference/` by running the engine headlessly (the harness pattern of the source project's `tests/perf/hash_gen1.js`), one test per stage with the
previous stage's known-good output as its input, so that a failure named the stage that broke. The random generator (`mulberry32`) went first and
the noise second, because everything else is drawn from them.

## Deliberate re-baselines are decisions, not failures (`DECISIONS.md` §7n)

*(History since RR-5: nothing in the tests is compared with the source any more. The register below still says what the source changed on purpose.)*

A golden fixture is captured once, against a frozen reference (root
`CLAUDE.md`'s Constraints section). The source engine keeps moving after that
freeze, and `RC_ENGINE_CHANGES.md` documents versions where the owner changed
`field` — the actual generated output, not a rendering detail — on purpose.
Its own words: *"a world generated from the same seed does not come back the
same, which is a decision to carry across deliberately, not a regression to
chase"* (§8.1). A golden test has exactly one failure mode, red, so today
nothing tells a porter *"the source engine re-baselined on purpose and this
port has not caught up"* apart from *"something broke."* This section is the
mechanism that tells them apart. It does not carry any upstream change into
the port by itself, and it makes no claim about which of them already are —
that survey is `OUTSTANDING_WORK.md` §2.9, open.

**The mechanism has two parts, and a re-baseline that has actually reached a
test needs both.**

1. **A named list — the register below.** Before treating a golden failure
   as a regression, check whether the stage it touches is covered by a row
   here. If it is, and the port has not yet ported that change, the failure
   is expected, not a defect — leave the golden alone and port the change
   deliberately (or don't, and say so) rather than chasing the red test.
2. **A marker at the assertion.** The moment a golden test is updated to
   assert output that *reflects* one of these changes — a deliberate
   re-anchor, not merely a gap the port hasn't closed — put a comment
   immediately above the assertion:
   ```
   // RE-BASELINE: v2.XX — RC_ENGINE_CHANGES.md §Y; DECISIONS.md §7n
   ```
   That is what makes the test self-explaining at the point of failure to
   whoever hits it next, without depending on them having read this file
   first.

A golden failure covered by neither — no row here for its version range, no
marker at the assertion — stays a regression until shown otherwise. Red still
defaults to broken.

**Verify a re-baseline claim by isolation, not by the version label.**
`RC_ENGINE_CHANGES.md` proves each of v2.59, v2.60 and v2.61 is caused by its
own named change — and nothing else — by forcing the changed flag equal on
both sides of a diff and getting byte-identical output. Do the same before
adding a row: a version bump can carry more than one change, and the label
alone does not prove which part moved the golden.

### Register: known re-baselines carried from the source engine

First instances, reopened at `RC_ENGINE_CHANGES.md` §8.1 and checked against
its own text 2026-09-20 — that section's own count is *"Eight are deliberate
re-baselines"* (v2.48, v2.50, v2.51, v2.57, v2.59, v2.60, v2.61, and v2.49
above 12 800 km), confirmed here rather than copied from a backlog row.

| Version | What moves | `RC_ENGINE_CHANGES.md` | `DECISIONS.md` |
|---|---|---|---|
| v2.48 | Plate-age distance transform becomes exact and wrap-aware (was a 3×3 chamfer) — moves `ageField`-derived roughness and `resistanceField` | §8.1 (v2.48 row) | §7n |
| v2.50 | Sub-cell crater/volcano amplitude is area-ratio-corrected against the drawn-radius floor, so a floored footprint stops inflating its depth/height budget | §8.1 (v2.50 row) | §7n |
| v2.51 | Crater depth is keyed to real diameter (Pike 1977), not to radius in grid cells | §8.1 (v2.51 row) | §7n |
| v2.57 | `PLATE_BASE_BLUR_K` 0.35 → 0.18 — the coastline stops being the level set of the raw plate polygon | §6i; §8.1 (v2.57 row) | §7n |
| v2.59 | Depression-filled routing (integrated drainage) becomes the default | §6k; §8.1 (v2.59 row) | §7n |
| v2.60 | §6l step 2c's sculpt-derived finishing descent pass (`enforceChannelDescent`/`CHANNEL_DESCENT_CENTRE_HALFW`) is the half that moves `field` — the drawn chains' climb 12.55%→4.33% at the cost of moving 0.74% of the map. (The render stamp's width floor and 4-connectivity, also §6l, are a rendering fix and move no generated value — not part of this register on their own.) | §6l; §6m.4; §8.1 (v2.60 row) | §7n |
| v2.61 | River paint moves to true-coverage alpha with banks; a river-fed pit is gated as a lake by flow, not by local rainfall; v2.60's step 2c digging pass is reverted | §6m (§6m.3–§6m.4); §8.1 (v2.61 row) | §7n |
| v2.49, above `mapWidthKm` 12 800 | The river width scale factor's shared floor stops responding to real km past this extent; `RIVER_WIDTH_MIN_K` becomes its own constant | §8.1 (v2.49 row); §7.11 | §7n |

**Explicitly not in this register:** v2.58 (river selection gains a scale
term). `RC_ENGINE_CHANGES.md` states `hash_gen1.js` vs v2.57 is all identical
there — it moves the rendered river overlay, never a generated value — so it
is a rendering contract (§6j), not a re-baseline. **Corrected 2026-09-20:**
it still changes the visible map at every scale, and `RC_ENGINE_CHANGES.md`
§8.1 files it under the changes that affect generated output — so it is not
that golden testing cannot see it at all, only that **no value a golden
fixture currently asserts can fail on it**, since none of them capture the
rendered river overlay.
