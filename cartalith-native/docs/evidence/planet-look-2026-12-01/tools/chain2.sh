cd /c/cw/pl_tools2
V="fit:peak:1;k3p3:peak:3.3;k7p4:peak:7.4;k16p7:peak:16.7;low_k7p4:low:7.4;w_eq2400_low:low:13.1;w_eq800_low:low:39.2"
J3="912345:40075,912345:800,912345:2400,483920:40075,483920:800,483920:2400,51203:40075,51203:800,51203:2400"
rm -rf /c/cw/pl_frames2/ctl /c/cw/pl_chain2.done
PL_DLL=C:/cw/pl_dll_after4.dll python -I pl_run.py C:/cw/pl_scr after3 "810621:40075,810621:800,810621:2400,$J3" "base" 7200 "$V" > /c/cw/pl_run_after3.txt 2>&1
PL_DLL=C:/cw/pl_dll_after4.dll python -I pl_run.py C:/cw/pl_scr ctl "810621:800,810621:2400" "m:a.land_grain_km=0,a.zoom_detail_floor_km=0,a.snow_cell_spread=0,a.land_data_tint=0,a.ramp_relief_only=0" 3000 "fit:peak:1;k7p4:peak:7.4;low_k7p4:low:7.4" > /c/cw/pl_run_ctl.txt 2>&1
echo done > /c/cw/pl_chain2.done
