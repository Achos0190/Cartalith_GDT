"""arms.py on|off: lets SMV_OFF=water,copper,ocean,cost,village switch single wraps of compute_civilisation off."""
import sys
from pathlib import Path
F=Path('C:/cw/c6b/cartalith-native/crates/cartalith-godot/src/lib.rs'); O=Path('C:/cw/c6b_smv/lib.orig'); b=F.read_bytes()
def one(b,o,n):
    assert b.count(o)==1,(o,b.count(o)); return b.replace(o,n)
if sys.argv[1]=='on':
    O.write_bytes(b); i=b.index(b'fn compute_civilisation('); h,t=b[:i],b[i:]
    t=one(t,b'gw, gh, sea_level, flow_thresh, world);',b'gw, gh, sea_level, flow_thresh, smv_on("water", world));')
    j=t.index(b'false, world,'); t=t[:j]+b'false, smv_on("copper", world),'+t[j+len(b'false, world,'):]
    t=one(t,b'opts.port_reach, world,',b'opts.port_reach, smv_on("ocean", world),')
    t=one(t,b'cartalith_civ::build_travel_cost(&ws.field, gw, gh, sea_level, world);',b'cartalith_civ::build_travel_cost(&ws.field, gw, gh, sea_level, smv_on("cost", world));')
    t=one(t,b'world, wrap_slope: world,',b'world, wrap_slope: smv_on("village", world),')
    F.write_bytes(h+t+b'\r\n/// smv\r\nfn smv_on(k: &str, world: bool) -> bool { world && !std::env::var("SMV_OFF").is_ok_and(|v| v.split(\',\').any(|x| x == k)) }\r\n')
else: F.write_bytes(O.read_bytes())
