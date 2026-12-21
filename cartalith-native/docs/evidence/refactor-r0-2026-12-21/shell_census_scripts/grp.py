from common import *
from funcs import split_funcs
def loc_funcs(p,names):
    t=read(p); tot=0; code=0; found=[]
    for f in split_funcs(t):
        if f['name'] in names:
            tot+=f['end']-f['start']+1; code+=f['loc']; found.append(f['name'])
    miss=[n for n in names if n not in found]
    return tot,code,miss
def loc_file(p):
    t=read(p); return loc(t)
G=[
 ('overlay_adjust.gd (whole file)','shell/overlay_adjust.gd',None),
 ('map_overlay colour guard','map_overlay.gd',['_lin','rel_luminance','contrast_ratio','lab_of','delta_e76','min_pair_delta_e','min_contrast_against','pin_ground','has_pin_style','_pin_contrast_fix','_pin_raw_restyle','_push_apart','restyle_factions','_refresh_styled_factions','guard_adjusted_factions','_lerp_colors','_factions_meet','guard_ink_pair','guard_ink_pair_report','label_guard_summary','_treated_mix']),
 ('markdown_highlighter contrast','shell/markdown_highlighter.gd',['contrast','_luminance']),
 ('urban_shore.gd (whole)','shell/urban_shore.gd',None),
 ('map_overlay label placement','map_overlay.gd',['_label_obstacle_grid','_mark_box','_box_hits_grid','_grid_add','_box_hits_any','_place_with_candidates','_sync_follow_lines','_follow_line_for','_lay_follow_line','_line_places','_box_hits_grid_except','_river_plan_begin','_river_view_clip','_place_river_label','_generalise_run','_river_stretches','_river_screen_points','_ensure_live_label_cull']),
 ('map_overlay declutter+fan','map_overlay.gd',['_declutter_order','_declutter_set','_declutter_hidden_settlements','_fan','_draw_fan_leaders','_label_chunk_bounds','_weighted_bounds','_run_boxes_for']),
 ('pin_marker fan/cluster','shell/pin_marker.gd',['fan_layout','_fan_pass','_fan_cluster','_scan_clusters','_groups','_overlaps','_ring_layout','fan_lifts']),
 ('view3d_pick.gd (whole)','shell/view3d_pick.gd',None),
 ('view3d_pick_basic.gd (whole)','shell/view3d_pick_basic.gd',None),
 ('view3d_camera.gd (whole)','shell/view3d_camera.gd',None),
 ('view3d_quadtree math','shell/view3d_quadtree.gd',['node_level_bound','pyramid_range','build_pyramid','_grid_max','update','make_patch','level_at']),
 ('city_viewer fit box+water','shell/city_viewer_window.gd',['_fit_box','fit_with_water']),
 ('right_dock plan fit box','shell/right_dock.gd',['_plan_fit_box']),
 ('plates rule','shell/new_world_dialog.gd',['plates_for_km','_classic_plates','effective_plates','_update_derived_readout','_derived_grid_h']),
 ('colour_paint simplify','shell/colour_paint_tool.gd',['_simplify','_simplify_keep','_strengths_for','commit_line','_take_pressure']),
 ('nearest settlements','shell/right_dock.gd',['_nearest_settlement_text']),
 ('vault_compare (whole)','shell/vault_compare.gd',None),
 ('chronos_lanes layout','shell/chronos_lanes.gd',['_layout','_nice_step']),
]
tot=[0,0]
for name,p,fn in G:
    if fn is None: a,b=loc_file(p); miss=[]
    else: a,b,miss=loc_funcs(p,fn)
    print('%-34s %-34s lines %5d code %5d missing %s'%(name,p,a,b,miss))
