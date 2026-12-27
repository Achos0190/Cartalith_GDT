
#[cfg(test)]
mod zz_verify {
    use super::*;
    fn f(boxes: &[(usize, usize, usize, usize)]) -> Vec<f32> {
        let mut v = vec![0.1f32; 4000];
        boxes.iter().for_each(|&(x, y, w, h)| (y..y + h).for_each(|y| (x..x + w).for_each(|x| v[y * 100 + x] = 0.75)));
        v
    }
    fn run(v: &[f32], wrap: bool) -> Vec<RangeFeature> {
        range_features(v, 100, 40, 0.0, 4000.0, 1000.0, wrap)
    }
    #[test]
    fn edges_rings_and_neighbours() {
        // Top and bottom rows over the line: two ranges, each one with itself, never top with bottom.
        let v = f(&[(0, 0, 25, 3), (75, 0, 25, 3), (0, 37, 30, 3), (70, 37, 20, 3), (90, 37, 10, 3)]);
        let r = run(&v, true);
        println!("TOPBOTTOM {:?}", r.iter().map(|r| (r.cells[0] / 100, r.cells[0] % 100, r.joined, r.length_km)).collect::<Vec<_>>());
        // A ring round the world with a second range: as on a region.
        let v = f(&[(0, 5, 100, 3), (20, 20, 40, 3)]);
        assert_eq!(run(&v, true), run(&v, false));
        // Two ranges ending at the line two rows apart: not merged.
        let v = f(&[(0, 5, 30, 3), (70, 10, 30, 3)]);
        assert_eq!(run(&v, true), run(&v, false));
        // Only as a whole, on the top row and on the bottom row.
        let v = f(&[(0, 0, 9, 2), (91, 0, 9, 2), (0, 38, 9, 2), (91, 38, 9, 2)]);
        let r = run(&v, true);
        println!("WHOLE {:?}", r.iter().map(|r| (r.cells[0] / 100, r.joined, r.length_km, r.line.points.len())).collect::<Vec<_>>());
        // Meeting by one diagonal step with the east side higher up than the west.
        let v = f(&[(0, 12, 20, 2), (80, 10, 20, 2)]);
        println!("DIAG_EAST_HIGH {:?}", run(&v, true).iter().map(|r| r.joined).collect::<Vec<_>>());
    }
}
