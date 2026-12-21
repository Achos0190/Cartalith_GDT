extends SceneTree
## Verifier scratch (not committed): does calling market_table_ready() after project_open start the markers' job?
func _init() -> void:
	var g: WorldGen = WorldGen.new()
	var o: Dictionary = g.project_open("C:/cw/v0c_scr/populated_fixture.ctl")
	print("open ok ", o.get("ok"))
	print("before ", g.market_points_stats())
	print("market_table_ready -> ", g.market_table_ready())
	print("after  ", g.market_points_stats())
	print("vault bound ", g.vault_info().get("bound"))
	quit(0)
