"""C-7 on: writes the new values of fh_r2_baseline and g1_baseline over the old ones, each with what it was. Reads the two logs of the gates run; every old value must be in the source."""
import re, sys; sys.path.insert(0,'C:/cw/c7f_run')
from ed import File
S='C:/cw/c5/cartalith-native/crates/cartalith-godot/src/'; G='C:/cw/c7f_run/gates_on/'
fh=open(G+'fh.txt',encoding='utf-8',errors='replace').read(); g1=open(G+'g1.txt',encoding='utf-8',errors='replace').read()
row=lambda s:[int(x) for x in s.split(', ')]
def pairs(t): return [(row(a),row(b)) for a,b in re.findall(r'^got \(([\d, ]+)\) want \(([\d, ]+)\)',t,re.M)]
B=' before R1.5 C-7 (2026-12-27); '
def repin(f,ps,names):
    c=dict.fromkeys(names,0)
    for got,want in ps:
        t=lambda r:'('+', '.join([str(x) for x in r[:3]]+['0x%016x'%x for x in r[3:]])+'), // '
        assert got[:3]==want[:3]
        was=[f'{n} was 0x{w:016x}' for n,g,w in zip(names,got[3:],want[3:]) if g!=w]
        for n,g,w in zip(names,got[3:],want[3:]): c[n]+=g!=w
        f.sub('    '+t(want),'    '+t(got)+', '.join(was)+B)
    return c
with File(S+'fh_r2_baseline.rs') as f:
    p=pairs(fh); assert len(p)==14
    c=repin(f,p,['roster','relations','belief','urban']); print('fh',c)
    f.sub("pub(super) const AT_CURRENT: [Row; 20] = [",f"""/// RE-RECORDED 2026-12-27 for R1.5 C-7: the volcanoes under 10 000 years stand on what the ice left (`volc.young_after_ice`), on in the app (ruling pending the
/// owner). On the same tree with it off every pin here held. On: relations moved on {c['relations']} of 20 rows, belief on {c['belief']}, urban on {c['urban']}, the roster on none. The six rows
/// that stand still are the three worlds with no such volcano (`refactor-r1.5-c7-on-2026-12-27/census.txt`). The bars still pass.
pub(super) const AT_CURRENT: [Row; 20] = [""")
with File(S+'g1_baseline.rs') as f:
    p=pairs(g1); assert len(p)==14
    c=repin(f,p,['governments','manpower']); print('g1',c); assert c['governments']==0
    f.sub("const G1_0: [G1Row; 20] = [",f"""/// RE-RECORDED 2026-12-27 for R1.5 C-7 (`volc.young_after_ice` on; attribution in `fh_r2_baseline::AT_CURRENT`'s last note): manpower moved on {c['manpower']} of 20
/// rows, governments on none. No manpower formula moved. Each moved row says what it was.
const G1_0: [G1Row; 20] = [""")
    f.sub("""    assert_eq!((default.within, default.above, default.below), (141, 10, 139), "standing verdicts");""","""    // (141, 10, 139) before R1.5 C-7 (2026-12-27; `volc.young_after_ice`: with it off the line above holds)
    assert_eq!((default.within, default.above, default.below), (146, 9, 135), "standing verdicts");""")
    f.sub("""    assert_eq!(default.eco_above_one, 109,""","""    // 115 after R1.5 C-7 (2026-12-27; 109 with `volc.young_after_ice` off)
    assert_eq!(default.eco_above_one, 115,""")
    f.sub("""    assert_eq!(default.capped, 9,""","""    // 11 after R1.5 C-7 (2026-12-27; 9 with `volc.young_after_ice` off)
    assert_eq!(default.capped, 11,""")
    new=re.findall(r'^EA sweep .*hash (0x[0-9a-f]{16})',g1,re.M); old='0x01124d53a16c276a 0x30c57fb85b0b73e0 0x75b63f32f1afa1bb 0xf2e64198b0b37af2 0x8511a257d0a1bedb 0x92c68adbed558a10'.split(); assert len(new)==6
    for a,b in zip(old,new): f.sub(f'            {a},',f'            {b},')
    f.sub("    let hashes: Vec<u64> = sweep_hash","""    // RE-RECORDED 2026-12-27 for R1.5 C-7 (`volc.young_after_ice` on): the worlds, not the model; with it off every count and hash here held. Every ordered count
    // still reads 290. The six before, in order: %s.
    let hashes: Vec<u64> = sweep_hash"""%', '.join(old))
    f.sub("        (247, 2, 41), // ","        (252, 1, 37), // (247, 2, 41) before R1.5 C-7 (2026-12-27); ")
    f.sub("mob(&sweep[5]), (288, 2, 0), // ","mob(&sweep[5]), (289, 1, 0), // (288, 2, 0) before R1.5 C-7 (2026-12-27); ")
