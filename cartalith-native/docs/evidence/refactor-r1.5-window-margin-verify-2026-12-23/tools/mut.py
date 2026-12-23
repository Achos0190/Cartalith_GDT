"""Mutants of the verifier in the copy `mut`: the builder's probe (b) and a leg of the verifier's (v), at the size named."""
import subprocess, pathlib, sys
N=pathlib.Path("C:/cw/wmv_run/new/cartalith-native/godot-project/shell"); D=pathlib.Path("C:/cw/wmv_run/mut/cartalith-native/godot-project/shell")
W="dcc_widgets.gd"
M=[("grows_each_time",W,"	if want != dlg.size:\n		var by","	want += Vector2i(4, 4)\n	if want != dlg.size:\n		var by","1600x900"),
   ("no_limit",W,".ceil()).min(room))",".ceil()))","1280x720"),
   ("title_forgotten",W,"0 if dlg.borderless else dlg.get_theme_constant(\"title_height\", \"Window\")","0","1280x720"),
   ("left_does_not_scroll","new_world_dialog.gd","		left_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED\n","		left_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED\n		left_scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED\n","1280x720")]
def go(tag,res,leg):
    r=subprocess.run([sys.executable,"-I","-X","utf8","C:/cw/wmv_run/run.py","mut",tag,res,"0",leg]+(["--only","new world|save browser|Factions|Quick bar|Travel library|Label manager|prompt"] if leg=="opens" else []),capture_output=True,text=True,encoding="utf-8").stdout.splitlines()
    pathlib.Path(f"C:/cw/wmv_run/mut_{tag}.txt").write_text("\n".join(r),"utf-8"); return r
for name,f,a,b,res in M:
    if len(sys.argv)>1 and name not in sys.argv[1:]: continue
    s=(N/f).read_bytes().decode().replace("\r\n","\n"); assert s.count(a)==1,(name,s.count(a)); keep=(D/f).read_bytes(); (D/f).write_bytes(s.replace(a,b).encode())
    try:
        for who,leg in (("b","p:_window_frame_probe"),("v","opens")):
            r=go(f"{name}_{who}",res if who=="v" else "1600x900",leg); bad=[x for x in r if "FAIL " in x or "CHANGES" in x and who=="v"]
            print(name,who,"red" if bad else "GREEN",len(bad),(bad or r[-1:])[0].strip()[:200],flush=True)
    finally: (D/f).write_bytes(keep)
