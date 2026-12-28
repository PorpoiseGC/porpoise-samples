//! The console, part by part, each with just enough detail.
use super::backdrop::draw_backdrop;
use crate::{
    PARTS, STUDIO,
    behaviour::tree::Node,
    explorer::*,
    parts::{CLOSE, COARSE, FAR, NEAR, OUTSIDE},
};
use porpoise::{
    model::{Colours, Model},
    prelude::*,
};

const CLOSE_BY: f32 = 190.0; // millimetres
const FAR_AWAY: f32 = 560.0;
const NEVER_NEARER: f32 = 4.0;
const CHOSEN: Colour = rgb(70, 160, 255);
const CHOSEN_IN_LIST: Colour = rgb(110, 200, 255);

pub fn draw(explorer: &Explorer) {
    let camera_now = explorer.camera();
    if explorer.settings.smooth {
        smooth(camera_now, &movements(explorer), &choices(explorer), || draw_parts(explorer));
    } else {
        camera(camera_now);
        draw_parts(explorer);
    }
}

/// What moves by itself, in about as many pixels.
fn movements(explorer: &Explorer) -> [f32; 25] {
    let machine = &explorer.machine;
    let has_controllers = machine.known.controllers != [None; 2];
    let mut all = [0.0; 25];
    all[..7].copy_from_slice(&[
        machine.apart * 500.0,
        machine.lid.at * 160.0,
        explorer.alone * 200.0,
        explorer.glow * 6.0,
        machine.pushed[0] * 6.0,
        machine.pushed[1] * 6.0,
        machine.disc_in * 120.0,
    ]);
    let plugs = machine.plugged.iter().map(|plugged| plugged * 250.0);
    let hands = machine.hands.iter().map(|hand| if has_controllers { hand * 5.0 } else { 0.0 });
    all[7..].iter_mut().zip(plugs.chain(hands)).for_each(|(slot, moved)| *slot = moved);
    all
}

/// Everything else that changes the picture.
fn choices(explorer: &Explorer) -> [i32; 9] {
    let machine = &explorer.machine;
    let in_list = match explorer.tree.node.filter(|_| explorer.mode == Mode::Tree) {
        None => -1,
        Some(Node::Part(part)) => part as i32,
        Some(Node::Group(group)) => 1000 + group as i32,
        Some(Node::Set(set)) => 2000 + set as i32,
    };
    [
        explorer.chosen.map_or(-1, |part| part as i32),
        explorer.see_through as i32,
        machine.scheme as i32,
        machine.config as i32,
        machine.power as i32,
        machine.disc as i32,
        (explorer.mode == Mode::InHand) as i32,
        (machine.blink > 0.0) as i32,
        in_list,
    ]
}

/// A part that is in the picture.
struct Seen {
    part: usize,
    distance: f32,
    is_lit: bool,
    body: usize,
    case: usize,
}

struct Painter<'a> {
    explorer: &'a Explorer,
    colours: Colours,
    seen: Vec<Seen>,
    light: Colour,
    /// How solid everything is that is not in the hand.
    rest: f32,
}

fn draw_parts(explorer: &Explorer) {
    let painter = Painter {
        explorer,
        colours: explorer.machine.colours(),
        seen: find_seen(explorer),
        light: CHOSEN.fade(brightness(explorer)),
        rest: 1.0 - explorer.alone,
    };
    painter.solid();
    draw_backdrop(explorer);
    painter.fading();
    painter.see_through_case();
    painter.behind_others();
}

/// How strongly a chosen part is lit up.
fn brightness(explorer: &Explorer) -> f32 {
    let in_hand = explorer.mode == Mode::InHand;
    match explorer.still {
        true if in_hand => 0.0,
        true => 0.3,
        false if in_hand || explorer.alone > 0.0 => 0.3 * explorer.glow,
        false => 0.3 + 0.4 * explorer.glow,
    }
}

/// What is in front goes first, so that what it hides costs only a look at its depth.
fn find_seen(explorer: &Explorer) -> Vec<Seen> {
    let machine = &explorer.machine;
    let (eye, ahead) = (explorer.eye.eye(), -explorer.eye.back());
    let is_whole = machine.apart == 0.0 && explorer.alone == 0.0 && !explorer.see_through;
    let mut seen = Vec::with_capacity(PARTS.len());
    for part in (0..PARTS.len()).filter(|part| explorer.shows(*part)) {
        let middle = (machine.middle(part) - eye).dot(ahead);
        let (distance, is_lit) = (middle - PARTS[part].radius(), explorer.is_lit(part));
        if middle + PARTS[part].radius() < NEVER_NEARER {
            continue;
        }
        let is_glass = explorer.see_through && !is_lit;
        let is_close = distance < CLOSE_BY;
        let hides_little = explorer.see_through && PARTS[part].seen == 0;
        // Always the coarsest shape whose mistakes stay under about half a pixel, or a pixel for what is only seen through something else.
        let body = match (is_close, is_whole && !is_lit) {
            (true, true) => CLOSE,
            (true, false) if is_glass => FAR,
            (true, false) => NEAR,
            (false, _) if distance > FAR_AWAY || hides_little => COARSE,
            (false, true) => OUTSIDE,
            (false, false) => FAR,
        };
        let case = match (is_glass, is_close) {
            (true, true) => FAR,
            (true, false) => COARSE,
            (false, _) => body,
        };
        seen.push(Seen { part, distance, is_lit, body, case });
    }
    seen.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    seen
}

impl Painter<'_> {
    fn solid(&self) {
        for seen in self.seen.iter().filter(|seen| seen.is_lit || self.rest == 1.0) {
            let look = |model: Model| self.lit(seen, model);
            self.body(seen, look);
            if !self.explorer.see_through || self.is_in_hand(seen) {
                self.case(seen, look);
            }
        }
    }

    /// Everything else goes away while a part is in the hand.
    fn fading(&self) {
        if self.rest == 1.0 {
            return;
        }
        for seen in self.seen.iter().filter(|seen| !seen.is_lit) {
            let look = |model: Model| model.dissolve(self.rest);
            self.body(seen, look);
            if !self.explorer.see_through {
                self.case(seen, look);
            }
        }
    }

    fn see_through_case(&self) {
        if !self.explorer.see_through {
            return;
        }
        // In the order of the list, not by distance, so that nothing changes places while the console turns.
        let mut seen: Vec<&Seen> = self.seen.iter().filter(|seen| !self.is_in_hand(seen)).collect();
        seen.sort_unstable_by_key(|seen| seen.part);
        for seen in seen {
            let solid = if seen.is_lit { 120.0 / 255.0 } else { self.rest * 46.0 / 255.0 };
            self.case(seen, |model| self.lit(seen, model).fade(solid));
        }
    }

    /// Where the chosen part is hidden by something, its shape shows through.
    fn behind_others(&self) {
        let in_list = self.explorer.mode == Mode::Tree;
        if self.rest == 0.0 {
            return;
        }
        for seen in self.seen.iter().filter(|seen| seen.is_lit) {
            // In the list a small part must stand out, and a large one must not cover everything with its insides.
            let for_list = (250.0 - PARTS[seen.part].radius() * 4.0).clamp(30.0, 215.0);
            let solid = if in_list { for_list } else { 84.0 } / 255.0 * self.rest;
            let light = if in_list { CHOSEN_IN_LIST.fade(245.0 / 255.0) } else { CHOSEN.fade(235.0 / 255.0) };
            let look = |model: Model| model.highlight(light).fade(solid).where_hidden();
            self.body(seen, look);
            self.case(seen, look);
        }
    }

    fn is_in_hand(&self, seen: &Seen) -> bool {
        seen.is_lit && self.explorer.mode == Mode::InHand
    }

    fn lit(&self, seen: &Seen, model: Model) -> Model {
        if seen.is_lit { model.highlight(self.light) } else { model }
    }

    fn body(&self, seen: &Seen, look: impl Fn(Model) -> Model) {
        let machine = &self.explorer.machine;
        self.paint(seen, machine.body(seen.part, seen.body), &look);
        if machine.known.disc == Some(seen.part) {
            look(self.explorer.scenery.label()).draw_on(machine.place(seen.part));
        }
    }

    fn case(&self, seen: &Seen, look: impl Fn(Model) -> Model) {
        self.paint(seen, self.explorer.machine.case(seen.part, seen.case), &look);
    }

    fn paint(&self, seen: &Seen, model: Option<Model>, look: &impl Fn(Model) -> Model) {
        if let Some(model) = model {
            look(model.colours(self.colours).room(&STUDIO).glossy()).draw_on(self.explorer.machine.place(seen.part));
        }
    }
}
