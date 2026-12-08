cd /c/cw/jq3_tools
V="fit:peak:1;k4:peak:4;k16:peak:16;k64:peak:64;low_k4:low:4;low_k16:low:16;w_low_k39:low:39.2;low_k64:low:64"
python -I jq3_run.py C:/cw/jq3_scr sink "810621:40075" "$V" 1.0 0.5 "a:zoom_detail_floor_km:0.02" > /c/cw/jq3_run_sink.txt 2>&1
echo done > /c/cw/jq3_chain3.done
