"""Insert REFACTOR_PLAN.md G0-c stage-trace calls into cartalith-engine/src/lib.rs.
Each anchor must occur exactly once; the call goes after the anchor text. Binary mode keeps line ends."""
import sys
p = sys.argv[1]
s = open(p, 'rb').read().decode()
nl = '\r\n' if '\r\n' in s else '\n'
G = '"generate_terrain_inner"'
T = '"tectonic_substrate"'
def call(ind, func, stage, pairs):
    body = ', '.join(f'"{k}" => {v}' for k, v in pairs)
    return f'{ind}cartalith_terrain::stage_trace!({func}, "{stage}", {body});'
edits = [
 # ---- tectonic_substrate (S4a..S4k) ----
 ("        None => (None, None),\n    };\n\n", '    ', T, 'S4a warp', [('warp_x', 'warp_x'), ('warp_y', 'warp_y')]),
 ("        (build_plates(gw, gh, p.tect.seed as u32, tect_plates, p.tect.lloyd, world, world_structure_arg), None, None)\n    };\n", '    ', T, 'S4b plates', [('plates', 'format!("{plates:?}")'), ('window_frame', 'format!("{window_frame:?}")')]),
 ("    } else {\n        assign_plates(gw, gh, world, &plates, warp_x, warp_y)\n    };\n", '    ', T, 'S4c plate_id', [('plate_id', 'plate_id')]),
 ("        Some((crust, relief)) => (Some(crust), Some(relief)),\n        None => (None, None),\n    };\n", '    ', T, 'S4d window crust', [('window_crust', 'window_crust'), ('coast_relief', 'coast_relief')]),
 ("    let stress = cartalith_terrain::compute_stress_typed(gw, gh, world, &plate_id, &plates, tect_vel, p.tect.blur_r, window_crust.as_deref());\n", '    ', T, 'S4e stress', [('stress_field', 'stress.stress_field'), ('boundary_mask', 'stress.boundary_mask'), ('boundary_type', 'stress.boundary_type'), ('shear_field', 'stress.shear_field')]),
 ("    let flexure_field = compute_flexure(gw, gh, &stress.boundary_mask, &stress.stress_field, p.tect.blur_r, world);\n", '    ', T, 'S4f flexure', [('flexure_field', 'flexure_field')]),
 ("        Some(relief) => base_field.iter().zip(&relief).map(|(&b, &r)| b + r).collect(),\n        None => base_field,\n    };\n", '    ', T, 'S4g base field', [('base_raw', 'base_raw'), ('base_field', 'base_field')]),
 ("    let age_field = build_age_field(gw, gh, &stress.boundary_mask);\n", '    ', T, 'S4h age', [('age_field', 'age_field')]),
 ("    let heterogeneity_field = compute_heterogeneity(gw, gh, p.tect.seed, p.map_width_km, world, &age_field, warp_x, warp_y);\n", '    ', T, 'S4i heterogeneity', [('heterogeneity_field', 'heterogeneity_field')]),
 ("        Some(oro)\n    } else {\n        None\n    };\n", '    ', T, 'S4j orogeny', [('oro', 'oro'), ('stamp_before', 'stamps.as_ref().map(|s| &s.0)'), ('zone', 'stamps.as_ref().map(|s| &s.1)'), ('fold', 'stamps.as_ref().map(|s| &s.2)'), ('causal_envelope', 'envelope.is_some()'), ('arc_stamps', 'arc_stamps')]),
 ("        (None, _) => normalize_field(&raw_height),\n    };\n", '    ', T, 'S4k height', [('field', 'field'), ('causal_belt', 'belt_env.is_some()')]),
 # ---- generate_terrain_inner (S1..S25) ----
 ("    let (tect_plates, tect_vel, volc_count) = world_structure_derived(p);\n", '    ', G, 'S1 init', [('tect_plates', 'tect_plates'), ('tect_vel', 'tect_vel'), ('volc_count', 'volc_count')]),
 ("        continental_field: cf.as_slice(),\n    });\n", '    ', G, 'S2 continentality', [('continental_field', 'continental_field')]),
 ("    let tilt = fill_tilt_for(p);\n", '    ', G, 'S3 routing', [('gpu_set', 'gpu_set.is_some()'), ('rough_seed', 'rough_seed'), ('tilt', 'format!("{tilt:?}")')]),
 ("        &mut gpu_stages_used,\n    );\n    let mut field = field;\n", '    ', G, 'S4 substrate', [('field', 'field'), ('plate_id', 'plate_id'), ('base_raw', 'base_raw'), ('age_field', 'age_field'), ('oro', 'oro'), ('window', 'window')]),
 ("    let causal_sea = belt_env.as_ref().map(|b| b.sea);\n", '    ', G, 'S5 arc islands', [('arc_islands', 'arc_islands'), ('causal_sea', 'causal_sea')]),
 ("            belt_weight = Some(belt);\n        }\n    }\n", '    ', G, 'S6 orogen relief', [('ran', 'p.tect.orogen_relief'), ('field', 'field'), ('orogen_belt', 'orogen_belt'), ('belt_weight', 'belt_weight'), ('cb7_cut_m', 'cb7_rock.as_ref().map(|c| &c.1)')]),
 ("        compute_resistance(gw, gh, &plate_id, &plates, &age_field)\n    };\n", '    ', G, 'S7 resistance', [('resistance_field', 'resistance_field')]),
 ("            e.rift_bearing = cartalith_terrain::rift_trend::rift_trend(&plate_id, &plates, gw, gh, world, e.cx, e.cy);\n        }\n    }\n", '    ', G, 'S8 volcanism', [('field', 'field'), ('volcanic_field', 'volcanic_field'), ('edifices', 'format!("{:?}", volcano_trace.as_ref().map(|t| &t.edifices))')]),
 ("        &mut field,\n        &mut impact_field,\n    );\n", '    ', G, 'S9 craters', [('field', 'field'), ('impact_field', 'impact_field'), ('crater_count', 'crater_count')]),
 ("        *v = v.clamp(0.0, world_top);\n    }\n", '    ', G, 'S10 ceiling', [('field', 'field'), ('world_top', 'world_top'), ('early_sea', 'early_sea')]),
 ("        solve_sea(&field)\n    } else {\n        p.sea_level\n    };\n", '    ', G, 'S11 sea level', [('sea_level', 'sea_level')]),
 ("    drop(belt_weight);\n", '    ', G, 'S12 land remap', [('ran', 'p.hypsometry_earth && causal_sea.is_none()'), ('field', 'field'), ('land_at_remap', 'land_at_remap')]),
 ("            super_site = Some(s);\n        }\n    }\n", '    ', G, 'S13 old volcano kinds', [('field', 'field'), ('volcanic_field', 'volcanic_field'), ('super_site', 'format!("{super_site:?}")'), ('edifices', 'format!("{:?}", volcano_trace.as_ref().map(|t| &t.edifices))')]),
 ("    drop(volcano_trace);\n", '    ', G, 'S14 geology', [('rock_top', 'geology.column().map(|c| &c.rock_top)'), ('rock_sub', 'geology.column().map(|c| &c.rock_sub)'), ('contact', 'geology.column().map(|c| &c.contact)'), ('regolith', 'geology.column().map(|c| &c.regolith)'), ('volcanic_setting', 'geology.column().map(|c| &c.volcanic_setting)'), ('volcanoes', 'format!("{volcanoes:?}")')]),
 ("        Some(cartalith_terrain::geology::Construction::Built { .. })\n    );\n", '    ', G, 'S15 construction', [('ran', 'rock_on && p.relief_model'), ('constructed', 'constructed'), ('field', 'field')]),
 ("        compute_flow_with(gw, gh, &route, None, false, world, rough.as_ref())\n    };\n", '    ', G, 'S16 priming drainage', [('flow_area', 'flow_area')]),
 ("            p.climate.current_k,\n        );\n    }\n\n    // `computeFlow(true)` before", None, G, 'S17 priming climate', [('temperature', 'temperature'), ('rainfall', 'rainfall')]),
 ("        compute_flow_with(gw, gh, &route, Some(&rainfall), true, world, rough.as_ref())\n    };\n    if !p.carve_rivers {\n", None, G, 'S18 pre-carve discharge', [('carve', 'p.carve_rivers'), ('flow_discharge', 'flow_discharge')]),
 ("            rock.rebound(&mut geology, &mut field, &pre, gw, gh, p.tect.blur_r, world);\n        }\n        // GF-3", None, G, 'S19a light stream power', [('field', 'field')]),
 ("        rock.threshold_hillslope(&mut geology, &mut field, gw, gh, world, p.map_width_km, sea_level, p.peak_m);\n", '        ', G, 'S19b threshold hillslope', [('field', 'field')]),
 ("        rock.karst(p.geology_karst, &mut geology, &mut field, &rainfall, sea_level, p.peak_m);\n", '        ', G, 'S19c karst', [('field', 'field')]),
 ("            recompute_resistance_after_erosion(&mut resistance_field, &pre, &field, 6.0);\n        }\n        // GF-4 (Ruling CH;", None, G, 'S19d dynamic lithology', [('resistance_field', 'resistance_field')]),
 ("            rock.glacial(&mut geology, &mut resistance_field, &mut field, &temperature, gw, gh, sea_level, world, p);\n        }\n        // GF-4 (`GEOLOGY", None, G, 'S19e rock glacial', [('field', 'field'), ('resistance_field', 'resistance_field')]),
 ("            );\n        }\n        // enforceRiverChannels()", None, G, 'S19f coastal', [('field', 'field')]),
 ("                rfloor[i] = field[i];\n            }\n        }\n", '        ', G, 'S19g channels and carve', [('field', 'field'), ('recv', 'ch.recv'), ('chan', 'ch.chan'), ('intensity', 'ch.intensity'), ('order', 'order'), ('river_mask', 'rmask'), ('river_floor', 'rfloor')]),
 ("        channels = Some(ch);\n", 'BEFORE', G, 'S19h refresh', [('flow_discharge', 'flow_discharge'), ('temperature', 'temperature'), ('rainfall', 'rainfall')]),
 ("        river_floor = Some(rfloor);\n    }\n", '    ', G, 'S19 carve block', [('ran', 'p.carve_rivers'), ('field', 'field')]),
 ("            &mut flow_discharge,\n        );\n    }\n\n    // Owner Ruling CO", None, G, 'S20 erosion passes', [('ran', 'p.passes.any()'), ('field', 'field'), ('resistance_field', 'resistance_field'), ('temperature', 'temperature'), ('rainfall', 'rainfall'), ('flow_discharge', 'flow_discharge')]),
 ("        cartalith_terrain::edifice_pits::fill_edifice_pits(gw, gh, &mut field, &volcanic_field);\n    }\n", '    ', G, 'S21 edifice pit fill', [('ran', 'p.volc.fill_edifice_pits && p.volc.edifice_model'), ('field', 'field')]),
 ("        cartalith_terrain::orogen::breach_belt_pits(gw, gh, &mut field, &mask, sea_level, max_depth);\n    }\n", '    ', G, 'S22 late belt breach', [('field', 'field')]),
 ("        cartalith_terrain::lava_flows::lava_benches(v, &mut field, gw, gh, sea_level, p.map_width_km / gw as f64, m_per_unit);\n    }\n", '    ', G, 'S23 late volcano rows', [('field', 'field'), ('volcanoes', 'format!("{volcanoes:?}")')]),
 ("            *h = lift;\n        }\n    }\n", '    ', G, 'S24 coast hold', [('field', 'field')]),
 ("    crate::progress::finish();\n", '    ', G, 'S25 world state', [('sea_level', 'sea_level'), ('field', 'field'), ('gpu_stages_used', 'format!("{gpu_stages_used:?}")'), ('integrate', 'integrate'), ('rough_seed', 'rough_seed')]),
]
for anchor, ind, func, stage, pairs in edits:
    a = anchor.replace('\n', nl)
    n = s.count(a)
    assert n == 1, (stage, n)
    if ind == 'BEFORE':
        i = s.index(a)
        s = s[:i] + call('        ', func, stage, pairs) + nl + s[i:]
        continue
    if ind is None:
        # insert after the first line-group ending in a closing brace of the anchor: the anchor's first 'k' lines
        # end at the line before the first line that starts with a comment or blank
        lines = anchor.split('\n')
        keep = []
        for ln in lines:
            if ln.strip() == '' or ln.strip().startswith('//') or ln.strip().startswith('if !p.carve'):
                break
            keep.append(ln)
        head = '\n'.join(keep) + '\n'
        ind = keep[-1][:len(keep[-1]) - len(keep[-1].lstrip())]
        i = s.index(a) + len(head.replace('\n', nl))
    else:
        i = s.index(a) + len(a)
    s = s[:i] + call(ind, func, stage, pairs) + nl + s[i:]
open(p, 'wb').write(s.encode())
print('inserted', len(edits))
