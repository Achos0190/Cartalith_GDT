//! Opening a project whose height, temperature or rainfall map holds cells that are not numbers (owner Ruling LC items 19 and
//! 22, NQ-5).
//!
//! **Why it exists.** Everything the app computes from a world reads these maps: the lake flood, the hillshade, the tiles, the
//! biomes, the routes. One cell that is NaN or infinite spreads through each of them, and `build_water_bodies` asserts (H-02)
//! that no height is one. The owner's rule is that such a save still opens: the bad cells are filled in from the cells around
//! them, the user is told how many in which map, and the file is left alone until they save.
//!
//! **What counts as damaged:** every value that is not finite. An infinity is treated exactly as a NaN: heights are fractions of
//! a bounded range, so an infinity is no more a height than a NaN is, and clamping it would invent a peak or a trench. A finite
//! but absurd value (`1e30`) is *not* detected: the format states no range, so there is nothing to test it against.
//!
//! **Only these three maps are repaired**, because the rulings name only them. Every other `f32` raster is counted and reported
//! ([`damaged_rasters`]), never changed. So is a temperature or rainfall map without one sound cell: there is nothing to fill
//! it from, and the world opens all the same. A height map without one is refused.
//!
//! **This is a separate entry point, not part of [`read_project`]**, which must keep handing back the archive's own bits: the
//! format tests pin rasters of arbitrary bit patterns, NaNs included, and a re-save tool must not alter what it carries.
//!
//! **Must never:** write to the file, change a finite value, or copy a sound map.

use crate::project::{read_project, ProjectData, Raster, GEOLOGY_RASTERS};
use crate::LoadError;
use std::io::{Read, Seek};
use std::sync::Arc;

/// A repaired copy of a damaged map, from [`repair_grid`].
#[derive(Debug, Clone, PartialEq)]
pub struct GridRepair {
    /// The whole map, `gw * gh`, every value finite; the cells that were sound keep their exact bits.
    pub values: Vec<f32>,
    /// How many cells were filled in, `>= 1`.
    pub cells: usize,
}

/// Fills every cell of `grid` that is not finite from the nearest finite ones, or answers `Ok(None)` for a sound field --
/// read once, not copied, so an undamaged project opens to the bits it was saved with.
///
/// The rule: the damage is filled ring by ring from its rim inwards. Each ring is the damaged cells that touch (sides and
/// corners) a cell with a value, and each takes the mean of those neighbours. A ring's values are all computed before any is
/// written, so the answer does not depend on the order cells are visited. A mean never leaves the range of the cells it came
/// from, so a repair makes no new peak or pit. With `world` the left and right edges are neighbours, as everywhere else on a
/// whole-world map; the top and bottom never are. The limit: a large hole comes back smooth, since the detail is not in the file.
///
/// # Errors
/// [`LoadError::RasterLength`] when the field is not `gw * gh` long, [`LoadError::NoUsableHeights`] when no cell holds a number:
/// there is nothing to fill from, and any flat stand-in would be an invented world.
pub fn repair_grid(grid: &[f32], gw: usize, gh: usize, world: bool) -> Result<Option<GridRepair>, LoadError> {
    if gw.checked_mul(gh) != Some(grid.len()) {
        return Err(LoadError::RasterLength(format!("a map holds {} cells, not {gw} x {gh}", grid.len())));
    }
    let damaged: Vec<usize> = grid.iter().enumerate().filter(|(_, h)| !h.is_finite()).map(|(i, _)| i).collect();
    if damaged.len() == grid.len() {
        return Err(LoadError::NoUsableHeights);
    }
    if damaged.is_empty() {
        return Ok(None);
    }

    let neighbours = |i: usize| {
        let (x, y) = (i % gw, i / gw);
        [(-1i32, -1i32), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)].into_iter().filter_map(move |(dx, dy)| {
            let ny = y.checked_add_signed(dy as isize).filter(|&ny| ny < gh)?;
            let nx = match x.checked_add_signed(dx as isize) {
                Some(nx) if nx < gw => nx,
                _ if world => if dx < 0 { gw - 1 } else { 0 },
                _ => return None,
            };
            Some(ny * gw + nx)
        })
    };

    let mut out = grid.to_vec();
    // Cells already put in a ring, so none is filled twice however many of its neighbours reach it.
    let mut queued = vec![false; out.len()];
    let mut ring: Vec<usize> = damaged.iter().copied().filter(|&i| neighbours(i).any(|j| out[j].is_finite())).collect();
    for &i in &ring {
        queued[i] = true;
    }
    while !ring.is_empty() {
        let filled: Vec<f32> = ring
            .iter()
            .map(|&i| {
                let (sum, n) = neighbours(i).map(|j| f64::from(out[j])).filter(|h| h.is_finite()).fold((0.0, 0.0), |(s, n), h| (s + h, n + 1.0));
                (sum / n) as f32
            })
            .collect();
        for (&i, &h) in ring.iter().zip(&filled) {
            out[i] = h;
        }
        let mut next = Vec::new();
        for &i in &ring {
            for j in neighbours(i) {
                if !out[j].is_finite() && !queued[j] {
                    queued[j] = true;
                    next.push(j);
                }
            }
        }
        ring = next;
    }
    Ok(Some(GridRepair { values: out, cells: damaged.len() }))
}

/// Every `f32` raster of `data` that is not the height map and holds values which are not finite, by its archive path, with the
/// count. For reporting only.
///
/// The geology rasters are left out: `rasters/rock_contact.f32` is NaN **by design** wherever there is no second rock layer
/// (`SAVEFILE_COMPAT.md` §8.4), and the app's own geology reader checks that set and reports it.
pub fn damaged_rasters(data: &ProjectData) -> Vec<(String, usize)> {
    let f = &data.save.fields;
    let core = [
        ("rasters/temperature.f32", f.temperature.as_slice()),
        ("rasters/rainfall.f32", f.rainfall.as_slice()),
        ("rasters/volcanic_field.f32", f.volcanic_field.as_slice()),
        ("rasters/impact_field.f32", f.impact_field.as_slice()),
    ];
    let extra = data.rasters.iter().filter(|(path, _)| !GEOLOGY_RASTERS.contains(&path.as_str())).filter_map(|(path, r)| match r {
        Raster::F32(v) => Some((path.as_str(), v.as_slice())),
        _ => None,
    });
    core.into_iter()
        .chain(extra)
        .map(|(path, v)| (path.to_string(), v.iter().filter(|x| !x.is_finite()).count()))
        .filter(|&(_, cells)| cells > 0)
        .collect()
}

/// `"3 damaged cells in the height map"`, `"1 in the rainfall map"`: one map's part of the message. Only the first one says what
/// is counted.
fn counted(first: bool, cells: usize, map: &str) -> String {
    let what = if first { if cells == 1 { " damaged cell" } else { " damaged cells" } } else { "" };
    format!("{cells}{what} in the {map} map")
}

/// [`read_project`] for **opening** a project: the same reading, then [`repair_grid`] on the height, temperature and rainfall
/// maps before anything can compute from them, and [`damaged_rasters`] reported. What was found is in
/// [`ProjectData::warnings`], in plain words and first, because the shell shows the user the first warning;
/// [`ProjectData::repaired`] says that something was filled in.
///
/// Stored LOD tiles are dropped with a repair: they were drawn from the damaged maps, and their key matches those.
///
/// # Errors
/// Everything [`read_project`] refuses, and what [`repair_grid`] refuses of the heights.
pub fn read_project_repaired<R: Read + Seek>(reader: R) -> Result<ProjectData, LoadError> {
    let mut data = read_project(reader)?;
    let (gw, gh, world) = (data.save.params.gw, data.save.params.gh, data.save.params.world);
    let mut parts: Vec<String> = Vec::new();
    let mut cells = 0;
    let f = &mut data.save.fields;
    for (map, name) in [(&mut f.heightmap, "height"), (&mut f.temperature, "temperature"), (&mut f.rainfall, "rainfall")] {
        let repair = match repair_grid(map, gw, gh, world) {
            // A climate map beyond repair is left and named below; without heights there is no world to open.
            Err(LoadError::NoUsableHeights) if name != "height" => None,
            r => r?,
        };
        if let Some(r) = repair {
            *map = Arc::new(r.values);
            cells += r.cells;
            parts.push(counted(parts.is_empty(), r.cells, name));
        }
    }
    let others = damaged_rasters(&data);
    if !others.is_empty() {
        let list: Vec<String> = others
            .iter()
            .map(|(path, cells)| format!("{} ({cells})", path.trim_start_matches("rasters/").trim_end_matches(".f32").replace('_', " ")))
            .collect();
        data.warnings.insert(0, format!("some saved maps hold damaged cells and were left as they are: {}", list.join(", ")));
    }
    if let Some((last, first)) = parts.split_last() {
        data.repaired = true;
        if data.lod_tiles.take().is_some() {
            data.warnings.push("the stored map tiles were drawn from the damaged map and were left out".to_string());
        }
        let list = if first.is_empty() { last.clone() } else { format!("{} and {last}", first.join(", ")) };
        let were = if cells == 1 { "was" } else { "were" };
        data.warnings.insert(0, format!("{list} {were} filled in from the cells around them; your file is unchanged until you save"));
    }
    Ok(data)
}

/// Unit tests for the repair rule, the report on the other rasters, and the opening entry point.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{lod_source_key, write_project, LodTiles, ProjectWrite};
    use crate::{read_project, SaveFields, SaveParams};
    use std::collections::BTreeMap;
    use std::io::Cursor;

    /// The three values a height can hold that are not a height.
    const BAD: [f32; 3] = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY];

    /// A `gw` x `gh` ramp in which every cell differs, so a value taken from the wrong neighbour shows.
    fn ramp(gw: usize, gh: usize) -> Vec<f32> {
        (0..gw * gh).map(|i| 0.1 + i as f32 * 0.01).collect()
    }

    /// The field's bits, since `NaN != NaN` hides a difference from `==`.
    fn bits(v: &[f32]) -> Vec<u32> {
        v.iter().map(|h| h.to_bits()).collect()
    }

    /// A project of `gw` x `gh` holding `heights`, as the archive's bytes. `edit` may add to the write.
    fn archive(heights: Vec<f32>, gw: usize, gh: usize, world: bool, edit: impl FnOnce(&mut ProjectWrite<'_>)) -> Vec<u8> {
        let n = gw * gh;
        let params = SaveParams { gw, gh, seed: 7, map_width_km: 800.0, sea_level: 0.4, world, origin: None, name: None };
        let fields = SaveFields {
            heightmap: Arc::new(heights),
            temperature: Arc::new(vec![10.0; n]),
            rainfall: Arc::new(vec![0.5; n]),
            volcanic_field: vec![0.0; n],
            impact_field: vec![0.0; n],
            strahler_order: vec![0; n],
        };
        let mut write = ProjectWrite::new(&params, &fields);
        edit(&mut write);
        let mut buf = Vec::new();
        let warnings = write_project(Cursor::new(&mut buf), &write).expect("the fixture writes");
        assert!(warnings.is_empty(), "{warnings:?}");
        buf
    }

    /// Protects: a sound field is not repaired and not copied, whatever finite values it holds -- a negative zero, a
    /// subnormal and an absurd but finite height included.
    #[test]
    fn a_sound_field_is_left_alone() {
        let mut h = ramp(5, 4);
        (h[0], h[1], h[2]) = (-0.0, f32::from_bits(1), 1e30);
        assert_eq!(repair_grid(&h, 5, 4, false).unwrap(), None);
        assert_eq!(repair_grid(&h, 5, 4, true).unwrap(), None);
    }

    /// Protects: one damaged cell takes the mean of its eight neighbours for each of the three bad values, is counted, and
    /// no other cell's bits move. The expected heights are worked out by hand from the literal field.
    #[test]
    fn one_cell_takes_the_mean_of_the_cells_around_it() {
        for bad in BAD {
            #[rustfmt::skip]
            let h = [1.0, 2.0, 3.0,
                     4.0, bad, 6.0,
                     7.0, 8.0, 17.0];
            let got = repair_grid(&h, 3, 3, false).unwrap().expect("damaged");
            assert_eq!(got, GridRepair { values: vec![1.0, 2.0, 3.0, 4.0, 6.0, 6.0, 7.0, 8.0, 17.0], cells: 1 }, "{bad}");
        }
    }

    /// Protects: a corner cell of a region has three neighbours, and on a whole-world map also the two across the seam;
    /// the top and bottom edges never join.
    #[test]
    fn the_seam_joins_only_on_a_world_map() {
        #[rustfmt::skip]
        let h = [f32::NAN, 1.0, 50.0, 10.0,
                 1.0,      1.0, 50.0, 12.0,
                 90.0,    90.0, 90.0, 90.0];
        let at = |world| repair_grid(&h, 4, 3, world).unwrap().unwrap().values[0];
        assert_eq!(at(false), 1.0);
        assert_eq!(at(true), 5.0, "(1 + 1 + 1 + 10 + 12) / 5");
    }

    /// Protects: a hole is filled from its rim inwards, each ring from the one before: a two-cell hole in a single row, both
    /// ends known, takes each cell's own nearest height and not its neighbour's fresh one (which would make the answer
    /// depend on the visiting order).
    #[test]
    fn a_ring_reads_only_the_ring_before_it() {
        let n = f32::NAN;
        let got = repair_grid(&[0.0, n, n, 1.0], 4, 1, false).unwrap().unwrap();
        assert_eq!(got.values, [0.0, 0.0, 1.0, 1.0]);
        let got = repair_grid(&[0.0, n, n, n, 1.0], 5, 1, false).unwrap().unwrap();
        assert_eq!(got, GridRepair { values: vec![0.0, 0.0, 0.5, 1.0, 1.0], cells: 3 });
    }

    /// Protects: a block, a whole row, and a field with a single good cell all come back finite, counted, inside the range of
    /// the sound cells, with every sound cell's bits unmoved, and the same on a second run.
    #[test]
    fn every_shape_of_damage_comes_back_whole() {
        let (gw, gh) = (40usize, 30usize);
        let block: Vec<usize> = (0..100).map(|k| (10 + k / 10) * gw + 12 + k % 10).collect();
        let row: Vec<usize> = (0..gw).map(|x| 15 * gw + x).collect();
        let all_but_one: Vec<usize> = (0..gw * gh).filter(|&i| i != 777).collect();
        for world in [false, true] {
            for (shape, cells) in [("block", &block), ("row", &row), ("all but one", &all_but_one)] {
                let mut h = ramp(gw, gh);
                for (k, &i) in cells.iter().enumerate() {
                    h[i] = BAD[k % 3];
                }
                let good: Vec<f32> = h.iter().copied().filter(|v| v.is_finite()).collect();
                let (lo, hi) = good.iter().fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
                let got = repair_grid(&h, gw, gh, world).unwrap().expect(shape);
                assert_eq!(got.cells, cells.len(), "{shape}");
                assert!(got.values.iter().all(|v| (lo..=hi).contains(v)), "{shape}: outside {lo}..={hi}");
                for i in (0..gw * gh).filter(|&i| h[i].is_finite()) {
                    assert_eq!(got.values[i].to_bits(), h[i].to_bits(), "{shape}: sound cell {i} moved");
                }
                assert_eq!(bits(&repair_grid(&h, gw, gh, world).unwrap().unwrap().values), bits(&got.values), "{shape}");
            }
        }
    }

    /// Protects: a field with no height at all is refused, in words, for each bad value; so is a field of the wrong length,
    /// and a grid whose size overflows, instead of an index panic.
    #[test]
    fn nothing_to_fill_from_is_refused() {
        for bad in BAD {
            let e = repair_grid(&[bad; 6], 3, 2, false).unwrap_err();
            assert!(matches!(e, LoadError::NoUsableHeights), "{e:?}");
            assert!(e.to_string().contains("height map"), "{e}");
        }
        assert!(matches!(repair_grid(&[], 0, 0, false), Err(LoadError::NoUsableHeights)));
        assert!(matches!(repair_grid(&[0.5; 6], 3, 3, false), Err(LoadError::RasterLength(_))));
        assert!(matches!(repair_grid(&[], usize::MAX, 2, false), Err(LoadError::RasterLength(_))));
    }

    /// Protects: a damaged archive opens with finite heights and says so in the first warning with the exact count, while
    /// [`read_project`] still hands back the archive's own bits.
    #[test]
    fn a_damaged_project_opens_repaired_and_says_how_much() {
        let mut h = ramp(8, 6);
        (h[20], h[21], h[22]) = (BAD[0], BAD[1], BAD[2]);
        let buf = archive(h.clone(), 8, 6, true, |_| {});
        assert_eq!(bits(&read_project(Cursor::new(&buf)).unwrap().save.fields.heightmap), bits(&h));

        let got = read_project_repaired(Cursor::new(&buf)).expect("it opens");
        assert_eq!(*got.save.fields.heightmap, repair_grid(&h, 8, 6, true).unwrap().unwrap().values);
        assert_eq!(got.warnings, ["3 damaged cells in the height map were filled in from the cells around them; your file is unchanged until you save"]);

        h[21] = 0.5;
        h[22] = 0.5;
        let got = read_project_repaired(Cursor::new(archive(h, 8, 6, true, |_| {}))).unwrap();
        assert!(got.warnings[0].starts_with("1 damaged cell in the height map was filled in"), "{:?}", got.warnings);
    }

    /// Protects: a sound project opens through the repairing reader to exactly what [`read_project`] reads, with no warning --
    /// on the two committed archives real builds wrote and on the reference app's own flat export.
    #[test]
    fn a_sound_project_opens_unchanged() {
        for bytes in [
            &include_bytes!("../../cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl")[..],
            &include_bytes!("../../cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip")[..],
            &include_bytes!("../tests/fixtures/legacy_records_seed24601.zip")[..],
        ] {
            let plain = read_project(Cursor::new(bytes)).unwrap();
            let opened = read_project_repaired(Cursor::new(bytes)).unwrap();
            assert_eq!(bits(&opened.save.fields.heightmap), bits(&plain.save.fields.heightmap));
            assert_eq!(opened.warnings, plain.warnings);
            // `Debug`, not `==`: a real archive's rock contact is NaN by design, and NaN is not equal to itself.
            assert_eq!(format!("{opened:?}"), format!("{plain:?}"));
        }
    }

    /// Protects: damage in any other raster is named with its count and left as read; the rock contact, NaN by design where
    /// there is one layer, is not called damage; and with both kinds of damage the height map is reported first.
    #[test]
    fn other_damaged_rasters_are_reported_and_not_touched() {
        let bad_rasters = |w: &mut ProjectWrite<'_>| {
            w.raster("rasters/flow_discharge.f32", Raster::F32(vec![1.0, f32::NAN, f32::INFINITY, 4.0]));
            w.raster("rasters/rock_contact.f32", Raster::F32(vec![f32::NAN; 4]));
        };
        let got = read_project_repaired(Cursor::new(archive(ramp(2, 2), 2, 2, false, bad_rasters))).unwrap();
        assert_eq!(damaged_rasters(&got), [("rasters/flow_discharge.f32".to_string(), 2)]);
        assert_eq!(got.warnings, ["some saved maps hold damaged cells and were left as they are: flow discharge (2)"]);
        let Some(Raster::F32(flow)) = got.raster("rasters/flow_discharge.f32") else { panic!("the raster is kept") };
        assert_eq!(bits(flow), bits(&[1.0, f32::NAN, f32::INFINITY, 4.0]));

        let mut h = ramp(2, 2);
        h[3] = f32::NAN;
        let got = read_project_repaired(Cursor::new(archive(h, 2, 2, false, bad_rasters))).unwrap();
        assert_eq!(got.warnings.len(), 2, "{:?}", got.warnings);
        assert!(got.warnings[0].contains("height map") && got.warnings[1].contains("flow discharge"), "{:?}", got.warnings);
    }

    /// Protects: map tiles baked from the damaged heights do not survive the repair. Their stored key matches the damaged
    /// field, so nothing else would drop them, and they would be drawn over the repaired land.
    #[test]
    fn tiles_drawn_from_damaged_heights_are_left_out() {
        let tile = cartalith_spatial::pyramid::ChunkId::new(0, 0, 0);
        let pyramid = |w: &mut ProjectWrite<'_>| {
            w.lod_tiles = Some(LodTiles {
                source_key: lod_source_key(w.params, &w.fields.heightmap),
                producer: "test".into(),
                tile_w: 2,
                tile_h: 2,
                tiles: BTreeMap::from([(tile, vec![9; 12])]),
            });
        };
        let sound = read_project_repaired(Cursor::new(archive(ramp(4, 3), 4, 3, false, pyramid))).unwrap();
        assert!(sound.lod_tiles.is_some(), "a sound project keeps its tiles");
        let mut h = ramp(4, 3);
        h[5] = f32::NAN;
        let buf = archive(h, 4, 3, false, pyramid);
        assert!(read_project(Cursor::new(&buf)).unwrap().lod_tiles.is_some(), "precondition: the reader's own key check keeps them");
        let got = read_project_repaired(Cursor::new(&buf)).unwrap();
        assert!(got.lod_tiles.is_none());
        assert!(got.warnings.last().unwrap().contains("map tiles"), "{:?}", got.warnings);
    }
    /// Protects: temperature and rainfall are repaired by the same rule, each counted in the one message; sound cells keep
    /// their bits; a climate map without one sound cell is named and left while the world still opens.
    #[test]
    fn a_damaged_climate_is_filled_in_too() {
        let buf = |t: Vec<f32>, r: Vec<f32>, h: Vec<f32>| {
            let params = SaveParams { gw: 4, gh: 3, seed: 7, map_width_km: 800.0, sea_level: 0.4, world: true, origin: None, name: None };
            let fields = SaveFields { heightmap: Arc::new(h), temperature: Arc::new(t), rainfall: Arc::new(r), volcanic_field: vec![0.0; 12], impact_field: vec![0.0; 12], strahler_order: vec![0; 12] };
            let mut buf = Vec::new();
            write_project(Cursor::new(&mut buf), &ProjectWrite::new(&params, &fields)).unwrap();
            buf
        };
        let (mut t, mut r, mut h) = (ramp(4, 3), ramp(4, 3), ramp(4, 3));
        (t[5], t[6], r[0], h[11]) = (f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::NAN);
        let got = read_project_repaired(Cursor::new(buf(t.clone(), r.clone(), h))).unwrap();
        assert!(got.repaired);
        assert_eq!(bits(&got.save.fields.temperature), bits(&repair_grid(&t, 4, 3, true).unwrap().unwrap().values));
        assert_eq!(bits(&got.save.fields.rainfall), bits(&repair_grid(&r, 4, 3, true).unwrap().unwrap().values));
        assert_eq!(got.warnings, ["1 damaged cell in the height map, 2 in the temperature map and 1 in the rainfall map were filled in from the cells around them; your file is unchanged until you save"]);

        let got = read_project_repaired(Cursor::new(buf(vec![f32::NAN; 12], r, ramp(4, 3)))).unwrap();
        assert!(got.save.fields.temperature.iter().all(|v| v.is_nan()));
        assert!(got.warnings[0].starts_with("1 damaged cell in the rainfall map was filled in"), "{:?}", got.warnings);
        assert_eq!(got.warnings[1], "some saved maps hold damaged cells and were left as they are: temperature (12)");
        let sound = read_project_repaired(Cursor::new(buf(ramp(4, 3), ramp(4, 3), ramp(4, 3)))).unwrap();
        assert!(!sound.repaired && sound.warnings.is_empty());
    }
}
