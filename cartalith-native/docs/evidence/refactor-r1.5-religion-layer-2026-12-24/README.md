# Religion layer (Ruling LC item 56, owner 2026-12-24)

The leading faith of each area as a colour, how many follow it as the strength, stripes in the second faith where two meet,
a key with the years. One sheet: `religion_layer_sheet.jpg` (look "Natural Vibrant", by the app itself with
`godot-project/tools/religion_drive.gd` through `tools/fennara_drive.py`): an 800 km world and a 12 000 km continent at year 0
and after 300 years, each 4x closer over a mixed land, and the phone (the offer, year 0, after 300 years).

## Where it is
Layers list, "Political -- faiths" (desktop, phone, tablet: one list). Off by default. Not saved except as the other layers are
(they are not). While it shows the territory colour is paled to 30 %, so the two do not stack. The cursor line shows up to three
faiths with their share. Code: `belief_map.rs` (the maths, no Godot), `religion_layer_bridge.rs`, `shell/religion_wash.gd`.

## The rule
Each town reaches 1.5 x the distance to its nearest neighbour, between 20 and 150 km (a labelled judgement, in the file's header).
A town counts people x a falling weight; share per faith = the people-weighted average of the towns around. Land beyond every
reach stays uncoloured, sea never coloured. "No faith" is an answer with a grey tone. A custom religion shows as the faith it
is based on. Strength: share 30 % pale (alpha 0.16) to 95 % full (0.72); stripes full under 55 %, gone over 65 %.

## All new words (checked by `gui_text_words.rs`)
- Layer: "Political -- faiths". Tip: "The leading faith of each area: the colour is the faith, the strength is how many follow it, stripes mark mixed land."
- Note under the political layers: "Faiths shows the leading faith of each area. It needs a run in CIVIL > Religion, and it pales the territory colour while it shows."
- Key: "FAITHS"; "after N years of spread" or "as last run"; "Stripes: a mixed land, in the second faith"; each row a faith name and a percent of all people.
- Before a run: "Faith has not been run for this world as it is now. Run it to see how faiths spread." with the button "Run it (50 years)"
  (it is the CIVIL > Religion run). Others: "There is no world to show faiths on yet." and "This opened world carries no coast data, so faiths cannot be placed. Generate it again."
- Satellite relief tip now says "faiths" too (that look hides the layer).

## Checks
- `cargo test -p cartalith-civ --lib belief_map`: 19 pass. `tools/mutants.py`: 15 of 15 mutants of belief_map.rs killed (the first run had 2 survivors; two tests added).
  The picture key (`picture_key`) has a test for each input; no mutant of it.
- Drive, desktop 800 km (2048 cells), continent 12 000 km (2048), phone 800 km: all checks ok, 0 failed. They cover: no run draws nothing and offers the run;
  year 0 draws; the long run does not re-seed and moves the key; the years count; hover names faiths; off restores the territory colour;
  a faction's faith edited after a run gives no layer (the sentence), a new run brings it back with another key.
- Time at 2 048 x 1 310 cells (the whole call incl. key and handing over the pictures, 5 runs): continent 9.5 / 9.6 / 10.0 ms (min / median / max),
  phone world (244 towns) 2.0 / 2.1 / 2.5 ms; limit 300 ms. A hover reading 0.09 ms.
- `gui_text_words.rs` 3 pass; `tools/has_func_join.sh` OK; layering test 13 pass (the glue file keeps its maths out of the glue crate); `_verify_layers_probe.gd` all pass (11 rows).
- Not run (by instruction, no full suite): GT-lod, GT-export, GT-info, GT-world, GT-func. No generation, export or save code was touched, so the layer off adds only a hidden node.

## Left, and why
- Export and the 3D view: left alone. The 3D view has no political wash; the export draws its territory colour through its own border shader. Faiths are not in either.
- Hover is in the cursor line, not a Sample-dock row.
- Years in the key are known only for a run made this session (an opened project shows "as last run").
- At 12 000 km the towns sit in clusters, so the wash is pools around them (an honest picture); a wider reach was tried (400 km) and changed nothing, so 150 stays.
- Saved projects: the layer is not saved; other layers are not either.
