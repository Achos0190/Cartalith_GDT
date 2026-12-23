"""Mutants of the second margin pass, in the copy `mut`: a leg of `_window_least_probe` or the builder's probe on a low window must turn red."""
import subprocess, pathlib, sys
N=pathlib.Path("C:/cw/wmv_run/new/cartalith-native/godot-project/shell"); D=pathlib.Path("C:/cw/wmv_run/mut/cartalith-native/godot-project/shell")
W="dcc_widgets.gd"; L="p:_window_least_probe"; F="p:_window_frame_probe"
low=("1600x900",L,["--wleg","low","--ui","1.5"]); least=("1600x900",L,["--wleg","least"]); dock=("1600x900",L,["--wleg","dock","--ui","1.25"]); tab=("1280x720",L,["--wleg","tab"]); frame=("1600x900",F,["--ui","1.5"])
M=[("1_credits_floor","app.gd","		dlg.add_child(scroll)\n	text.owner","		scroll.custom_minimum_size = Vector2(680, 560)\n		dlg.add_child(scroll)\n	text.owner",low),
 ("1_quick_bar_unscrolled","quick_bar_window.gd","		scroll.follow_focus = true\n","		scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED\n",low),
 ("2_3_grip_at_min_size",W,"Vector2i(want).max(_least_size(dlg))","Vector2i(want).max(dlg.min_size)",least),
 ("4_no_least_size",W,"		dlg.min_size = dlg.size / 2\n","		pass\n",least),
 ("5_own_scale_kept","popout_host.gd","			dlg.size = scaled_size(dlg.size, dlg.content_scale_factor, 1.0)\n			dlg.content_scale_factor = 1.0\n","			pass\n",dock),
 ("5_kept_in_pixels",W,"(Vector2(dlg.size.max(_least_size(dlg))) / dlg.content_scale_factor)","Vector2(dlg.size.max(_least_size(dlg)))",dock),
 ("6_focus_not_followed","new_world_dialog.gd","		scroll.follow_focus = true\n","",tab),
 ("no_limit",W,".ceil()).min(room))",".ceil()))",frame),
 ("title_forgotten",W,"0 if dlg.borderless else dlg.get_theme_constant(\"title_height\", \"Window\")","0",low)]
for n,f,a,b,(res,leg,ex) in M:
    if len(sys.argv)>1 and n not in sys.argv[1:]: continue
    s=(N/f).read_bytes().decode().replace("\r\n","\n"); assert s.count(a)==1,(n,s.count(a))
    if sys.argv[1:]==["check"]: continue
    (D/f).write_bytes(s.replace(a,b).encode())
    try:
        r=subprocess.run([sys.executable,"-I","-X","utf8","C:/cw/wmv_run/run.py","mut","m_"+n,res,"0",leg]+ex,capture_output=True,text=True,encoding="utf-8").stdout.splitlines(); bad=[x for x in r if "FAIL  " in x]
        print(n,"KILLED" if bad else "SURVIVED",len(bad),(bad or r[-1:] or [""])[0].strip()[:200],flush=True)
    finally: (D/f).write_bytes((N/f).read_bytes())
