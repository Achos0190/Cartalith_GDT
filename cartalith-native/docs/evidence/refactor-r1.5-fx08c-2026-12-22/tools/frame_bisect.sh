# which changed shell file moves the three pixels: the mutants' copy with all of the base's files, then with one of this step's at a time
M=C:/cw/f8c_mut/cartalith-native/godot-project/shell; O=C:/cw/f8c_old/cartalith-native/godot-project/shell; R=C:/cw/f8c_run/cartalith-native/godot-project/shell
F="app dcc_shell regenerate_cards right_dock tool_overlay"
for t in none tool_overlay all_but_overlay all; do
  for f in $F; do cp $O/$f.gd $M/; done
  case $t in tool_overlay) cp $R/tool_overlay.gd $M/;; all_but_overlay) for f in app dcc_shell regenerate_cards right_dock; do cp $R/$f.gd $M/; done; echo 'func set_place_ring(_at: Vector2) -> void: pass' >> $M/tool_overlay.gd;; all) for f in $F; do cp $R/$f.gd $M/; done;; esac
  python -I C:/cw/f8c_scr/win1.py run_probe factionhub phone C:/cw/f8c_mut/cartalith-native/godot-project C:/cw/f8c_scr/fr_b_$t
  python -I -W ignore -c "
from PIL import Image, ImageChops
P=lambda x: 'C:/cw/f8c_scr/fr_'+x+'/frames/factionhub/phone/factionhub_phone_relations.png'
a,b=[Image.open(P(x)).convert('RGB') for x in ('base','b_$t')]; d=ImageChops.difference(a,b)
print('$t', sum(1 for p in d.getdata() if p!=(0,0,0)), [a.getpixel((930,y)) for y in (1230,1235,1240)], [b.getpixel((930,y)) for y in (1230,1235,1240)])"
done
