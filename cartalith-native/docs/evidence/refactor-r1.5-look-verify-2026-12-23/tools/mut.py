"""The checker's mutants for the look; in the worktree's render.rs, put back in `finally` and compared."""
import pathlib,re,subprocess
P=pathlib.Path("C:/cw/exitc/cartalith-native/crates/cartalith-godot/src/render.rs"); raw=P.read_bytes(); T=raw.decode("utf-8"); nl="\r\n" if "\r\n" in T else "\n"
M={"none":None,
"tiles take the whole map's pixel":("ctx.shelf_km_at_f(wx, wy), ctx.coast_edge_at(wx, wy, hs, cells_per_px)","ctx.shelf_km_at_f(wx, wy), ctx.coast_edge_at(wx, wy, hs, ctx.whole_map_cells_per_px())"),
"the shore half a cell off":("self.gw, self.gh) - 0.5).max(0.0);","self.gw, self.gh) + 0.5).max(0.0);"),
"warm water on the deep sea":("smoothstep(22.0, 28.0, t) * warm * 0.8","smoothstep(22.0, 28.0, t) * 1.0 * 0.8"),
"surf over the edge":("surf * 0.5 * (1.0 - edge)","surf * 0.5"),
"no 80 km limit":(".min(COAST_EDGE_SHELF_KM / km_per_cell)",""),
"no least width in cells":("const COAST_EDGE_CELLS: (f64, f64) = (1.5, 3.0);","const COAST_EDGE_CELLS: (f64, f64) = (0.0, 0.0);"),
"lakes get the edge":("0.95, vig, None, 0.0);","0.95, vig, None, 0.85);"),
"every look by metres":("            sea_by_metres: false,"+nl+"            coast_edge: 0.0,","            sea_by_metres: true,"+nl+"            coast_edge: 0.0,"),
"metres without the sea level":("then(|| peak / denom)","then_some(peak)"),
}
o=open("C:/cw/lkv/mut.txt","w",encoding="utf-8")
try:
    for n,q in M.items():
        t=T
        if q:
            c=T.count(q[0])
            if c<1: o.write(f"{n} | NOT APPLIED\n"); o.flush(); continue
            t=T.replace(q[0],q[1],1)
        P.write_bytes(t.encode("utf-8")); red=[]; ok=0
        for a in (["--test","render_it"],["--lib","planet_look"]):
            r=subprocess.run([r"C:\Program Files\Git\bin\bash.exe","/c/cw/lkv/bt/ct.sh","test","-p","cartalith-godot",*a],capture_output=True); x=(r.stdout+r.stderr).decode("utf-8","replace")
            red+=re.findall(r"^test (\S+) \.\.\. FAILED",x,re.M); m=re.search(r"test result: \w+\. (\d+) passed",x); ok+=int(m[1]) if m else -99999
        o.write(f"{n} | {'RED '+', '.join(red[:4]) if red else 'green'} | passed {ok}\n"); o.flush()
finally: P.write_bytes(raw)
assert P.read_bytes()==raw; o.write("MUTDONE\n")
