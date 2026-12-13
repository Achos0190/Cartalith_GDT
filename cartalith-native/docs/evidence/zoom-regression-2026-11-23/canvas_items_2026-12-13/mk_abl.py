import sys
s0=open('vh_base.gd',encoding='utf-8',newline='').read().replace('\r\n','\n')
def mk(name, pairs):
    s=s0
    for a,b in pairs:
        assert s.count(a)==1,(name,a); s=s.replace(a,b)
    open(f'vh_{name}.gd','w',encoding='utf-8',newline='').write(s.replace('\n','\r\n'))
mk('ablhide',[('\t_lod_layer.add_child(tile_node)\n','\t_lod_layer.add_child(tile_node)\n\ttile_node.visible = false\n')])
mk('ablnomove',[('\tfor s in front:\n\t\t_lod_layer.move_child(s, -1)\n','\tpass\n')])
mk('ablnomat',[('\ttile_node.material = mat\n','\tpass\n')])
mk('ablnolod',[('func _build_lod_tile(key: String, idx: Vector3i, g: Vector2i, displayed_origin: Vector2, displayed_size: Vector2) -> void:\n','func _build_lod_tile(key: String, idx: Vector3i, g: Vector2i, displayed_origin: Vector2, displayed_size: Vector2) -> void:\n\treturn\n')])
