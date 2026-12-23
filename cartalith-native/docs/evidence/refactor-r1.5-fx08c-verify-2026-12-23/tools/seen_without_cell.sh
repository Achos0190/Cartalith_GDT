# The auto-open fault, cause shown: `_waiting_seen` keyed without x and y, on the mutant copy; the leg `edge` must then keep the list shut.
P=C:/cw/f8c_mut/cartalith-native/godot-project; T=C:/cw/fx08c/cartalith-native/docs/evidence/refactor-r1.5-fx08c-verify-2026-12-23/tools
cp $P/shell/app.gd C:/cw/f8c_scr/app.keep; cp $T/_waitverify_probe.* $P/
python -I - <<'PY'
p="C:/cw/f8c_mut/cartalith-native/godot-project/shell/app.gd"; s=open(p,"rb").read().decode()
for a,b in [("_waiting_seen[str(r)] = true","_waiting_seen[str([r['kind'], r.get('id'), r.get('name'), r['reason']])] = true"),("not _waiting_seen.has(str(r))","not _waiting_seen.has(str([r['kind'], r.get('id'), r.get('name'), r['reason']]))")]:
    assert s.count(a)==1; s=s.replace(a,b)
open(p,"wb").write(s.encode())
PY
F8C_PROJ=$P python -I C:/cw/f8c_scr/win1.py _waitverify_probe none:desktop seen --out @OUT/out --fixtures C:/cw/fx08c/cartalith-native/crates --legs edge | tr -d '\r' | grep -E "FLOW FAIL|RESULT|really new|Parse Error"
cp C:/cw/f8c_scr/app.keep $P/shell/app.gd
