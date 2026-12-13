"""Before | after side-by-sides at half size, labelled, for the evidence folder."""
from PIL import Image, ImageDraw
import sys
B="C:/cw/6t_out/before/%s/full/six_before_%s.png"; A="C:/cw/6t_out/after/%s/full/six_after_%s.png"
OUT=sys.argv[1]
pairs=[("spin_vp","spin_spin_seed_phone"),("spin_vp","spin_spin_group_phone"),("planner_vp","planner_crosshair_phone"),
 ("planner_vp","planner_mode_popup_phone"),("planner_vp","planner_planner_closed_phone"),("timeline_vp","timeline_events_novault_phone"),
 ("timeline_vp","timeline_badge_phone"),("label_vp","label_hold_peek_phone"),("label_vp","label_hold_half_phone")]
for d,n in pairs:
    b=Image.open(B%(d,n)).convert("RGB"); a=Image.open(A%(d,n)).convert("RGB")
    w,h=b.size[0]//2,b.size[1]//2
    im=Image.new("RGB",(w*2+20,h+60),(255,255,255))
    im.paste(b.resize((w,h)),(0,60)); im.paste(a.resize((w,h)),(w+20,60))
    dr=ImageDraw.Draw(im); dr.text((10,20),"BEFORE 849d5f4b",fill=(0,0,0)); dr.text((w+30,20),"AFTER",fill=(0,0,0))
    im.save("%s/sbs_%s.png"%(OUT,n)); print(n)
