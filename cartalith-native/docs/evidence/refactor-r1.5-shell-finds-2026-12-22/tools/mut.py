"""One literal mutant per fix, in a project copy: its check must go red. usage: mut.py <copy> [name ...]"""
import pathlib,subprocess,sys,re
sys.stdout.reconfigure(encoding="utf-8")
S=pathlib.Path("C:/cw/shf_run"); C=sys.argv[1]; P=S/C/"godot-project"; ONLY=sys.argv[2:]
W="_waydrawn_probe"; F="_factioncolour_probe"; D="_dragcost_probe"
M=[("undrawn_way_offered","shell/context_broker.gd","			if not app.viewport.overlay.way_drawn(w):\n				continue\n","",W,"desktop"),
   ("only_the_nearest_asked","shell/context_broker.gd","			if not app.viewport.overlay.way_drawn(w):\n				continue\n","			if not app.viewport.overlay.way_drawn(w):\n				break\n",W,"desktop"),
   ("exist_only_forgotten","map_overlay.gd"," or _tl_absent(way)\n","\n",W,"desktop"),
   ("ghosts_offered","map_overlay.gd"," or (way.has(\"tid\") and _tl_ghost_way_tids.has(int(way[\"tid\"])))","",W,"desktop"),
   ("layer_switch_forgotten","map_overlay.gd","	return _show_roads and not _road_left_out(way)","	return not _road_left_out(way)",W,"desktop"),
   ("provinces_not_with_claims","shell/viewport_host.gd","	territory_view.texture = _bridge.territory_texture()\n	overlay.set_border_lines(_bridge.border_lines())\n	_refresh_province_lines()\n","	territory_view.texture = _bridge.territory_texture()\n	overlay.set_border_lines(_bridge.border_lines())\n",F,"desktop"),
   ("whole_map_per_tick","map_overlay.gd","	_visible_local = _visible_local_rect()\n	_build_now(\"settlements\", _desired_key(\"settlements\"))","	queue_redraw()",D,"none"),
   ("pins_not_redrawn","map_overlay.gd","	_visible_local = _visible_local_rect()\n	_build_now(\"settlements\", _desired_key(\"settlements\"))","	pass",D,"none"),
   ("flag_stays_up","shell/engine_bridge.gd","		_thread.wait_to_finish()\n	generating = false\n\n## One line into logcat","		_thread.wait_to_finish()\n\n## One line into logcat","lex","-"),
   ("failed_run_clears_stops","shell/journey_planner_view.gd","_clear_stops(bridge.regenerate_held() or _stops_turned)","_clear_stops(_stops_turned)","flow","-"),
   ("turn_clears_stops","shell/journey_planner_view.gd","_clear_stops(bridge.regenerate_held() or _stops_turned)","_clear_stops(bridge.regenerate_held())","flow","-"),
   ("stops_kept_but_not_turned","shell/journey_planner_view.gd","		d[\"x\"] = at.x\n","","flow","-")]
for n,f,a,b,pr,form in M:
    if ONLY and n not in ONLY: continue
    p=P/f; raw=p.read_bytes(); t=raw.decode().replace("\r\n","\n"); assert t.count(a)==1,(n,t.count(a))
    try:
        p.write_bytes(t.replace(a,b).encode())
        if pr=="lex": subprocess.run([sys.executable,"-I",str(S/"lex.py"),C],capture_output=True); log=(S/"logs"/f"lex_{C}_read.log").read_text(errors="replace")
        elif pr=="flow": subprocess.run([sys.executable,"-I",str(S/"flow.py"),C,"1600x900"],capture_output=True); log=(S/"logs"/f"flow_{C}_1600x900.log").read_text(encoding="utf8",errors="replace")
        else:
            subprocess.run([sys.executable,"-I",str(S/"run.py"),C,pr,form,"560"],capture_output=True); log=(S/"logs"/f"{C}_{pr}_{form}.log").read_text(errors="replace")
    finally: p.write_bytes(raw)
    red=[l for l in log.splitlines() if re.match(r"(WDR|FCO|DRC|LEX|FLOW) FAIL",l)]
    print(n,"KILLED" if red and "Parse Error" not in log and ("RESULT FAIL" in log or "FLOW RESULT" in log) else "SURVIVED/BROKEN",len(red),flush=True); print("\n".join("   "+l[:170] for l in red[:3]),flush=True)
