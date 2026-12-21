"""Crude call graph over cartalith-godot/src: which CALLED #[func]s reach a risky body within 3 hops (self.x( calls)."""
import re, pathlib, sys
SRC = pathlib.Path("C:/cw/g0c2/cartalith-native/crates")
RISK = re.compile(r"std::fs|fs::(read|write|create|remove|rename|copy|metadata)|File::(open|create)|OpenOptions|read_dir|thread::spawn|\.spawn\(|rayon::spawn|std::thread|Command::new|reqwest|ureq|TcpStream|_job_start|job_start|\.install\(|\.request\(|\.request_conformed\(|start_worker|kick|write_atomic|ef9_boost_poll|warm_render_inputs|warm_town_origins|market_job_start|bank_job|\.send\(|bank_points_marker|build_pool|gen_watch::begin|begin_with|spawn_tracked|pool\(\)|lod_prepare|ensure_pool")
bodies = {}
for p in [q for q in SRC.rglob("*.rs") if "/src/" in q.as_posix() and "tests" not in q.name]:
    lines = p.read_text(encoding="utf-8").splitlines()
    i = 0
    while i < len(lines):
        m = re.match(r"\s*(?:pub(?:\([^)]*\))?\s+)?fn\s+([a-z_0-9]+)\s*[<(]", lines[i])
        if m:
            name = m.group(1); depth = 0; started = False; body = []
            j = i
            while j < len(lines):
                l = lines[j]; body.append(l)
                depth += l.count("{") - l.count("}")
                if "{" in l: started = True
                if started and depth <= 0: break
                if not started and l.rstrip().endswith(";"): break
                j += 1
            code = "\n".join(x for x in body if not x.strip().startswith("//"))
            bodies.setdefault(name, []).append((p.name, i + 1, code))
            i = j + 1 if started else i + 1
        else:
            i += 1
STOP = set("get len iter map collect clone is_empty as_ref unwrap_or unwrap_or_default to_string as_str filter push insert contains_key borrow min max new default sum count any all find set to_vec push_str extend into_iter values keys entry and_then ok take first last".split())
def callees(name):
    out = set()
    for _, _, code in bodies.get(name, []):
        out |= set(re.findall(r"(?:self|[a-z_]+)\.([a-z_0-9]+)\(", code)) - STOP
    return out
def risky(name):
    hits = []
    for f, l, code in bodies.get(name, []):
        for m in RISK.finditer(code):
            hits.append(f"{f}:{l}:{m.group(0)}")
    return hits
called = [l.strip() for l in open("C:/cw/g0c2_scr/called.txt") if l.strip()]
for c in called:
    seen = {c: [c]}; frontier = [c]
    for _ in range(2):
        nxt = []
        for f in frontier:
            for g in callees(f):
                if g not in seen:
                    seen[g] = seen[f] + [g]; nxt.append(g)
        frontier = nxt
    for g, path in seen.items():
        r = risky(g)
        if r:
            print(c, "->", "/".join(path), "|", "; ".join(sorted(set(r))[:3]))
