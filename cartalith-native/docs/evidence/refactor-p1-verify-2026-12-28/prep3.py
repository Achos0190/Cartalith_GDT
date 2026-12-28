import pathlib
p=pathlib.Path('C:/cw/p1v/cartalith-native/crates/cartalith-godot/src/render.rs'); s=p.read_bytes().decode().replace('\r\n','\n')
o='    #[cfg(test)]\n    pub(crate) fn glacier_field'; assert s.count(o)==1
p.write_text(s.replace(o,'    pub(crate) fn glacier_field'),newline='\n',encoding='utf-8')
