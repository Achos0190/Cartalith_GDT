"""FX-06 mutants: put each of the three old `Variant::to` lines back into export_raster.rs and run the source-scan test
(`godot_it variant_type_guard`), which reads the source at run time, so no rebuild is needed. Exact literal, occurs-once
assert, restored in `finally`. Usage: mutants.py <crates/cartalith-godot> <godot_it exe>"""
import hashlib, subprocess, sys
root, exe = sys.argv[1:3]
p = root + "/src/export_raster.rs"
raw = open(p, "rb").read(); nl = b"\r\n" if b"\r\n" in raw else b"\n"
sha = hashlib.sha256(raw).hexdigest()
def run():
    r = subprocess.run([exe, "variant_type_guard"], cwd=root, capture_output=True, text=True)
    return r.returncode, [l.strip() for l in (r.stdout + r.stderr).splitlines() if "export_raster.rs:" in l and ".to::<" in l]
print("control", run())
M = {
 "page": (['let page = match opt_string(&opts, "page") {', '            Ok(p) => p.unwrap_or_default(),', '            Err(e) => return wrong(e),', '        };'],
          'let page = opts.get("page").map(|v| v.to::<GString>().to_string()).unwrap_or_default();'),
 "landscape": (['let landscape = match opt_of::<bool>(&opts, "landscape", "a bool") {', '            Ok(l) => l.unwrap_or(false),', '            Err(e) => return wrong(e),', '        };'],
          'let landscape = opts.get("landscape").is_some_and(|v| v.to::<bool>());'),
 "date": (['let date = match opt_string(&opts, "date") {', '            Ok(d) => d.unwrap_or_default(),', '            Err(e) => return wrong(e),', '        };'],
          'let date = opts.get("date").map(|v| v.to::<GString>().to_string()).unwrap_or_default();'),
}
for n, (new, old) in M.items():
    new = nl.join(x.encode() for x in new); assert raw.count(new) == 1, n
    try:
        open(p, "wb").write(raw.replace(new, old.encode())); c, hits = run()
        print(n, "KILLED" if c and hits else "SURVIVED", hits)
    finally:
        open(p, "wb").write(raw)
assert hashlib.sha256(open(p, "rb").read()).hexdigest() == sha
print("control after", run(), "restored", sha[:12])
