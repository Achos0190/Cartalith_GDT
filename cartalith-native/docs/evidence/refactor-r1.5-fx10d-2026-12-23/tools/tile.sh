F=C:/cw/t8-target/fx10d/j_tile; cd C:/cw/t8/cartalith-native/crates/cartalith-godot
go() { L=$1; shift; mkdir -p $F/$L; env FX_TAG=region800 TILE_REPS=1 TILE_PNG=$F/$L "$@" $F/lib.exe lod_tile_bench --ignored --nocapture --test-threads 1 2>&1 | grep -a PEAK; }
go own FX_SAVE=$F/own; go std FX_STDPOW=1 FX_SAVE=$F/std
for s in field temp rain flow; do go swap_$s FX_SWAP=$s FX_FROM=$F/std; done
python -I -W ignore - <<'P'
from PIL import Image, ImageChops
import array,os
F='C:/cw/t8-target/fx10d/j_tile/'
def d(a,b,n): 
    x=[max(p) for p in ImageChops.difference(*[Image.open(F+l+'/'+n).convert('RGB') for l in(a,b)]).getdata()]; return sum(v>0 for v in x),sum(v>=5 for v in x),max(x)
for n in sorted(f for f in os.listdir(F+'own') if f.endswith('png')):
    print(n,'own against std',d('own','std',n),' '.join(f'own with std {s}: {d("own","swap_"+s,n)}' for s in('field','temp','rain','flow')))
for n in('field','temp','rain','flow'):
    a,b=[array.array('f',open(F+l+'/'+n+'.f32','rb').read()) for l in('own','std')]; q=[(abs(i-j),abs(i-j)/max(abs(i),abs(j),1e-9),k) for k,(i,j) in enumerate(zip(a,b)) if i!=j]
    print(n,'cells that differ',len(q),'largest',max(q,default=None),'by over 1 %',sum(r>.01 for _,r,_ in q),'over 10 %',sum(r>.1 for _,r,_ in q), 'range',max(a))
P
