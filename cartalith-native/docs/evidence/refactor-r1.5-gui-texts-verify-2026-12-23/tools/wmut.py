"""The checker's mutants for `tests/gui_text_words.rs`: a developer text put where a user reads it. In the worktree, restored in `finally`."""
import os,pathlib,re,subprocess
W=pathlib.Path("C:/cw/fx08/cartalith-native"); G=W/"godot-project"
env=dict(os.environ,CARGO_TARGET_DIR="C:/cw/fx08-target",CARGO_BUILD_JOBS="3",RAYON_NUM_THREADS="3")
tip='	show_catch.tooltip_text = "Shades the land that drains into this river."'
R=G/"shell/right_dock.gd"
Q={
 "known_word":(R,tip,'	show_catch.tooltip_text = "Shades the land, as this port does."'),
 "capital_The_reference":(R,tip,'	show_catch.tooltip_text = "The reference shades the land that drains into this river."'),
 "engine_object_worker":(R,tip,'	show_catch.tooltip_text = "The engine object belongs to the worker thread until it finishes."'),
 "function_name":(R,tip,'	show_catch.tooltip_text = "Runs river_catchment() over the receiver raster."'),
 "in_a_format_call":(R,tip,'	show_catch.tooltip_text = "Shades the %s of the canvas" % ["land"]'),
 "one_word":(R,'"Show catchment", func','"Unbuilt", func'),
 "outside_shell_map_overlay":(G/"map_overlay.gd",None,'\nvar _gtv_mut := "Not built yet: a text of the map itself"\n'),
 "rust_reason_not_in_the_three":(W/"crates/cartalith-godot/src/erode_bridge.rs",'"No effect: the landform processes this setting belongs to are off."','"Inert in this build: see GEOLOGY_FIRST_SCOPE.md in the reference."'),
 "rust_layer_tip":(W/"crates/cartalith-godot/src/sample_bridge.rs",'"The map without a data layer."','"hypso(): the base map of this port."'),
}
o=open("C:/cw/gtv/wmut.txt","w",encoding="utf-8")
for n,(p,a,b) in Q.items():
    raw=p.read_bytes(); t=raw.decode("utf-8"); nl="\r\n" if "\r\n" in t else "\n"
    try:
        if a is None: new=t+b.replace("\n",nl)
        else:
            assert t.count(a)>=1,n; new=t.replace(a,b,1)
        p.write_bytes(new.encode("utf-8"))
        r=subprocess.run(["cargo","test","-j","3","-q","-p","cartalith-godot","--test","gui_text_words"],cwd=W,env=env,capture_output=True); x=(r.stdout+r.stderr).decode("utf-8","replace")
        m=re.search(r"test result: .*",x); o.write(f"{n} | {'RED' if r.returncode else 'green (SURVIVES)'} | {m.group(0)[:80] if m else x[-200:]}\n"); o.flush()
    finally: p.write_bytes(raw); assert p.read_bytes()==raw
o.write("WMUTDONE\n")
