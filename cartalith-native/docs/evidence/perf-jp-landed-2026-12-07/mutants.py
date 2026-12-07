# Ruling JP mutation run. Exact literal replace of the Nth occurrence, asserted; restore in a finally; the file's hash is
# checked against its pre-run value after every mutant. BUILD_ERROR is reported apart from SURVIVED. Run alone.
import subprocess, hashlib, os, sys, time
ROOT = 'C:/cw/jp-wt/cartalith-native'
CR = ROOT + '/crates/'
env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/jp-target')
def sha(p): return hashlib.sha256(open(p, 'rb').read()).hexdigest()
def cargo(args):
    r = subprocess.run(['cargo', 'test', '--no-fail-fast', '-j', '6'] + args, cwd=ROOT, env=env, capture_output=True, text=True)
    out = r.stdout + r.stderr
    open('C:/cw/jp-run/mut_last.txt','w',encoding='utf-8').write(out)
    if 'error[' in out or 'could not compile' in out: return 'BUILD_ERROR', out
    if 'test result: FAILED' in out or ' FAILED' in out or 'panicked' in out: return 'KILLED', out
    return ('SURVIVED' if r.returncode == 0 else 'KILLED?'), out
W = 'cartalith_jsmath::wrap_index(nx, w as i64)'
G = 'cartalith_jsmath::wrap_index(nx, gw as i64)'
M = [
 # name, file, old, new, nth (0-based; None = must be unique), cargo args
 ('control', None, None, None, None, ['-p', 'cartalith-jsmath']),
 ('jsmath wrap_index v>=w -> v>w', 'cartalith-jsmath/src/lib.rs', '    } else if v >= w {\r\n        v - w', '    } else if v > w {\r\n        v - w', None, ['-p', 'cartalith-jsmath']),
 ('terrain box_v last block full width', 'cartalith-terrain/src/lib.rs', 'let bw = BOX_V_BLOCK.min(w - x0);\r\n        let mut acc', 'let bw = BOX_V_BLOCK;\r\n        let mut acc', None, ['-p', 'cartalith-terrain', '--lib', 'blur_tests']),
 ('terrain box_v window end', 'cartalith-terrain/src/lib.rs', 'let i = (yi + r + 1).clamp(0, hi - 1) as usize;\r\n            let row_in', 'let i = (yi + r).clamp(0, hi - 1) as usize;\r\n            let row_in', None, ['-p', 'cartalith-terrain', '--lib', 'blur_tests']),
 ('terrain box_h wrap end', 'cartalith-terrain/src/lib.rs', 'wrap_index(xi + r + 1, wi)', 'wrap_index(xi + r, wi)', None, ['-p', 'cartalith-terrain', '--lib', 'blur_tests']),
 ('terrain box_h wrap start', 'cartalith-terrain/src/lib.rs', 'wrap_index(xi - r, wi)', 'wrap_index(xi - r + 1, wi)', None, ['-p', 'cartalith-terrain', '--lib', 'blur_tests']),
 ('erosion pop right child on tie (<=)', 'cartalith-erosion/src/lib.rs', 'l + usize::from(e[r].0 < e[l].0)', 'l + usize::from(e[r].0 <= e[l].0)', None, ['-p', 'cartalith-erosion', '--lib', 'minheap']),
 ('erosion pop stop test > not >=', 'cartalith-erosion/src/lib.rs', 'if e[c].0 >= x.0 {', 'if e[c].0 > x.0 {', None, ['-p', 'cartalith-erosion', '--lib', 'minheap']),
 ('erosion push NaN guard removed', 'cartalith-erosion/src/lib.rs', 'debug_assert!(!prio.is_nan(), "MinHeap::push of a NaN priority (value {val})");', 'let _ = val;', None, ['-p', 'cartalith-erosion', '--lib', 'minheap']),
 ('hydrology packed: index above key', 'cartalith-hydrology/src/lib.rs', '((k as u64) << 32) | i as u64', '((i as u64) << 32) | k as u64', None, ['-p', 'cartalith-hydrology', '--lib', 'routing_surface_tests']),
 ('hydrology tie rule reads low bits', 'cartalith-hydrology/src/lib.rs', 'if (top >> 32) as u32 == key(surf[p as usize])', 'if top as u32 == key(surf[p as usize])', None, ['-p', 'cartalith-hydrology', '--lib', 'routing_surface_tests']),
]
for i in range(5):
    M.append(('erosion lib.rs wrap site %d' % i, 'cartalith-erosion/src/lib.rs', W, W.replace('(nx,', '(nx + 1,'), i, ['-p', 'cartalith-erosion']))
for i in range(3):
    M.append(('erosion passes.rs wrap site %d' % i, 'cartalith-erosion/src/passes.rs', W, W.replace('(nx,', '(nx + 1,'), i, ['-p', 'cartalith-erosion']))
for i in range(3):
    old = [G, G, W][i]  # two gw sites and one w site in hydrology
    M.append(('hydrology wrap site %d' % i, 'cartalith-hydrology/src/lib.rs', old, old.replace('(nx,', '(nx + 1,'), (0, 1, 0)[i], ['-p', 'cartalith-hydrology']))
# civ: wb_visit, cc_visit (same literal, 2 occurrences), road_dijkstra_multi (first of 2)
CIVW = 'cartalith_jsmath::wrap_index(nx as i64, gw as i64) as isize'
for i in range(2):
    M.append(('civ wb/cc_visit wrap %d' % i, 'cartalith-civ/src/lib.rs', CIVW, CIVW.replace('nx as i64', 'nx as i64 + 1'), i, ['-p', 'cartalith-civ', '--lib']))
M.append(('civ road_dijkstra_multi wrap', 'cartalith-civ/src/lib.rs', 'cartalith_jsmath::wrap_index((x + dx) as i64, gw as i64) as isize', 'cartalith_jsmath::wrap_index((x + dx + 1) as i64, gw as i64) as isize', 0, ['-p', 'cartalith-civ', '--lib']))
only = sys.argv[1:] 
for name, f, old, new, nth, args in M:
    if only and not any(o in name for o in only): continue
    t0 = time.time()
    if f is None:
        res, out = cargo(args)
        print('MUTANT %-45s %s (%ds)' % (name, 'CONTROL ' + res, time.time() - t0), flush=True); continue
    p = CR + f
    orig = open(p, 'rb').read(); h0 = sha(p)
    try:
        s = orig.decode('utf-8')
        n = s.count(old)
        if nth is None:
            assert n == 1, (name, n)
            s2 = s.replace(old, new)
        else:
            assert n > nth, (name, n, nth)
            idx = -1
            for _ in range(nth + 1): idx = s.index(old, idx + 1)
            s2 = s[:idx] + new + s[idx + len(old):]
        open(p, 'wb').write(s2.encode('utf-8'))
        res, out = cargo(args)
    finally:
        open(p, 'wb').write(orig)
    assert sha(p) == h0, 'restore failed'
    print('MUTANT %-45s %s (%ds)' % (name, res, time.time() - t0), flush=True)
print('RESIDUE CHECK: git diff of mutated files must equal the landed diff; hashes verified per mutant', flush=True)
