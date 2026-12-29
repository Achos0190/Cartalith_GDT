"""T2-d, commit 2: the tests that go to cartalith-civ call the pass itself, not cartalith-godot's wrapper."""
import os
import pathlib
S=pathlib.Path(os.environ['TREE'] + '/cartalith-native/crates/cartalith-godot/src')
W='compute_civilisation_with(&|_| {}, '
def edit(name,fn):
    f=S/name; raw=f.read_bytes(); crlf=b'\r\n' in raw; t=fn(raw.decode().replace('\r\n','\n'))
    f.write_bytes((t.replace('\n','\r\n') if crlf else t).encode())
def sub(t,a,b,n=1):
    assert t.count(a)==n,(a,t.count(a)); return t.replace(a,b)
def lib(t):
    t=sub(t,'use super::{apply_forced_lakes, coarse_ocean_wind_fields, compute_civilisation, sample_biome_word','use super::{apply_forced_lakes, coarse_ocean_wind_fields, compute_civilisation_with, sample_biome_word')
    t=sub(t,'            compute_civilisation(&ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), forced,','            '+W+'&ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), forced,')
    t=sub(t,'civ_river_network, coarse_ocean_wind_fields, compute_civilisation, harbour_badge,','civ_river_network, coarse_ocean_wind_fields, compute_civilisation, compute_civilisation_with, harbour_badge,')
    t=sub(t,'        compute_civilisation(\n            ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, cultures,','        compute_civilisation_with(\n            &|_| {}, ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, cultures,')
    t=sub(t,'        compute_civilisation(\n            ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], Some(keep),','        compute_civilisation_with(\n            &|_| {}, ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], Some(keep),')
    return t
edit('lib.rs',lib)
edit('crater_keep_out_tests.rs',lambda t:sub(t,'    compute_civilisation(ws,','    '+W+'ws,'))
edit('seam_wiring_civ_tests.rs',lambda t:sub(t,'= compute_civilisation(&ws,','= '+W+'&ws,',2))
