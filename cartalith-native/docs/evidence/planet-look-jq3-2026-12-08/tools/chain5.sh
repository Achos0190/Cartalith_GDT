cd /c/cw/jq3_tools
V="low_k16:low:16;low_k20:low:20;low_k24:low:24;low_k32:low:32;low_k39:low:39.2;low_k48:low:48;low_k64:low:64;fit:peak:1;k64:peak:64"
python -I jq3_run_diag.py C:/cw/jq3_scr diag "810621:40075" "$V" > /c/cw/jq3_run_diag.txt 2>&1
echo done > /c/cw/jq3_chain5.done
