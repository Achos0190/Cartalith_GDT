# (file, function) left on std in every crate: draws only, talks only, or another lane's file; whole files in KEEPF.
KEEPF={'cartalith-terrain/src/amplify.rs','cartalith-terrain/src/tile_render.rs','cartalith-godot/src/render.rs','cartalith-godot/src/lod_bridge.rs'}
KEEP={('cartalith-spatial/src/colour_paint.rs','prepare'),('cartalith-spatial/src/colour_paint.rs','covers_bucket'),('cartalith-spatial/src/pyramid.rs','pyramid_level_for_zoom'),
 ('cartalith-spatial/src/colour_paint/material.rs','new'),('cartalith-spatial/src/colour_paint/material.rs','base_heat'),('cartalith-spatial/src/colour_paint/material.rs','sample'),
 ('cartalith-engine/src/continuous_lod.rs','entry_gain'),('cartalith-engine/src/continuous_lod.rs','boost_level'),('cartalith-engine/src/importance.rs','clipped_length')}
KEEP|={('cartalith-terrain/src/edifice_furrows.rs','edifice_furrow_at')}
G='cartalith-godot/src/'
KEEPF|={G+x+'.rs' for x in 'adjust colour_import export_raster info_tile lod_sweep measure_bridge print_gamut print_sheet river_delta river_straight rock_detail_bridge sample_bridge town_measures valley_shade volcano_look pack label_bridge river_stroke print_gamut_tests asset_bridge_move_tests'.split()}
KEEP|={(G+'bank_site.rs',f) for f in ('town_bank_census','bank_census','bank_snap_census')}|{(G+'infra_tools_bridge.rs','compass_bearing'),(G+'river_realism.rs','tone_order'),(G+'town_layout_bridge.rs','changed_share')}
