use crate::ascii::grid::Grid;

pub fn render(grid: &Grid) -> String {
    let mut out = String::new();
    for y in 0..grid.h {
        let row = grid.row(y);
        let mut last = -1isize;
        for (i, c) in row.iter().enumerate() {
            if c.ch != ' ' || c.has_bg {
                last = i as isize;
            }
        }
        if last >= 0 {
            let mut cur_fg = String::new();
            let mut cur_bg = String::new();
            for c in row.iter().take(last as usize + 1) {
                if c.ch == ' ' && !c.has_bg {
                    out.push(' ');
                    continue;
                }
                let fg = format!("\x1b[38;2;{};{};{}m", c.fg.r, c.fg.g, c.fg.b);
                if fg != cur_fg {
                    out.push_str(&fg);
                    cur_fg = fg;
                }
                if c.has_bg {
                    let bg = format!("\x1b[48;2;{};{};{}m", c.bg.r, c.bg.g, c.bg.b);
                    if bg != cur_bg {
                        out.push_str(&bg);
                        cur_bg = bg;
                    }
                } else if !cur_bg.is_empty() {
                    out.push_str("\x1b[49m");
                    cur_bg.clear();
                }
                out.push(c.ch);
            }
            out.push_str("\x1b[0m");
        }
        out.push('\n');
    }
    out
}
