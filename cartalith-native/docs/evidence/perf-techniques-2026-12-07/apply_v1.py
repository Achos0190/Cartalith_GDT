# Scratch-only edit for the V1 stage benchmark (never committed). Exact literal replaces with counts asserted.
import sys
def rep(path, old, new, count):
    s = open(path, encoding='utf-8').read()
    c = s.count(old)
    assert c == count, (path, old, c, count)
    open(path, 'w', encoding='utf-8', newline='').write(s.replace(old, new))
    print('ok', path, c)
W = "nx = if nx < 0 { nx + w as i64 } else if nx >= w as i64 { nx - w as i64 } else { nx };"
rep('cartalith-erosion/src/lib.rs', "nx = ((nx % w as i64) + w as i64) % w as i64;", W, 5)
rep('cartalith-erosion/src/passes.rs', "nx = ((nx % w as i64) + w as i64) % w as i64;", W, 2)
rep('cartalith-erosion/src/passes.rs', "nx = nx.rem_euclid(w as i64);", W, 1)
G = "nx = if nx < 0 { nx + gw as i64 } else if nx >= gw as i64 { nx - gw as i64 } else { nx };"
rep('cartalith-hydrology/src/lib.rs', "nx = nx.rem_euclid(gw as i64);", G, 1)
rep('cartalith-hydrology/src/lib.rs', "nx = ((nx % gw as i64) + gw as i64) % gw as i64;", G, 1)
rep('cartalith-hydrology/src/lib.rs', "nx = ((nx % w as i64) + w as i64) % w as i64;", W, 1)
# packed u64 key in build_routing_surface_with's open heap (same total order as (u32,u32))
h = 'cartalith-hydrology/src/lib.rs'
rep(h, "let mut open: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();", "let mut open: BinaryHeap<Reverse<u64>> = BinaryHeap::new();\n    let pk = |k: u32, i: u32| ((k as u64) << 32) | i as u64;", 1)
rep(h, "open.push(Reverse((key(surf[i]), i as u32)));", "open.push(Reverse(pk(key(surf[i]), i as u32)));", 1)
rep(h, "let c = match (front, open.peek().copied()) {", "let c = match (front, open.peek().map(|&Reverse(v)| Reverse(((v >> 32) as u32, v as u32)))) {", 1)
rep(h, "open.push(Reverse((key(surf[j]), j as u32)));", "open.push(Reverse(pk(key(surf[j]), j as u32)));", 2)
C = "if nx < 0 { nx + gw } else if nx >= gw { nx - gw } else { nx }"
rep('cartalith-civ/src/lib.rs', "        ((nx % gw) + gw) % gw\n", "        " + C + "\n", 2)
rep('cartalith-civ/src/lib.rs', "(((x + dx) % gw as isize) + gw as isize) % gw as isize", "{ let v = x + dx; if v < 0 { v + gw as isize } else if v >= gw as isize { v - gw as isize } else { v } }", 1)
