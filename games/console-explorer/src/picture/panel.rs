//! What the chosen part is, at the bottom, and what the buttons do now.
use super::words::*;
use crate::{GROUPS, PARTS, behaviour::tree::Node, explorer::*};
use porpoise::prelude::*;

pub fn draw(explorer: &Explorer) {
    let up = explorer.panel;
    if up < 0.02 {
        return gradient(0, 400, page_width(), 80, CLEAR, PANEL.fade(0.8));
    }
    let Some(part) = explorer.chosen.or(explorer.last).map(|part| &PARTS[part]) else { return };
    let (left, room, line) = (margin(), page_width() - 2.0 * margin(), LINE + 1.0);
    let about: Vec<&str> = crate::WORDS.lines(part.about, room).take(3).collect();
    let first = if part.first.is_empty() { String::new() } else { format!("Comes off first: {}.", part.first) };
    let mut first = crate::WORDS.lines(&first, room);
    let first: (Vec<&str>, bool) = (first.by_ref().take(2).collect(), first.next().is_some());
    let (first, is_cut) = first;

    let high = NAME_LINE + 4.0 + (about.len() + first.len()) as f32 * line + 40.0;
    let mut y = 480.0 - 24.0 - high + (1.0 - up) * 24.0;
    gradient(0, y - 56.0, page_width(), 56, CLEAR, PANEL.fade(up));
    rectangle(0, y, page_width(), 480.0 - y, PANEL.fade(up));
    small(left, y - 22.0, AMBER.fade(up), GROUPS[part.group]);
    large(left, y, LIGHT.fade(up), part.name);
    y += NAME_LINE + 4.0;
    for words in about {
        small(left, y, QUIET.fade(up), words);
        y += line;
    }
    for (i, words) in first.into_iter().enumerate() {
        let end = small(left, y, LIGHT.fade(up * 0.85), words);
        if is_cut && i == 1 {
            small(end, y, LIGHT.fade(up * 0.85), "...");
        }
        y += line;
    }
}

pub fn hints(explorer: &Explorer) {
    let action = explorer.action();
    let mut hints: Vec<(&str, &str)> = Vec::with_capacity(4);
    if explorer.mode == Mode::Tree {
        let line = explorer.tree.line();
        let opens = if line.is_open { "Close" } else { "Open" };
        hints.push(("A", if matches!(line.node, Node::Part(_)) { "Go to it" } else { opens }));
        hints.extend([("pad", "Move and open"), ("B", "Back")]);
        return hint_row(&hints);
    }
    let a = action.map(|action| ("A", action));
    if explorer.mode == Mode::InHand {
        hints.extend(a);
        hints.extend([("B", "Put it down"), ("pad", "Next part")]);
    } else if explorer.pointing {
        hints.extend(a.filter(|_| explorer.chosen.is_some()));
        hints.extend([("stick", "Point"), ("C", "Slide the view")]);
    } else if explorer.chosen.is_some() {
        hints.extend(a);
        if action == Some("Pick it up") {
            hints.extend([("B", "Let go"), ("pad", "Parts")]);
        } else {
            hints.extend([("Y", "Pick it up"), ("B", "Let go")]);
        }
    } else {
        hints.extend(a);
        hints.push(if explorer.machine.apart < 1.0 { ("R", "Pull apart") } else { ("L", "Put together") });
        hints.extend([("pad", "Parts"), ("START", "Menu")]);
    }
    hint_row(&hints);
}
