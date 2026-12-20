# Pad 3 serial for 2026-12-20 (mDNS name, unchanged since 12-13). Source this.
export S=adb-b0d6ef06-c3kA8f._adb-tls-connect._tcp
export OUT=C:/Users/Vincent/Cartalith_GDT/cartalith-native/docs/evidence/device-pad-2026-12-20
A() { adb -s $S "$@"; }
# top activity must be Cartalith before any tap batch (MISTAKES: tap a device by coordinates after Back/exit/wait)
top() { A shell 'dumpsys activity activities | grep topResumedActivity' | tr -d '\r'; }
# shot NAME [FULL]: screencap -> OUT/NAME.jpg at 1600 px wide (1 view px = 2.12 device px in landscape)
shot() { A exec-out screencap -p > /c/cw/pad1220/_s.png && python -I "$OUT/tools/shot.py" /c/cw/pad1220/_s.png "$OUT/$1.jpg" ${2:-}; }
# tap in VIEW coordinates (1600-wide frame)
vt() { A shell input tap $(python -c "print(round($1*2.12),round($2*2.12))"); }
# shotc NAME x0 y0 x1 y1: full-resolution crop (view coords) of a fresh screencap
shotc() { A exec-out screencap -p > /c/cw/pad1220/_s.png && python -I -c "
import sys
from PIL import Image
im=Image.open('C:/cw/pad1220/_s.png').convert('RGB'); k=im.width/1600
x0,y0,x1,y1=[round(float(v)*k) for v in sys.argv[2:6]]
im.crop((x0,y0,x1,y1)).save('$OUT/'+sys.argv[1]+'.jpg',quality=90)" "$@"; }
