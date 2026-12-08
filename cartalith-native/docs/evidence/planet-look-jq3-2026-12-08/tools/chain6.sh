cd /c/cw/jq3_tools
V="low_p100:low:32;low_p101:low:32.3;low_p102:low:32.6;low_p105:low:33.6;low_p110:low:35.2;low_p125:low:40;low_p150:low:48;low_p175:low:56;low_p199:low:63.6"
python -I jq3_run_diag.py C:/cw/jq3_scr phase "810621:40075" "$V" > /c/cw/jq3_run_phase.txt 2>&1
echo done > /c/cw/jq3_chain6.done
