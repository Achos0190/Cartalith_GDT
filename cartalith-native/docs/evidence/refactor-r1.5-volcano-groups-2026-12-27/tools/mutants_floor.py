"""The mutants of the second check's points (the stored record, the slider, the sea's readers), run by `mutants.py`'s own body: python -I mutants_floor.py <workspace> <log> [batch ...]"""
import sys, pathlib
src = pathlib.Path(__file__).with_name('mutants.py').read_text(encoding='utf-8'); head, rest = src.split('\nM = [\n', 1); run = rest.split('\n]\n', 1)[1]
exec(head)
C, G = 'crates/cartalith-climate/', 'crates/cartalith-godot/'
SF, EL = T + 'src/sea_floor.rs', E + 'src/lib.rs'
CLI, GOD = ('cartalith-climate',), ('cartalith-godot', '--lib')
SLIDE, WORLD, REOPEN, SHELL = 'the_slider_scales_the_settled_floor', 'a_worlds_sea_is_as_deep_as_earths_and_its_coast_stands', 'a_reopened_world_remembers_whether_its_sea_floor_was_settled', 'the_shell_reads_the_worlds_own_record_of_its_sea_floor'
READS = 'the_currents_and_the_tides_read_a_settled_sea_in_metres'
M = [
 (1, "the slider leaves the mean depth", SF, 'let share = (earths * EARTH_MEAN_DEPTH_M / mean_m).min(1.0);', 'let share = (EARTH_MEAN_DEPTH_M / mean_m).min(1.0);', TER, SLIDE),
 (2, "the slider leaves the line of the trenches", SF, 'let trench = earths * TRENCH_M;', 'let trench = TRENCH_M;', TER, SLIDE),
 (3, "the slider leaves the deepest place", SF, 'earths * EARTH_DEEPEST_M - trench)', 'EARTH_DEEPEST_M - trench)', TER, SLIDE),
 (4, "the slider does nothing", SF, '    (0.5 + 0.5 * ocean_depth) / (0.5 + 0.5 * EARTH_ON_SLIDER)\n', '    let _ = ocean_depth;\n    1.0\n', TER, SLIDE),
 (5, "Earth stands elsewhere on the slider", SF, 'pub const EARTH_ON_SLIDER: f64 = 0.60;', 'pub const EARTH_ON_SLIDER: f64 = 0.50;', TER, SLIDE),
 (1, "the plates' crust is a share of the level", T + 'src/infer.rs', '((sea - mean) / darkest.max(1e-6)).min(1.0);', '((sea - mean) / { let _ = darkest; sea }.max(1e-6)).min(1.0);', TER, 'a_settled_floor_has_deep_plates_too'),
 (6, "a world's slider does nothing", RL, 'earths_depths(p.world_structure.ocean_depth) } else { 1.0 }', 'earths_depths(0.6) } else { 1.0 }', ENG, WORLD),
 (6, "the currents read the shelf in units", EL, 'shelf: cartalith_climate::shelf_over(sea_level, p.sea_floor_earth),', 'shelf: cartalith_climate::SHELF,', ENG, READS),
 (7, "the mudflats read the tide in units", E + 'src/stages/passes.rs', 'unit: cartalith_terrain::sea_floor::ordinary_unit(sea_level, p.sea_floor_earth), ', '', ENG, READS),
 (7, "a world records nothing", EL, '        sea_floor_settled: p.sea_floor_earth,\n', '        sea_floor_settled: false,\n', ENG, WORLD),
 (8, "the preview reads the settled sea by the level", E + 'src/preview.rs', 'encode_heights(&field, sea_level, darkest_depth(sea_level, p.sea_floor_earth))', 'encode_heights(&field, sea_level, sea_level)', ELIB, 'a_settled_floor_keeps_the_coast_and_the_shades'),
 (8, "a picture's floor counts as settled", E + 'src/import.rs', '    params.sea_floor_earth = false;\n', '', ELIB, 'an_imported_sea_floor_is_not_a_settled_one'),
 (8, "a cut-out forgets the record", E + 'src/import.rs', '        sea_floor_settled: p.sea_floor_earth,\n', '        sea_floor_settled: false,\n', ELIB, 'region_as_new_world_keeps_the_record_of_the_sea_floor'),
 (9, "the shelf is a share of the height", C + 'src/lib.rs', 'let shelf = (depth / p.shelf).clamp(0.0, 1.0);', 'let shelf = (depth / 0.12).clamp(0.0, 1.0);', CLI, 'a_settled_sea_has_the_currents_of_an_ordinary_one'),
 (9, "the tide is in units of height", C + 'src/tides.rs', 'out[i] = (a0 * green * coast * p.unit) as f32;', 'out[i] = (a0 * green * coast) as f32;', CLI, 'a_settled_sea_has_the_tides_of_an_ordinary_one'),
 (10, "the tide's depth is in units of height", C + 'src/tides.rs', 'let depth = (sea - h) / p.unit;', 'let depth = sea - h;', CLI, 'a_settled_sea_has_the_tides_of_an_ordinary_one'),
 (11, "a save says settled of every world", G + 'src/substrate.rs', 'sea_floor_settled: ws.sea_floor_settled,', 'sea_floor_settled: true,', GOD, REOPEN),
 (11, "the picture reads the live switch", G + 'src/lib.rs', '        npr.sea_floor = self.sea_floor_settled();', '        npr.sea_floor = self.params.sea_floor_earth;', GOD, SHELL),
 (12, "a save leaves the record out", G + 'src/substrate.rs', 'sea_floor_settled: ws.sea_floor_settled,', 'sea_floor_settled: false,', GOD, REOPEN),
 (12, "a recompute reads the live switch", G + 'src/lib.rs', '        p.sea_floor_earth = self.sea_floor_settled();\n', '', GOD, SHELL),
 (13, "opening forgets the record", G + 'src/substrate.rs', 'sea_floor_settled: m.sea_floor_settled,', 'sea_floor_settled: false,', GOD, REOPEN),
]
exec(run)
