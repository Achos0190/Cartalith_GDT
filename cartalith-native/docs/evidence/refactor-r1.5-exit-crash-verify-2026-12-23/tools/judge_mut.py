"""Feeds exit_check.judge made-up results: every one is a run that must NOT pass (the first two must)."""
import importlib.util,re
s=importlib.util.spec_from_file_location("ec","C:/cw/exitc/cartalith-native/tools/exit_check.py"); m=importlib.util.module_from_spec(s); s.loader.exec_module(m)
L="1 t1 LOAD 7ff0 7ff9 C:\\x\\target\\debug\\cartalith_godot.dll\n"; F="1 t1 LOAD 6ff0 6ff9 C:\\x\\libfennara.windows.dll\n"; U="2 t1 UNLOAD 7ff0 7ff9 C:\\x\\target\\debug\\cartalith_godot.dll\n"; UF=U.replace("target\\debug\\cartalith_godot","libfennara"); T="2 t1 THREADS other=9 with_library_code=%d\n"; E="3 t1 PROCESS EXIT\n"
P="RESULT PASS  checks=9 fails=0\n"
for name,want,a in [("pinned",True,(0,P,L+E)),("unmapped, nobody inside",True,(0,P,L+U+T%0+E)),("old library",False,(0,P,L+U+"2 t1 LIVE thread 4\n"+T%16+E)),
 ("probe failed",False,(0,"RESULT FAIL",L+E)),("empty output",False,(0,"",L+E)),("no log",False,(0,P,"")),("library never loaded",False,(0,P,F+E)),("crash code",False,(0xC0000005,P,L+E)),("negative rc",False,(-1073741819,P,L+E)),
 ("crash line only",False,(0,P,L+"2 t1 CRASH code=c0000005\n"+E)),("no process end",False,(0,P,L)),
 ("unmapped, thread list missing",False,(0,P,L+U+E)),("unmapped, list missing, fennara's list after it",False,(0,P,L+U+UF+T%0+E)),
 ("only an UNLOAD line names it",False,(0,P,U+T%0+E)),("loaded, unmapped clean, loaded again and unmapped under 5",False,(0,P,L+U+T%0+L+U+T%5+E))]:
    ok,why=m.judge(*a); print("ok  " if ok==want else "WRONG",name,"->",ok,why)
