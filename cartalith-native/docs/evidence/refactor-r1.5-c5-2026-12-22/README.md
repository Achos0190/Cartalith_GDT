# R1.5 step C-5 with NQ-6: volcanoes age (CO-1, CO-3, CO-5)

2026-12-22, branch `r1.5-c5` on `c7a3e8d61`. Owner Ruling LC items 8, 11 and 19. The switch is `volc.age_weathering`, off in both
defaults, with no `PARAMS` row (`REFACTOR_PLAN.md` D-2). It stays off until the owner has seen the sheets (OG-2, OG-10).

- The rule and the real volcanoes it was compared with: `VOLCANO_AGE_CALIBRATION_SHEET.md`.
- The owner's pictures: `sheets/`, listed below.
- Off-switch gates: `gates.txt`. Mutants: `mutants.txt`.

## What was mapped first: the ages volcanoes have today

| Kind | Its age in years | Who read it before this step |
|---|---|---|
| Scoria cone, stratovolcano, shield | recorded at the stamp from the volcano's own draw (`respread_age_years`): 10 years to 3.2 million; at the default slider at most about 720 000, hotspot chains to 3.2 million | the colours, the activity state, crater-lake rules, lava flows, and the choice of which cones collapse into calderas. **The shape read the draw, not the years** |
| Dome, maar | its parent's | the colours |
| Supervolcano | its parent's, at least 631 000 | the colours |
| Flood basalt | its parent's, at least 3.2 million | the colours; nothing is stamped |
| A volcano from a table saved before 2026-10-24 | none recorded | read under the old map for colours. **The ageing never guesses it: such a row keeps the age-blind shape** |

## What was built

| Piece | Symbol |
|---|---|
| The law: height, crater and gully share by kind and years | `cartalith_terrain::volcano_age::weathering` |
| The stamp by it | `Edifice::aged`, `Edifice::worn_at`, `stamp_one_volcano` (`EdificeModel::Morphometric::age_weathering`) |
| Calderas | `reprofile_calderas(.., aged)` |
| The supervolcano: its wall worn, its depth not counted twice | `stamp_supervolcano(.., aged)`, `super_years` |
| Domes and maars by their parent; sites unchanged | `late_kinds`, `LateKinds::aged` |
| NQ-6: sites, distances and stamps across a planet's seam | `LateKinds::wrap`, `column`, `apart`, `fill_new_pockets` |
| The deep-zoom furrows by the same share | `RecoveredEdifice::furrows`, `EdificeFrame::with_ages`, `edifice_furrow_at`; `LithoSource::volcano_ages` carries the switch to the tiles |

**Choices worth knowing**

- **A scoria cone wastes as a whole** (Wood 1980). Every other kind loses its height at the summit only, so the ground between
  its gullies stays at the old surface.
- **The gully pattern is today's** (four cells apart, one noise), so the radial fan the owner kept (Ruling JG) does not move.
  Only the depth follows age. A gully never goes below 15 % of the cone's height there, so it cannot dig a pond at the foot.
- **`volc.gully_by_kind` is not read while the ageing is on.** Ruling JG keeps that law off.
- **NQ-6 is behind the same switch.** D-2 would give it none (domes and maars are off on the parity path), but the off gates
  hold planets, and the plan wants wrapped worlds to move once.
- **In the app every stratovolcano of a subduction arc over 10 000 years has a caldera** (Ruling DJ). So an old one shows a
  part-filled caldera, and the summit crater's own fill (gone in about 150 000 years) is hardly ever seen.

## Shared target: two lanes' crates were mixed

`C:/cw/merge-target` is shared by worktrees, and cargo gives a workspace crate the same artifact name in each. My engine was
once linked against another lane's terrain crate (a build error showed it). Every number here comes from builds with
`RUSTC_WORKSPACE_WRAPPER` set to a pass-through of this lane, which gives the workspace crates names of their own. The gates
run before that were run again.

