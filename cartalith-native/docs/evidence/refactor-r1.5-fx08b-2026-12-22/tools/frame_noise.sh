until grep -q "CHAIN3DONE" "$1"; do sleep 5; done
cd C:/cw/fx08/cartalith-native; R=C:/cw/fx08_run/cartalith-native; G=C:/cw/fx08_scr/final
run() { python -I tools/run_probe.py factionhub phone --proj $R/godot-project --out-root $1 --scratch C:/cw/fx08_scr/gui_app --timeout 900; }
mkdir -p C:/cw/fx08_scr/fr_base2 C:/cw/fx08_scr/fr_mine2; run C:/cw/fx08_scr/fr_mine2
rm -f $R/godot-project/shell/regenerate_cards.gd; git archive r1.5-userdata-verify godot-project/shell | tar -x -C $R; run C:/cw/fx08_scr/fr_base2
bash C:/cw/fx08_sync.sh shell/app.gd
for p in "base base2" "mine mine2" "base2 mine2" "base mine2" "base2 mine"; do set -- $p; echo "== $p"; python -I tools/frame_gate.py --masks docs/evidence/refactor-r2-0-2026-12-21/lane-d/masks --ref C:/cw/fx08_scr/fr_$1 --run C:/cw/fx08_scr/fr_$2 --probe factionhub --form phone 2>&1 | grep -E "OUTSIDE|PASS|FAIL" | cut -c1-160; done
echo CHAIN4DONE
