"""mut3.py: the mutants of this round. It takes no options and edits the source at once."""
src=open('C:/cw/look_run/mut2.py').read(); i=src.index('M=[')+3; j=src.index(']\nfor n,f')
new="""
('the shore half a cell off',R,'- 0.5).max(0.0)','- 1.0).max(0.0)',rt+['natural_vibrant_sea::']),
('surf over the edge',R,'surf * 0.5 * (1.0 - edge)','surf * 0.5',rt+['natural_vibrant_sea::']),
('one round of sweeps on a planet',R,'if wrap { 2 } else { 1 }','if wrap { 1 } else { 1 }',rt+['natural_vibrant_sea::']),
('clamp at the line',R,'x.rem_euclid(w) as usize','x.clamp(0, w - 1) as usize',rt+['natural_vibrant_sea::']),
('sea shade stops at the line',R,'let side = |to: i64| across(x as i64 + to, gw, wrap)','let side = |to: i64| across(x as i64 + to, gw, false)',rt),
('a region looks across too',R,'world && appearance.across_date_line)','appearance.across_date_line)',rt+['natural_vibrant_sea::']),
('the reference looks across',R,'            across_date_line: false,','            across_date_line: true,',rt),
"""
exec(src[:i]+new+src[j:])
