cd /c/cw/gtv; export MAXS=300
for f in desktop tablet phone393; do TAG=_old python run.py m7 _m7w_probe $f --headless --out @OUT --fixtures C:/cw/t8/cartalith-native/crates --legs oldp,walk --old C:/cw/m7/old1.ctl; done; echo OLDDONE
