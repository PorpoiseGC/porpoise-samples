//! The list of parts, on the left. The console moves over to the right of it.
use super::words::*;
use crate::{
    behaviour::tree::{Line, ROWS},
    explorer::*,
};
use porpoise::prelude::*;

const STEP: f32 = 35.0;
const TOP: f32 = 34.0;

pub fn draw(explorer: &Explorer) {
    let (side, tree) = (explorer.side, &explorer.tree);
    if side < 0.02 || tree.lines.is_empty() {
        return;
    }
    let wide = if explorer.settings.wide { 322.0 } else { 300.0 };
    let x = margin() - (1.0 - side) * (wide + margin());
    rounded(x - 6.0, TOP - 8.0, wide + 12.0, ROWS as f32 * STEP + 14.0, 14.0, PANEL.fade(side));
    for (row, (number, line)) in tree.lines.iter().enumerate().skip(tree.top).take(ROWS).enumerate() {
        draw_line(line, number == tree.at, x, TOP + row as f32 * STEP, wide, side);
    }
    if tree.lines.len() > ROWS {
        let (run, count) = (ROWS as f32 * STEP - 8.0, tree.lines.len() as f32);
        rectangle(x + wide - 1.0, 32, 3, run, LIGHT.fade(0.12 * side));
        let at = 32.0 + run * tree.top as f32 / count;
        rectangle(x + wide - 1.0, at, 3, run * ROWS as f32 / count, LIGHT.fade(0.6 * side));
    }
}

fn draw_line(line: &Line, is_here: bool, x: f32, y: f32, wide: f32, side: f32) {
    if is_here {
        rounded(x, y - 3.0, wide - 6.0, 31.0, 10.0, CURSOR.fade(side));
    }
    let start = x + 8.0 + line.depth as f32 * 15.0;
    let mut end = x + wide - 14.0;
    let colour = if is_here || line.depth == 0 { LIGHT } else { QUIET }.fade(side);
    if line.has_more {
        arrow(point(start + 6.0, y + 12.0), line.is_open, colour);
    }
    if line.count > 0 {
        let count = line.count.to_string();
        end -= width(&count);
        small(end, y, if is_here { LIGHT } else { QUIET }.fade(side), &count);
        end -= 8.0;
    }

    let (start, name) = (start + 20.0, line.node.name());
    if width(name) <= end - start {
        small(start, y, colour, name);
    } else {
        let end = small(start, y, colour, shortened(name, end - start - width("...")));
        small(end, y, colour, "...");
    }
}

fn arrow(at: Point, is_open: bool, colour: Colour) {
    let corners = if is_open { [(-6, -3), (6, -3), (0, 5), (0, 5)] } else { [(-3, -6), (5, 0), (5, 0), (-3, 6)] };
    shape(corners.map(|(x, y)| at + point(x, y)), colour);
}

/// As much of the words as fits, with no space at its end.
fn shortened(words: &str, room: f32) -> &str {
    let ends = words.char_indices().map(|(at, _)| at).skip(1);
    let fits = |end: &usize| width(&words[..*end]) <= room && !words[..*end].ends_with(' ');
    ends.filter(fits).last().map_or("", |end| &words[..end])
}
