//! **The open sea** (OG-11c, F-05 and O-09; Ruling LC item 18): which cells under the sea level are sea and which are the floor of a hollow. One rule,
//! asked once a world (`cartalith_engine`'s `late::open_sea`) and read by the belt breach, which fills hollows and must never fill a
//! sea, and by the drying of craters, which must know where water ends up.

/// The cells of `field` under `sea` that are open sea, by whole seas (cells joined along an edge). A sea is open when it reaches the edge of the map, and
/// the largest is open wherever it lies, the first of two as large: it is the water map's ocean on a planet (`cartalith_civ::build_water_bodies`,
/// Ruling T). The edge rule stands beside it, so that a second sea at a pole is never taken for a hollow and filled.
///
/// `wrap`: a whole planet. The first and the last column are neighbours, so only the two pole rows are edges. `false`: all four sides are.
///
/// Must never answer true for a cell at or above `sea`. A cell that is not a number is not under it.
pub fn open_sea(field: &[f32], sea: f64, gw: usize, gh: usize, wrap: bool) -> Vec<bool> {
    let n = gw * gh;
    assert!(field.len() >= n, "open_sea: short field");
    let under = |i: usize| f64::from(field[i]) < sea;
    let mut open = vec![false; n];
    let mut seen = vec![false; n];
    // The largest sea so far, `(cells, a cell of it, whether it is open already)`.
    let mut most = (0usize, 0usize, true);
    let mut cells = Vec::new();
    for s in 0..n {
        if seen[s] || !under(s) {
            continue;
        }
        cells.clear();
        cells.push(s);
        seen[s] = true;
        let (mut k, mut edge) = (0, false);
        while let Some(&i) = cells.get(k) {
            k += 1;
            for j in crate::orogen::beside4(i, gw, gh, wrap) {
                match j {
                    None => edge = true,
                    Some(j) if !seen[j] && under(j) => {
                        seen[j] = true;
                        cells.push(j);
                    }
                    Some(_) => {}
                }
            }
        }
        if cells.len() > most.0 {
            most = (cells.len(), s, edge);
        }
        if edge {
            cells.iter().for_each(|&i| open[i] = true);
        }
    }
    if !most.2 {
        let mut stack = vec![most.1];
        open[most.1] = true;
        while let Some(i) = stack.pop() {
            for j in crate::orogen::beside4(i, gw, gh, wrap).into_iter().flatten() {
                if !open[j] && under(j) {
                    open[j] = true;
                    stack.push(j);
                }
            }
        }
    }
    open
}

/// The open sea of small maps drawn by hand: `~` is under the sea, `#` is land.
#[cfg(test)]
mod tests {
    use super::*;

    /// The map `rows`, and what [`open_sea`] makes of it, drawn the same way: `~` open sea, `o` a hollow under the sea, `#` land.
    fn drawn(rows: &[&str], wrap: bool) -> Vec<String> {
        let (gw, gh) = (rows[0].len(), rows.len());
        let f: Vec<f32> = rows.concat().bytes().map(|b| if b == b'~' { 0.3 } else { 0.6 }).collect();
        let open = open_sea(&f, 0.42, gw, gh, wrap);
        (0..gh).map(|y| (0..gw).map(|x| match (f[y * gw + x] < 0.42, open[y * gw + x]) { (true, true) => '~', (true, false) => 'o', (false, false) => '#', (false, true) => '!' }).collect()).collect()
    }

    /// Protects the rule on a planet: the date line is no edge and joins the two halves of one sea; a sea at a pole is open however small;
    /// the largest is open though it touches neither pole; the rest are hollows. And on a region: all four sides are edges. MUTATIONS: `wrap` as `false` in either `beside4`; `!most.2` as `false`; `edge = true` left out;
    /// `cells.len() > most.0` as `<`; a sea judged by its first cell alone (red only on the seas that reach the edge later than they begin).
    #[test]
    fn the_open_sea_is_the_polar_ones_and_the_largest() {
        let map = ["##~#######", "##########", "~~##~#####", "~~######~~", "##########"];
        assert_eq!(drawn(&map, true), ["##~#######", "##########", "~~##o#####", "~~######~~", "##########"], "a planet");
        let map = ["##~#######", "##########", "~###~~~~##", "####~~~~##", "#~########", "##########"];
        assert_eq!(drawn(&map, false), ["##~#######", "##########", "~###~~~~##", "####~~~~##", "#o########", "##########"], "a region: its sides and its largest sea");
        let south = ["###~~~~###", "##########", "~~~~~#####", "##########", "######~###", "######~###"];
        assert_eq!(drawn(&south[1..], true), ["##########", "~~~~~#####", "##########", "######~###", "######~###"], "a planet's sea at the south pole and its largest");
        assert_eq!(drawn(&["##########", "~~~~######", "~#########", "~#########", "##########", "#~~~######", "######~~~~", "##########"], false)[5..7], ["#ooo######", "######~~~~"], "a region's sea at the right side alone");
        let twins = ["########", "#~~##~~#", "########"];
        assert_eq!(drawn(&twins, true), ["########", "#~~##oo#", "########"], "of two as large the first");
        assert_eq!(drawn(&["####", "####"], true), ["####", "####"], "no sea at all");
    }
}
