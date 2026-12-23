"""The checker's mutants for `_guitext_probe`, in the copy C:/cw/gtv/mut, headless; restore in `finally`, file compared after."""
import io,os,pathlib,re,subprocess,sys
P=pathlib.Path("C:/cw/gtv/mut/godot-project"); R="shell/right_dock.gd"; I="shell/workspaces/infrastructure_workspace.gd"; D="shell/data_manager_window.gd"; W="shell/workspaces/world_workspace.gd"; M="shell/menus.gd"
Q={
 "none":None,
 "river_name_dash":(R,'	var river_name := String(_river.get("name", ""))','	var river_name := ""'),
 "catchment_of_the_trunk":(R,'pts[maxi(0, pts.size() - 2)]','pts[pts.size() - 1]'),
 "defence_of_the_next_place":(R,'int(d["index"]) == index and d.has("defensibility")','int(d["index"]) == index + 1 and d.has("defensibility")'),
 "route_row_opens_the_plain_planner":(I,'func(): app.open_journey_planner_with_route(i))\n	b.alignment','func(): app.open_journey_planner())\n	b.alignment'),
 "packaging_says_ctl":(D,'".zip"','".ctl"'),
 "locked_world_hides_its_way_out":(W,'_finalize_box.visible = DccWidgets.bake_offered or finalized','_finalize_box.visible = DccWidgets.bake_offered'),
 "atlas_menu_back":(M,'	if DccWidgets.bake_offered:\n		_build_atlas_tiles_menu(t)','	if true:\n		_build_atlas_tiles_menu(t)'),
}
f=io.open("C:/cw/gtv/gmut.txt","a",encoding="utf-8",newline="\n")
for n in sys.argv[1:] or Q:
    q=Q[n]
    if q: p=P/q[0]; raw=p.read_bytes(); t=raw.decode("utf-8").replace("\r\n","\n")
    try:
        if q:
            c=t.count(q[1])
            if c<1: f.write(f"{n} NOT APPLIED\n"); f.flush(); continue
            p.write_bytes(t.replace(q[1],q[2],1).encode("utf-8"))
        subprocess.run([sys.executable,"C:/cw/gtv/run.py","mut","_guitext_probe","desktop","--headless","--out","@OUT"],capture_output=True)
        L=open("C:/cw/gtv/logs/mut__guitext_probe_desktop.log",encoding="utf-8",errors="replace").read(); red=[l for l in L.splitlines() if l.startswith("GTXT FAIL")]
        f.write(f"{n} ({c if q else 0}) | {'RED %d | %s'%(len(red),red[0][:170]) if red else ('green' if 'GTXT RESULT' in L else 'DID NOT FINISH')}\n"); f.flush()
    finally:
        if q: p.write_bytes(raw); assert p.read_bytes()==raw
f.write("GMUTDONE\n")
