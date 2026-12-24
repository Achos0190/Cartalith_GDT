# Religion layer (Ruling LC item 56, owner 2026-12-24)

The leading faith of each area as a colour, how many follow it as the strength, stripes in the second faith where two meet,
a key with the years. One sheet: `religion_layer_sheet.jpg` (look "Natural Vibrant", by the app itself with
`godot-project/tools/religion_drive.gd` through `tools/fennara_drive.py`): an 800 km world and a 12 000 km continent at year 0
and after 300 years and 4x closer; a custom religion (800 km and continent); the tablet; the phone (the offer, year 0, after
300 years, a custom religion).

## Where it is
Layers list, "Political -- faiths" (desktop, phone, tablet: one list). Off by default, not saved (the other layers are not either).
While it shows the territory colour is paled to 30 %, and **the land under the wash is drawn in muted tones** (a shader that reads
the map behind it, takes 82 % of the colour out and keeps the relief), so every colour on land is a faith; uncoloured land is
land nobody lives on. The cursor line shows up to three faiths with their share. Code: `belief_map.rs` (the maths, no Godot),
`religion_layer_bridge.rs`, `shell/religion_wash.gd`.

## The rule
- Each town reaches 1.5 x the distance to its nearest neighbour, between 20 and 150 km (labelled judgements, in the file's header).
  Weight = people x a falling kernel; share per faith = the people-weighted average of the towns around.
- **Inside a people's claimed land the wash goes on past the reach** (one line): every claimed land cell takes the faiths of the six
  nearest towns, weighted by people / (distance + 40 km)^2 so the nearest and largest count most, and its strength falls with the
  distance to the nearest town from full to about a third (0.34) at 300 km. Outside claimed land the reach rule stands, so
  unclaimed land far from every town is uncoloured. Sea and lakes never.
- "No faith" is an answer with a grey tone. Strength: leader share 30 % pale (alpha 0.16) to 95 % full (0.72); stripes full under 55 %, gone over 65 %,
  now opaque in the second faith's colour with a 7 px pitch so that they read on a whole-map view.
- **Custom religions show under their own name and colour** (a row in the key, the hover line, the wash). The engine spreads only the
  built-in faith a custom religion is based on, so the layer moves a town's whole share of that base to the custom religion when the
  town belongs to a nation holding it **and the base is the town's leading faith**. What it cannot tell apart: base-faith followers
  of another nation in such a town count as the custom religion; two nations holding different custom religions on one base each
  colour their own towns, but a mixed town goes by its own nation; a custom religion with a nation but whose base no longer leads
  anywhere shows as the base. At most 8 custom religions are told apart (the rest show as their base).
- Key text: bright on a 95 % opaque panel, contrast 8.55 to 1 (bar 4.5), checked by the drive on every run.

## All new words (checked by `gui_text_words.rs`)
- Layer: "Political -- faiths". Tip: "The leading faith of each area: the colour is the faith, the strength is how many follow it, stripes mark mixed land."
- Note under the political layers: "Faiths shows the leading faith of each area. It needs a run in CIVIL > Religion, and it pales the territory colour while it shows."
- Key: "FAITHS"; "after N years of spread" or "as last run"; "Stripes: a mixed land, in the second faith"; each row a faith name and a percent of all people.
- Before a run: "Faith has not been run for this world as it is now. Run it to see how faiths spread." with the button "Run it (50 years)"
  (it is the CIVIL > Religion run). Others: "There is no world to show faiths on yet." and "This opened world carries no coast data, so faiths cannot be placed. Generate it again."
- Satellite relief tip now says "faiths" too (that look hides the layer).

## Checks
- `cargo test -p cartalith-civ --lib belief_map`: 23 pass. `tools/mutants.py`: 22 of 22 mutants of belief_map.rs killed (the claimed-land fill and the custom move included; five first survived, two of them because a test read the constant it checked, and tests with literal values now kill them). Clippy: no warning on the new lines.
- Drives (desktop 800 km at 2048 cells, continent 12 000 km at 2048, tablet 800 km, phone 800 km): all checks ok, 0 failed. They cover: no run draws
  nothing and offers the run; year 0 draws; a long run does not re-seed and moves the key; the years count; hover names faiths; off restores
  the territory colour; a faction's faith edited after a run gives no layer, and a new run brings it back; custom religions are legend rows
  under their own name; the key keeps 4.5 to 1.
- Time at 2 048 x 1 310 cells, the whole call (key, maths, handing over the pictures), 5 runs: 800 km world (248 towns) 7.2 / 7.3 / 9.0 ms
  (min / median / max); continent (252 towns, claimed land filled, measured while a release build ran on the same PC) 191 / 195 / 214 ms; limit 300 ms.
  Hover reading 1.6 ms on the continent.
- Layer off, against `../refactor-r1.5-merge10-2026-12-23/README.md`: **GT-lod `4207cf25c14503fc`** (130 of 144 tiles, lod.txt), **GT-export `5b3b227ee250afb5`** (12 artifacts),
  **GT-info `6744e633f182a2f8`** (96 tiles), **GT-world: all 1 911 lines identical** to `world_lines.txt` (released tests, as the plan's commands).
  GT-func: the shape tool was **not** run: the tree has no current record to compare with (the latest are of 2026-12-21, before many changes of others).
  The branch only **adds** four things to the Rust side (the module, its `mod` lines, the bridge file with three new `#[func]`s: +1 152 lines, none removed), so no
  existing `#[func]` can have changed shape; `tools/has_func_join.sh` is OK, so no guard lost its function.
- `gui_text_words.rs` 3 pass; layering test 13 pass; `_verify_layers_probe.gd` all pass (11 rows).

## Left, and why
- Export and the 3D view: left alone. The 3D view has no political wash; the export draws its territory colour through its own border shader. Faiths are not in either.
- Hover is in the cursor line, not a Sample-dock row.
- Years in the key are known only for a run made this session (an opened project shows "as last run").
- The muting needs the screen behind it: in the window it works on all three forms; it is not in the export.
