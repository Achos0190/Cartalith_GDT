# usage: batch.sh TAG SEEDS [--turn]
cd /c/cw/osv2; export RUN_TIMEOUT=1700; T=$1; S=$2; shift 2; O=C:/cw/osv2/$T
R(){ python -I run.py "$1" res://_v_walk2.gd -- "${@:2}"; }
R ${T}_make --step make --seeds $S --out $O "$@" && for k in 1 2 3; do R ${T}_w$k --step walk --k $k --seeds $S --out $O "$@"; done; R ${T}_home --step home --k 4 --seeds $S --out $O "$@"
