"""The checker's mutants for `r1.5-shell-finds`, literal, in the branch's project copy; restore in `finally`, and the file compared
after it. Each is judged by the BUILDER's probe and, where named, by the checker's leg. usage: python mut5.py <out> [names]"""
import io, pathlib, re, subprocess, sys
F = pathlib.Path("C:/cw/shf_run/fix/godot-project"); R = pathlib.Path("C:/cw/shf_run"); S = "C:/cw/s3v_scr/"
O, V, B, J = "map_overlay.gd", "shell/viewport_host.gd", "shell/engine_bridge.gd", "shell/journey_planner_view.gd"
W, FC, D = ("run", "_waydrawn_probe", "desktop", "WDR"), ("run", "_factioncolour_probe", "desktop", "FCO"), ("run", "_dragcost_probe", "none", "DRC")
flow = ("flow",); lex = ("lex",); sf = lambda leg, head=False: ("sf", leg, head)
M = {
 "c_zoom_rule_forgotten": (O, "	return _way_not_shown(way) or (way.has(", "	return (way.has(", [W]),
 "c_sea_switch_ignored": (O, '		return _show_sea_routes\n	return _show_roads and not', '		return true\n	return _show_roads and not', [W]),
 "d_raster_not_read": (V, '	province_view.texture = _bridge.province_boundary_texture(overlay.layer_visible("coast"))\n	if overlay.has_method("set_province_lines"):', '	if overlay.has_method("set_province_lines"):', [FC, sf("prov")]),
 "d_coast_asked_wrong": (V, '_bridge.province_boundary_texture(overlay.layer_visible("coast"))\n	if overlay', '_bridge.province_boundary_texture(false)\n	if overlay', [FC, sf("prov")]),
 "e_names_layer_built_instead": (O, '	_build_now("settlements", _desired_key("settlements"))\n\n## One faction', '	_build_now("top", _desired_key("top"))\n\n## One faction', [D]),
 "e_same_count_is_no_change": (O, "	if out == _faction_colors:\n", "	if out.size() == _faction_colors.size():\n", [FC]),
 "b_flag_down_before_the_wait": (B, "	if _thread != null and _thread.is_started():\n		_thread.wait_to_finish()\n	generating = false\n", "	generating = false\n", [lex]),
 "s_turn_mark_outlives_the_turn": (J, "		_stops_turned = false)\n", "		pass)\n", [flow, sf("stops", True)]),
 "s_only_x_kept": (J, '		d["x"] = at.x\n', '		d["x"] = floorf(at.x / 2.0)\n', [flow, sf("stops", True)]),
}
def go(j):
    if j[0] == "run": subprocess.run([sys.executable, "-I", str(R/"run.py"), "fix", j[1], j[2], "560"], capture_output=True); log = R/"logs"/f"fix_{j[1]}_{j[2]}.log"
    elif j[0] == "flow": subprocess.run([sys.executable, "-I", str(R/"flow.py"), "fix", "1600x900"], capture_output=True); log = R/"logs"/"flow_fix_1600x900.log"
    elif j[0] == "lex": subprocess.run([sys.executable, "-I", str(R/"lex.py"), "fix"], capture_output=True); log = R/"logs"/"lex_fix_read.log"
    else: subprocess.run([sys.executable, S+"sf.py", "fix", "mut", j[1], *(["--headless"] if j[2] else [])], capture_output=True); log = pathlib.Path(S+"sf/fix_mut/run.log")
    t = log.read_text(encoding="utf-8", errors="replace"); red = [l for l in t.splitlines() if re.match(r"\s*(WDR|FCO|DRC|LEX|FLOW|SF) FAIL", l)]
    return red, bool(re.search(r"RESULT", t)), "Parse Error" in t
f = io.open(sys.argv[1], "a", encoding="utf-8", newline="\n")
for n in sys.argv[2:] or M:
    file, a, b, jobs = M[n]; p = F/file; raw = p.read_bytes(); t = raw.decode("utf-8").replace("\r\n", "\n")
    if t.count(a) != 1: f.write(f"{n} NOT APPLIED {t.count(a)}\n"); f.flush(); continue
    try:
        p.write_bytes(t.replace(a, b).encode("utf-8"))
        for j in jobs:
            red, done, parse = go(j); f.write(f"{n} | {' '.join(str(x) for x in j[:2])} | {'PARSE ERROR' if parse else ('RED %d | %s' % (len(red), red[0][:180]) if red else ('green (SURVIVES)' if done else 'DID NOT FINISH'))}\n"); f.flush()
    finally: p.write_bytes(raw)
    assert p.read_bytes() == raw
f.write("MUT5DONE\n"); f.close()
