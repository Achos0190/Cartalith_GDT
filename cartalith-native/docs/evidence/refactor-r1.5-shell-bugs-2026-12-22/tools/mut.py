"""One literal mutant per bug, in a project copy: the probe must go red. usage: mut.py <copy> (run.py's name for it)"""
import pathlib,subprocess,sys,re
S=pathlib.Path("C:/cw/bugs2_run"); C=sys.argv[1]; P=S/C/"godot-project"
M=[("absent_is_drawn","map_overlay.gd","	return _tl_absent(s) or _addon_hidden(s)","	return _addon_hidden(s)","_existonly_probe"),
   ("colours_not_with_places","shell/workspaces/civilization_workspace.gd","	app.viewport.refresh_faction_colors()\n	## Ruling FQ","	## Ruling FQ","_factioncolour_probe"),
   ("lines_not_with_claims","shell/viewport_host.gd","	territory_view.texture = _bridge.territory_texture()\n	overlay.set_border_lines(_bridge.border_lines())","	territory_view.texture = _bridge.territory_texture()","_factioncolour_probe")]
for n,f,a,b,pr in M[:int(sys.argv[2])] if len(sys.argv)>2 else M:
    p=P/f; raw=p.read_bytes(); t=raw.decode().replace("\r\n","\n"); assert t.count(a)==1,(n,t.count(a))
    try:
        p.write_bytes(t.replace(a,b).encode())
        subprocess.run([sys.executable,"-I",str(S/"run.py"),C,pr,"desktop","420"])
    finally: p.write_bytes(raw)
    log=(S/"logs"/f"{C}_{pr}_desktop.log").read_text(errors="replace")
    red=[l for l in log.splitlines() if re.match(r"(EXO|FCO) FAIL",l)]
    print(n,"KILLED" if red and "Parse Error" not in log and "RESULT FAIL" in log else "SURVIVED/BROKEN",len(red)); print("\n".join("   "+l[:170] for l in red[:4]))
