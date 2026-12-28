//! The list of all parts, which opens and closes like folders: groups, sets of screws, and parts that are fixed to other parts.
use crate::{GROUPS, PARTS, explorer::*, machine::Machine, sound::Effect};
use porpoise::prelude::*;

/// How many lines fit in the panel.
pub const ROWS: usize = 10;

const SETS: [(&str, &str); 5] = [
    ("screw-case-", "Case screws"),
    ("screw-drive-", "Drive screws"),
    ("screw-hidden-", "Hidden drive screws"),
    ("screw-slot-", "Ground strip screws"),
    ("screw-heatsink-", "Heatsink screws"),
];

/// Sets come before parts, because that is their order in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Node {
    Group(usize),
    Set(usize),
    Part(usize),
}

impl Node {
    pub fn name(self) -> &'static str {
        match self {
            Node::Group(9) => "Controllers and cards", // the full name is too wide for the panel
            Node::Group(group) => GROUPS[group],
            Node::Set(set) => SETS[set].1,
            Node::Part(part) => PARTS[part].name,
        }
    }
    fn part(self) -> Option<usize> {
        if let Node::Part(part) = self { Some(part) } else { None }
    }
}

pub struct Line {
    pub node: Node,
    /// The line that this one belongs under.
    pub under: Option<usize>,
    pub depth: usize,
    /// How many parts are in a group or a set.
    pub count: usize,
    /// There is something to open.
    pub has_more: bool,
    pub is_open: bool,
}

pub struct Tree {
    /// Where the cursor is, and the number of its line.
    pub node: Option<Node>,
    pub at: usize,
    pub lines: Vec<Line>,
    /// The first line in the panel.
    pub top: usize,
    open: BTreeMap<Node, bool>,
    above_parts: Vec<Node>,
    above_sets: [Node; SETS.len()],
    /// What was chosen before the list opened.
    pub first: Option<usize>,
}

impl Default for Tree {
    fn default() -> Tree {
        let set_of = |id: &str| SETS.iter().position(|(start, _)| id.starts_with(start));
        // A part can be fixed to one of another group. There the group wins.
        let above = |part: &crate::parts::Part| {
            let whole = part.parent.filter(|parent| PARTS[*parent].group == part.group);
            whole.map(Node::Part).or(set_of(part.id).map(Node::Set)).unwrap_or(Node::Group(part.group))
        };
        let group_of_set = |set| PARTS.iter().find(|part| set_of(part.id) == Some(set)).map_or(0, |part| part.group);
        Tree {
            node: None,
            at: 0,
            lines: Vec::new(),
            top: 0,
            open: BTreeMap::new(),
            above_parts: PARTS.iter().map(above).collect(),
            above_sets: core::array::from_fn(|set| Node::Group(group_of_set(set))),
            first: None,
        }
    }
}

impl Tree {
    pub fn fold(&mut self) {
        self.open.clear();
        self.node = None;
        self.top = 0;
    }

    pub fn set_open(&mut self, node: Node, open: bool) {
        self.open.insert(node, open);
    }

    fn above(&self, node: Node) -> Option<Node> {
        match node {
            Node::Group(_) => None,
            Node::Set(set) => Some(self.above_sets[set]),
            Node::Part(part) => Some(self.above_parts[part]),
        }
    }

    /// The node itself, and everything it is under.
    fn upwards(&self, node: Node) -> impl Iterator<Item = Node> {
        core::iter::successors(Some(node), |node| self.above(*node))
    }

    pub fn is_under(&self, node: Node, top: Node) -> bool {
        self.upwards(node).any(|node| node == top)
    }

    pub fn line(&self) -> &Line {
        &self.lines[self.at]
    }

    /// Lists the lines that are open now, and finds the cursor among them. Parts that are not there are left out, and so are groups with nothing in them.
    pub fn grow(&mut self, machine: &Machine) {
        let mut there: Vec<Node> = Vec::with_capacity(PARTS.len() + SETS.len() + GROUPS.len());
        there
            .extend((0..PARTS.len()).filter(|part| machine.has(*part)).flat_map(|part| self.upwards(Node::Part(part))));
        there.sort_unstable();
        there.dedup();
        self.lines.clear();
        for group in there.iter().filter(|node| matches!(node, Node::Group(_))) {
            self.add_lines(&there, *group, None, 0);
        }
        self.find_cursor();
        self.scroll();
    }

    fn add_lines(&mut self, there: &[Node], node: Node, under: Option<usize>, depth: usize) {
        let me = self.lines.len();
        let parts = there.iter().filter(|other| matches!(other, Node::Part(_)));
        let count = if node.part().is_some() { 0 } else { parts.filter(|part| self.is_under(**part, node)).count() };
        let has_more = there.iter().any(|other| self.above(*other) == Some(node));
        let is_open = has_more && self.open.get(&node).copied().unwrap_or(false);
        self.lines.push(Line { node, under, depth, count, has_more, is_open });
        if is_open {
            for other in there {
                if self.above(*other) == Some(node) {
                    self.add_lines(there, *other, Some(me), depth + 1);
                }
            }
        }
    }

    /// If the part under the cursor has gone, what it was under takes over.
    fn find_cursor(&mut self) {
        let line_of = |node| self.lines.iter().position(|line| line.node == node);
        let at = self.node.and_then(|node| self.upwards(node).find_map(line_of));
        self.at = at.unwrap_or(0);
        self.node = Some(self.lines[self.at].node);
    }

    /// Always shows one more line on either side of the cursor.
    fn scroll(&mut self) {
        let low = (self.at + 2).saturating_sub(ROWS);
        self.top = self.top.max(low).min(self.at.saturating_sub(1)).min(self.lines.len().saturating_sub(ROWS));
    }
}

impl Explorer {
    pub fn open_tree(&mut self) {
        self.tree.first = self.chosen;
        let last = self.last.filter(|last| self.machine.has(*last));
        let at = self.chosen.or(last);
        self.choose(at);
        let node = at.map_or(Node::Group(0), Node::Part);
        let above: Vec<Node> = self.tree.upwards(node).skip(1).collect();
        above.into_iter().for_each(|node| self.tree.set_open(node, true));
        self.tree.node = Some(node);
        self.tree.grow(&self.machine);
        self.mode = Mode::Tree;
        self.pan = place(0, 0, 0);
        self.glow = 1.0;
        self.play(Effect::Open);
    }

    /// `way`: -1 or 1 while up or down is held.
    pub fn step_tree(&mut self, way: i32) {
        self.tree.grow(&self.machine);
        let &Line { node, under, has_more, is_open, .. } = self.tree.line();
        if pressed(B) {
            self.mode = Mode::View;
            self.choose(self.tree.first.filter(|first| self.machine.has(*first)));
            return self.play(Effect::Back);
        }
        if pressed(A) && node.part().is_some() {
            self.mode = Mode::View;
            self.zoom = 1.0;
            return self.play(Effect::Change);
        }
        if way != 0 {
            let next = self.tree.at as i32 + way;
            if (0..self.tree.lines.len() as i32).contains(&next) {
                self.go_to_line(next as usize);
            }
        } else if pressed(RIGHT) || pressed(A) && !is_open {
            if has_more && !is_open {
                self.tree.set_open(node, true);
                self.play(Effect::Group);
            } else if has_more {
                self.go_to_line(self.tree.at + 1);
            }
        } else if pressed(LEFT) || pressed(A) {
            if is_open {
                self.tree.set_open(node, false);
                self.play(Effect::Group);
            } else if let Some(under) = under {
                self.go_to_line(under);
            }
        }
        self.tree.grow(&self.machine);
    }

    /// A part is chosen at once. A group or a set only lights up.
    fn go_to_line(&mut self, line: usize) {
        let node = self.tree.lines[line].node;
        if self.tree.node == Some(node) {
            return;
        }
        self.tree.node = Some(node);
        self.choose(node.part());
        self.glow = 1.0;
        self.play(Effect::Move);
    }
}
