cd C:/cw/gtv; export MAXS=600; F="--out @OUT --fixtures C:/cw/t8/cartalith-native/crates"
until grep -q W2DONE /c/cw/m7/w2.txt; do sleep 1; done
python run.py m7 _shellmerge_probe desktop $F --legs ring3d
TAG=_rp python run.py m7 _shellmerge_x_probe rdesk --vleg ringpic
echo W3DONE
