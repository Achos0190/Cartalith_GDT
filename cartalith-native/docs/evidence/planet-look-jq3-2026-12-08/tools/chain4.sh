cd /c/cw/jq3_tools
while [ ! -f /c/cw/jq3_chain3.done ]; do sleep 5; done
V="low_k2:low:2;low_k8:low:8;low_k12:low:12;low_k20:low:20;low_k24:low:24;low_k32:low:32;low_k39:low:39.2;low_k48:low:48;low_k56:low:56;low_k64:low:64"
python -I jq3_run.py C:/cw/jq3_scr ladder "810621:40075" "$V" "" "" "base;a:zoom_detail_km:0" > /c/cw/jq3_run_ladder.txt 2>&1
echo done > /c/cw/jq3_chain4.done
