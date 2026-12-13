s=open('vh_base.gd',encoding='utf-8',newline='').read().replace('\r\n','\n')
def rep(a,b,cnt=1):
    global s
    assert s.count(a)==cnt,(a,s.count(a)); s=s.replace(a,b)
rep('\t\tmat.set_shader_parameter("lam_zoom", _ef9_lam)\n\t\tmat.set_shader_parameter("boost_gain", _ef9_gain)\n\t\tmat.set_shader_parameter("morph", float(_lod_morph.get(idx.x, 1.0)))\n\t\tif idx.x > _lod_child_level:\n\t\t\tmat.set_shader_parameter("under_parent", true)\n\t\t\tfront.append(s)\n\t\telse:\n\t\t\tmat.set_shader_parameter("under_parent", parents_ready and idx.x == _lod_child_level)',
'\t\t_set_if(mat, "lam_zoom", _ef9_lam)\n\t\t_set_if(mat, "boost_gain", _ef9_gain)\n\t\t_set_if(mat, "morph", float(_lod_morph.get(idx.x, 1.0)))\n\t\tif idx.x > _lod_child_level:\n\t\t\t_set_if(mat, "under_parent", true)\n\t\t\tfront.append(s)\n\t\telse:\n\t\t\t_set_if(mat, "under_parent", parents_ready and idx.x == _lod_child_level)')
rep('''		mat.set_shader_parameter("morph", float(_lod_morph.get(idx.x, 1.0)))
		mat.set_shader_parameter("under_parent", parents_ready and idx.x == _lod_child_level)
''','''		_set_if(mat, "morph", float(_lod_morph.get(idx.x, 1.0)))
		_set_if(mat, "under_parent", parents_ready and idx.x == _lod_child_level)

func _set_if(mat: ShaderMaterial, p: StringName, v: Variant) -> void:
	if mat.get_shader_parameter(p) != v:
		mat.set_shader_parameter(p, v)
''')
open('vh_dedup.gd','w',encoding='utf-8',newline='').write(s.replace('\n','\r\n'))
