# Label manager LM-0..LM-2: independent verification (Ruling JM), 2026-12-07

Target `3991c651` (Label manager, Ruling JK) with `cb01d5f4` (the selection glow it hooks into), judged against
`LABEL_MANAGER_SCOPE.md` (LM-0, LM-1, LM-2 bars, Q1-Q13 defaults, section 4.6 forms) and the mockup
`design/label-manager-2026-12-07/label-manager.html` (`frames/00_mockup_*`), not against the builder's probe. Nothing was
fixed. Debug DLL built from `3991c651` (and one from its parent for the digests) in a scratch worktree; scratch APPDATA,
LOCALAPPDATA, USERPROFILE and `CARTALITH_CONFIG_PATH`; windowed real input through `tools/lmv_drive.py.txt` (a copy of
`fennara_drive.py` with a `phone393` form) and `tools/lmv_check.gd.txt` (modes desktop, extra, export, form, scale, oldsave,
phonemenu). Logs in `logs/`, frames in `frames/` (JPEG copies; the export tiles are PNG).

## Defects, by severity

| # | Sev | What | Evidence | Scope line |
|---|---|---|---|---|
| D1 | High | Locate on a generated settlement row zooms the full 12 steps (x1.21 to x44.23) and the name is still not drawn; the next Locate inherits that zoom (a continent after it: x160, not drawn). `undrawn_label_keys` always holds a generated settlement key because `_label_below_lod` is true for every generated settlement label (pins draw those names), so the loop can never end early | `frames/04_*`, `frames/05_*`; `logs/run_extra.log` E1 settlement, E2 | 4.3 Locate "zoom raised to its LABEL_CLASS_LOD floor"; Q13; LM-2 bar "Locate leaves the label inside the view" |
| D2 | High | River Locate centres on the bounding-box centre of the whole river polyline (`set_line_labels` bbox), never raises the zoom (river keys are not in `_labels`), and from the fit view the river's name is not laid in the view. Rivers are the largest category (221-325 rows per world) | `frames/06_*`; `run_extra.log` "K river: after Locate the river's NAME is laid inside the view", `run_desktop.log` "K river: Locate leaves the anchor inside the map view" | 4.3 Locate "on its laid run ... zoom is raised"; LM-2 bar "Locate leaves the label inside the view" |
| D3 | Medium | The desktop window (1180 x 760, centred, non-modal) covers the map centre where Locate puts the label: "covers it: true" for every kind; at UI scale 1.5 the window fills the screen. Edit's form in the dock is also behind it. Builder-disclosed leftover; judged a defect because 4.6 says the window stays open for Locate/Edit, which only helps if the target is visible | `frames/03_*`, `frames/08_*`; `run_extra.log` "covered by the window"; `run_scale.log` F6 | 4.6 "Locate / Edit: the window stays open" |
| D4 | Medium | Edit from the WORLD domain: the status line says the form is in the CARTO dock, but `open_category("Labels")` does not switch the domain, so the WORLD dock stays and no label field is on screen | `frames/07_*`; `run_export.log` EX0 (0 fields) | 4.3 Edit "arms the Label tool and opens its form" |
| D5 | Medium | At text size 150 % the rows keep 38 px and each row's second line (category, faction, "hidden") is clipped (46 px needed) | `frames/11_*`; `run_scale.log` F7 | 4.2 Row "a second line (category, faction, hidden)" |
| D6 | Medium | The Delete confirm's text is clipped at the dialog's 380 px with no wrap, so in a mixed Delete the sentence naming the generated rows left alone is cut off on screen (the node text holds it). Cause: shared `DccWidgets.confirm` on desktop (29 call sites) | `frames/09_*`, `frames/10_*`; `run_desktop.log` M2 | 4.3 Delete; LM-2 bar "a mixed bulk Delete reports the generated rows it left" |
| D7 | Low-Medium | Hide then Show on a generated label leaves an override `{hidden:false, label:{full copy}}`: the row counts as edited, Reset is enabled, and the label's look is frozen, so under LM-3's precedence (a label's own edit wins) a later category style will not reach it | `logs/save_checks.txt` (`auto_overrides` of `lmv_hidden.ctl`); the "7 edited" summary in `run_extra.log` | 4.3 Hide/Show; 4.4/LM-3 precedence |
| D8 | Low | The context card on a label has no "Label manager..." entry | `frames/02_*` (`run_desktop.log` line "E4 context card offers" is a false match on the CARTO dock button) | Q1 default; 4.6 "Opened from ... a label's context card" |
| D9 | Low | No sort choice in the group header (the mockup has none either) | `frames/01_*` | Q12 default; 4.2 Sort |
| D10 | Low | No keyboard navigation in the list; focus stays in the search box | `run_extra.log` S3 GAP | Risk 2 (no bar requires it) |
| D11 | Low | The footer Undo is the global `undo_last()`, so it can undo a non-label step; the step name is only in the tooltip, and it is never disabled (the mockup shows it disabled with nothing to undo) | `label_manager_window.gd` `_on_undo` | mockup footer |
| D12 | Low | Type chips stack one per line (the mockup flows them); the SHOW toggles fall below the fold at 1180 x 760 | `frames/01_*` vs `frames/00_mockup_desktop.jpg` | mockup filters column |
| D13 | Low | The ON A LINE tag is set per category (rivers and ranges always, lakes never), not per label: a lake laid along its axis gets none, an unlaid river still has it | `label_bridge/manager.rs` flag bits | 4.2 Row tags |
| D14 | Low (BK) | `POOL_MARGIN` and `LOCATE_MAX_STEPS` name no source; `LOCATE_ZOOM_STEP` duplicates ViewportHost's step instead of naming it; the region-by-province-name lookup in `manager.rs` (first match wins) is untested (the Rust test helper supplies the province itself) | `label_manager_window.gd` constants; `label_bridge.rs` `listing` | Ruling BK |

## Gaps (LM-4, not built; LM-2 is "desktop form first")

- Tablet: the window is modal (exclusive), chips 24 px and Type/Faction 37 px (under 44 dp), no Labels/Style tabs, Locate
  lands behind the modal (`frames/12_*`, `frames/13_*`, `run_tablet.log` F3 GAP).
- Phone 393 x 852: a full-screen sheet; each row's Hide/Reset and the footer Undo lie off-screen right (x 393-481, Undo at
  434), the Faction toggle is clipped; no action line, Filters sheet or return chip (`frames/14_*`, `run_phone393.log` F4, F8).
- Phone MENU > Records lists "Label manager..." and a real tap opens it, but the row sits under the tab bar until the list
  is scrolled (wheel events did not scroll it in the harness; scrolled with `ensure_control_visible`, then tapped):
  `frames/15_*`, `frames/15b_*`, `run_phonemenu.log`.

## Passed

- Rust: full workspace `cargo test --workspace --no-fail-fast -j 4`, 10 353 passed, 0 failed (`logs/cargo_test_workspace_results.txt`);
  counts close, keys unique, rows = generated + hand, one row per named settlement, Unclaimed is -1 never 0, every faction id
  exists, determinism. Seven adversarial tests of my own (empty bridge, all-hand world, hidden survives delete and undo,
  stale and unknown keys, renamed settlement, duplicate keys in a bulk call, hide all then show) pass; not committed, kept as
  `rust_adversarial_tests.patch.txt`. The builder's mutant script grades BUILD_ERROR apart from KILLED.
- Shell, desktop 1600 x 900: opens from Records (real clicks), the CARTO dock and the command index; non-modal; chip
  counts equal the read model; search case-insensitive; group by faction with Unclaimed last; Hide/Show really change the
  map for continent, region, lake, range, landmark, hand and pin-only settlement rows; Reset; Delete plus one Undo; a
  mixed Delete deletes only the hand rows; a 488-row bulk Hide is one undo step and one Undo restores all; Edit > Undo
  refreshes the open window; the minimum 1000 x 460 keeps every control inside; 5 000 rows open in 39.8 ms (37.1..43.7),
  re-bind 0.22 ms, pool 21. Glow on the live map (4 729 px against a no-selection control).
- Saves: save and reopen keep the hand and region hidden flags; an old save's `labels.json` re-saves byte-identical
  (`logs/save_checks.txt`, sha256 `3b154d4be64cc06d` both).
- Export: the copy holds no selection and no hidden label; a hidden region's name (7 657 px) and a hidden settlement's pin
  name (1 063 px) leave the export tile, against shown tiles as the control (`frames/28_*`, `run_export.log` XE0-XE4).
- Tablet F2/F4/F5/F7/F8 and UI scale 1.5 (window on screen, no button off it).
- Switch-off digests: `line_labels_drive.gd` desktop and phone and `labels_cull_dump.gd` equal between the parent's DLL
  and the target's (`logs/digest_compare.txt`). `follow_labels_drive.gd` is not comparable: New World picks a random seed
  per run (980640 vs 333511), so its census differs for that reason; it carries no evidence either way.

## Harness notes

`run_desktop.log`'s B1-B3, C6, C7, C10, S0, G1 and X3 failures are harness cascades (a context card left open, a search
field `type_text(.., "")` did not clear), re-run cleanly in `run_extra.log`; its K settlement/river pixel checks ran at an
inherited x44/x160 zoom where terrain tiles were still streaming. In `run_extra.log` every "Show brings it back" check
whose Locate kept the zoom gives A-C 0 px (continent, region, lake, hand, pin-only settlement, and range from the fit
view); the three that fail (settlement, range, landmark) are the ones whose Locate raised the zoom, so frame A was taken
while the new zoom's terrain streamed in. Not counted as defects. The river's A-B 0 is D2 (its name is not in the box).
