import io, subprocess, re
S="C:/cw/vsaf_drive/godot-project/shell/"
M=[
 ("M1 privacy cleared on open", "vault_window.gd", "\t\t_guard_dirty(open_browse)\n\t\treturn\n", "\t\t_guard_dirty(open_browse)\n\t\treturn\n\tprivacy().clear()\n"),
 ("M2 mentions memo off", "engine_bridge.gd", "\tif h == null:\n\t\treturn world_gen.vault_file_mentions", "\tif true:\n\t\treturn world_gen.vault_file_mentions"),
 ("M3 no forget on resume", "app.gd", "\t\t\tVaultWindow.SafConnect.forget_listings()\n", "\t\t\tpass\n"),
 ("M4 no recreate status", "vault_window.gd", 'app.set_status("hint", "%s recreated with your text." % _browse_path.get_file(), "text_ghost")', 'pass'),
]
for name,f,a,b in M:
    p=S+f; orig=io.open(p,encoding='utf-8',newline='').read(); s=orig.replace('\r\n','\n')
    assert s.count(a)==1,name
    try:
        io.open(p,'w',encoding='utf-8',newline='').write(s.replace(a,b).replace('\n','\r\n'))
        subprocess.run(["C:/Program Files/Git/bin/bash.exe","/c/cw/vsaf_drive.sh","mut"])
        log=open("C:/cw/vsaf_drive_mut.log",encoding='utf-8',errors='replace').read()
        fails=[l for l in log.splitlines() if l.startswith("FAIL")]
        print(name, "RED" if fails else "NOT RED", fails[:3], flush=True)
    finally:
        io.open(p,'w',encoding='utf-8',newline='').write(orig)
