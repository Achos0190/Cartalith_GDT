#!/bin/bash
S=192.168.1.37:42589; T=C:/cw/d6t14tools
if [ "$1" != "keep" ]; then adb -s $S shell input swipe 540 1975 540 1300 500; sleep 1.5; adb -s $S shell input tap 792 1644; sleep 0.6
 if [ "$1" = "map" ]; then for i in 1 2 3 4 5 6 7 8 9; do adb -s $S shell input tap 592 1644; sleep 0.3; done; fi; fi
sleep 0.6; $T/shot.sh lt >/dev/null
python -I -c "
from PIL import Image
im=Image.open('C:/cw/d6t14tools/lt.png').convert('RGB'); im.crop((900,1610,1070,1680)).save('C:/cw/d6t14tools/lt_val_$2.png')"
adb -s $S shell input tap 984 1240; sleep 6
$T/sfd.sh ab_$2_idle idle 3; $T/sfd.sh ab_$2_drag 400 1300 700 1300 1500; sleep 6; $T/sfd.sh ab_$2_dragback 700 1300 400 1300 1500
