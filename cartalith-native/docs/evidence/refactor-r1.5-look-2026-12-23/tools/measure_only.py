"""measure.py on|off: the measuring functions (raw grids) in lib.rs, for the pictures' own library only; never committed."""
import sys
p='C:/cw/exitc/cartalith-native/crates/cartalith-godot/src/lib.rs'; s=open(p,'rb').read().decode()
B='    // LOOK-MEASURE-BEGIN\r\n'; E='    // LOOK-MEASURE-END\r\n'
add=B+'''    /// Measuring only: a raw grid as floats.
    #[func]
    fn wl_field(&self, name: GString) -> PackedFloat32Array {
        let Some(f) = self.sample_refs() else { return PackedFloat32Array::new() };
        let v: Vec<f32> = match name.to_string().as_str() {
            "height" => f.field.to_vec(),
            "temp" => f.temperature.to_vec(),
            "rain" => f.rainfall.to_vec(),
            "water" => f.water_bodies.map(|w| w.iter().map(|&x| f32::from(x)).collect()).unwrap_or_default(),
            _ => Vec::new(),
        };
        PackedFloat32Array::from(v.as_slice())
    }

'''.replace('\n','\r\n')+E
if sys.argv[1]=='on':
    a='    #[func]\r\n    fn lod_level_for_zoom('; assert s.count(a)==1 and B not in s
    i=s.index('    /// The pyramid level to draw at, for a camera showing'); s=s[:i]+add+s[i:]
else:
    i=s.index(B); j=s.index(E)+len(E); s=s[:i]+s[j:]
open(p,'wb').write(s.encode())
