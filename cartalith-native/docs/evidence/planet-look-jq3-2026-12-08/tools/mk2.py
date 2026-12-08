import os
from PIL import Image, ImageDraw
SRC="C:/cw/jq3_frames"; OUT="C:/cw/jq3_ev/frames"
arms=[("s_base","a_base","A base: cap 0.1, H 1"),("s_cap25","b_cap25","B cap 0.25, H 1"),("s_cap50","c_cap50","C cap 0.5, H 1"),("s_h07","d_h07","D H 0.7, cap 0.1"),("s_h05","e_h05","E H 0.5, cap 0.1"),("s_h07c25","f_h07_cap25","F H 0.7, cap 0.25")]
views={"40075":["fit","k4","k16","k64","low_k4","low_k16","w_low_k39","low_k64"],"800":["fit","k4","k16","k64","low_k4","low_k16","low_k64"]}
box=(372,118,1318,848)
indiv={"a_base","b_cap25","d_h07"}
for w,vs in views.items():
    for v in vs:
        tiles=[]
        for src,d,lab in arms:
            im=Image.open(f"{SRC}/{src}/810621_{w}_base_{v}.png").convert("RGB").crop(box)
            if d in indiv and v!="fit":
                os.makedirs(f"{OUT}/{d}",exist_ok=True)
                im.save(f"{OUT}/{d}/{w}_{v}.jpg",quality=60,optimize=True)
            t=im.resize((640,494),Image.LANCZOS); dr=ImageDraw.Draw(t); dr.rectangle((0,0,150,15),fill=(0,0,0)); dr.text((3,2),lab,fill=(255,255,255)); tiles.append(t)
        s=Image.new("RGB",(1920,988))
        for i,t in enumerate(tiles): s.paste(t,((i%3)*640,(i//3)*494))
        s.save(f"{OUT}/sheet_{w}_{v}.jpg",quality=68,optimize=True)
