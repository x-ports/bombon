use crate::ascii::grid::Grid;

pub fn render(grid: &Grid) -> String {
    let mut out = String::new();
    for y in 0..grid.h {
        let mut line = String::with_capacity(grid.w);
        for c in grid.row(y) {
            line.push(c.ch);
        }
        while line.ends_with(' ') {
            line.pop();
        }
        out.push_str(&line);
        out.push('\n');
    }
    out
}
