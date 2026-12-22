from PIL import Image
import numpy as np, glob, os
E="C:/cw/fx08/cartalith-native/docs/evidence/refactor-r1.5-og11a-2026-12-22/3_maar_lake_biome_band.png"
s=np.array(Image.open(E).convert("RGB")).astype(int); w=576
A=[s[100+4:100+576:9, 20+k*(w+20)+4:20+k*(w+20)+576:9] for k in (0,1)]
for d in sorted(glob.glob("mb/*")):
    k=os.path.basename(d); b=np.array(Image.open(f"mb/{k}/maar_810621.png").convert("RGB")).astype(int); a=np.array(Image.open(f"ma/{k}/maar_810621.png").convert("RGB")).astype(int)
    m=np.abs(a-b).sum(-1); bx=(slice(601-32,601+32),slice(407-32,407+32))
    print(k,"moved",(m>0).sum(),"max",m.max(),"| approved before panel differs",(np.abs(b[bx]-A[0]).sum(-1)>0).sum(),"after panel differs",(np.abs(a[bx]-A[1]).sum(-1)>0).sum())
