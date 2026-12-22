"""How much each variant shows: the spread of brightness inside 1.3 radii of each crater, and its difference from the approved rule.
Run: python -I variant_contrast.py (reads C:/cw/c6b_run/frames_var, the frames of C6_VARIANTS=1 c6b_crater_frames)."""
import csv,sys
from PIL import Image,ImageChops,ImageDraw,ImageStat
S="C:/cw/c6b_run/frames_var/"
R={(r[1],r[2],r[3],r[4]):r for r in csv.reader(open(S+"frames.tsv"),delimiter="\t")}
for (w,k,z,a),r in R.items():
    if a!="today" or k=="region" or z=="x64": continue
    W=480;H=432;q=1.3*float(r[8]); m=Image.new("L",(W,H),0); ImageDraw.Draw(m).ellipse([W/2-q,H/2-q,W/2+q,H/2+q],fill=255)
    im={v:Image.open(S+R[(w,k,z,v)][0]).convert("L") for v in ("today","approved","A","B","C")}
    # contrast inside: standard deviation of brightness within the crater
    print(w,k,z,"D",r[6],"t",r[5],"b",r[7],"r px",r[8],"| contrast",{v:round(ImageStat.Stat(i,m).stddev[0],1) for v,i in im.items()},"| diff to approved",{v:round(ImageStat.Stat(ImageChops.difference(im[v],im["approved"]),m).mean[0],1) for v in ("today","A","B","C")})
