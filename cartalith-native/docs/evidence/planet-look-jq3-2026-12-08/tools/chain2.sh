cd /c/cw/jq3_tools
V="fit:peak:1;k4:peak:4;k16:peak:16;k64:peak:64;low_k4:low:4;low_k16:low:16;w_low_k39:low:39.2;low_k64:low:64"
J="810621:40075,810621:800"
python -I jq3_run.py C:/cw/jq3_scr capfl "$J" "$V" 0.5 "" "base;a:zoom_detail_floor_km:0.008" > /c/cw/jq3_run_capfl.txt 2>&1
python -I jq3_run.py C:/cw/jq3_scr h05 "$J" "$V" "" 0.5 "base;a:zoom_detail_floor_km:0.004" > /c/cw/jq3_run_h05.txt 2>&1
python -I jq3_run.py C:/cw/jq3_scr h07c25 "$J" "$V" 0.25 0.7 "base" > /c/cw/jq3_run_h07c25.txt 2>&1
echo done > /c/cw/jq3_chain2.done
