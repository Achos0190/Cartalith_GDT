Ruling IM, IM-0 (2026-11-30): output of cartalith-godot's ignored harness
river_leg_current_census::measure_river_leg_current, read by RIVER_LEG_CURRENT_SCOPE.md section 2.

Run from cartalith-native/crates/cartalith-godot, release, alone:
  cargo test --release -p cartalith-godot --lib river_leg_current_census -- --ignored --nocapture --test-threads 1

run_384_800km.txt         IM_ROUTES=30 (five seeds, 384 x 246, 800 km); first version of the harness
run_2048_800km.txt        IM_SEEDS=483920,912345 IM_GW=2048 IM_ROUTES=12; first version
run2_*.txt                same two runs; adds the 20 km reach slope and the within-one-cell match
run3_*_reach50km.txt      run2 with IM_REACH_KM=50
run3_*_reach100km.txt     run2 with IM_REACH_KM=100
run4_*.txt                same as run2 plus the "of the flat steps" line (why a step reads level)

Worlds: params::defaults() through fh_r2_baseline::generate_world (Ruling IL on), tree origin/main 389d5965 plus the
harness. Nothing is pinned; numbers are observations.

IM-1 to IM-6 (built 2026-11-30, Ruling IN item 2; switch civ.jp_river_current_im):
im1_q8_level_flats_2048.txt  river_leg_current_census::measure_level_flats (IM_SEEDS default 483920,912345, IM_GW 2048):
                             why the navigable network reads level, with Ruling IH's remap on and off, and the share of
                             km still <= 0 under the reach, mouth and bank readings. Every exactly level step is carved.
im6_384_800km.txt            river_leg_current_census::measure_current_model_im6, IM_ROUTES=30 (five seeds, 384 x 246)
im6_2048_800km.txt           the same, IM_SEEDS=483920,912345 IM_GW=2048 IM_ROUTES=12. Bars B1-B7 with the switch on,
                             through the planner's own code (JpWorld::cell_current, jp_river_offers, jp_plan).
im6_b8_switch_off_384_800km.txt  measure_river_leg_current re-run on the IM tree (IM_ROUTES=30): byte-identical to
                             run4_384_800km.txt (diff of every line but the timing), so with the switch off (every
                             JpPlan::default()) nothing the IM-0 harness prints moved: B8.
Run with --exact (measure_river_leg_current is a prefix of nothing else, but the IM-6 name is explicit).
frames/imrv_{desktop,phone}_*.png  _imriver_probe.gd (IM-5), desktop 1600 x 1000 and phone 450 x 975 at density 1.094,
                             debug dll built after the last rebase: the offer note with the current in km/h, the
                             accepted leg on the drawn river, the leg stage's inspector footer and calculation trace.

Ruling IO (2026-11-30; tree origin/main 10dc20dd plus the IO change): the current capped at 4 m/s
(river_class::CURRENT_CAP_MS), and a journey with civ.jp_river_current_im planning on the map's network
(JpWorld::drawn_net / for_journey; the Mixed router reads ws.stream_order the same way).
io_384_800km.txt              measure_current_model_im6, IM_ROUTES=30, five seeds at 384: every bar, on the map's network,
                              plus HULL lines (each offer's direction, order, discharge, currents and the four river
                              hulls' days and cost) and their summary, for HULL_TABLE_SCOPE.md
io_2048_800km.txt             the same at 2048, IM_SEEDS=483920,912345 IM_GW=2048 IM_ROUTES=12
io_*_rebuilt_net.txt          the same two runs with IO_REBUILT_NET=1: the cap alone, on the rebuilt network (attribution)
io_b8_switch_off_384_800km.txt  measure_river_leg_current (switch off) on the IO tree: identical to run4_384_800km.txt on
                              every line but the timing (553 lines compared)
frames/io_imrv_{desktop,phone}_*.png  _imriver_probe.gd on the IO tree's debug dll, desktop 1600 x 1000 and phone 450 x 975
                              (density 1.094): IMRV PASS on both; the stretch offered is now on the map's network

Ruling IP (2026-11-30; the hull table, HULL_TABLE_SCOPE.md HT-1..HT-5, hidden civ.jp_hull_table_io):
ht_384_800km.txt              measure_current_model_im6 with HT_HULLS=1, IM_ROUTES=30, five seeds at 384: HULL lines
                              with all seven river hulls, the hull mix by (direction, discharge), HT H3 and H4 lines
ht_2048_800km.txt             the same at 2048, IM_SEEDS=483920,912345 IM_GW=2048 IM_ROUTES=12
ht_off_384_800km.txt          the same harness with the switch off: identical to io_384_800km.txt on all 103
                              measurement lines (H6); measure_river_leg_current (switch off) also identical to
                              run4_384_800km.txt on all 560 lines (not kept: same as run4)
frames/htrv_{desktop,phone}_*.png  _htriver_probe.gd (HT-4) on the IP tree's debug dll, desktop 1600 x 1000 and phone
                              450 x 975 (density 1.094): the offer note with the depth, the hull menu with drafts (desktop
                              hullmenu frame: the menu open), the accepted leg, the trace's depth row and closing note

Ruling IP follow-up (2026-12-07): the hull census over party size and cargo, and the passengers' mass in the hold
(`river_leg_current_census::measure_current_model_im6`, `HT_HULLS=1 HT_GRID=1 HT_CARGOS=0,100,1000,4000`; `HT_GROUPS`
default 4,12,40,150; `HT_PAX=0` plans without the fix; five IL seeds, 10 routes, 800 km; origin/main 8930871a):
ht_grid_384_before.txt, ht_grid_2048_before.txt   the grid with `hull_pax_io` off (the 2048 file has no GRIDV lines)
ht_grid_384_after.txt, ht_grid_2048_after.txt     the same with it on; GRID lines = offers by recommended hull per cell,
                                                    GRIDV lines = every hull's days and cost on each offer
frames/htdraft_desktop_1600x900.png               HT-4: the vessel reference table's draft column, the real shell at
                                                    1600 x 900 (tools/htdraft_drive.gd); log htdraft_drive_desktop.txt
