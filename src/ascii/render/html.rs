use crate::ascii::grid::{Cell, Grid};

fn html_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            _ => o.push(ch),
        }
    }
    o
}

fn cell_html(c: &Cell, color: bool) -> String {
    let ch = html_escape(&c.ch.to_string());
    if color && (c.ch != ' ' || c.has_bg) {
        let mut style = format!("color:#{:02x}{:02x}{:02x}", c.fg.r, c.fg.g, c.fg.b);
        if c.has_bg {
            style.push_str(&format!(";background:#{:02x}{:02x}{:02x}", c.bg.r, c.bg.g, c.bg.b));
        }
        format!("<span style=\"{style}\">{ch}</span>")
    } else {
        ch
    }
}

pub fn render(grid: &Grid, color: bool, title: &str) -> String {
    let mut sb = String::new();
    sb.push_str("<!doctype html>\n<meta charset=\"utf-8\">\n<title>");
    sb.push_str(&html_escape(title));
    sb.push_str("</title>\n");
    sb.push_str("<style>body{background:#111;margin:0;display:flex;align-items:center;justify-content:center;min-height:100vh}");
    sb.push_str("pre{font-family:'DejaVu Sans Mono','Cascadia Mono','Noto Sans Mono CJK JP','Noto Sans CJK JP','Noto Sans CJK SC',monospace;font-size:10px;line-height:1.0;letter-spacing:0}</style>\n");
    sb.push_str("<pre>\n");
    for y in 0..grid.h {
        let row = grid.row(y);
        let mut last = -1isize;
        for (i, c) in row.iter().enumerate() {
            if c.ch != ' ' || c.has_bg {
                last = i as isize;
            }
        }
        for c in row.iter().take((last + 1).max(0) as usize) {
            sb.push_str(&cell_html(c, color));
        }
        sb.push('\n');
    }
    sb.push_str("</pre>\n");
    sb
}
