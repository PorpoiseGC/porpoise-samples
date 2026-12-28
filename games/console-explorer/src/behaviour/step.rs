//! One update of everything, sixty times a second.
use crate::{
    PARTS, STEP,
    behaviour::{
        controls::{Controls, Repeat},
        tree::Node,
    },
    explorer::*,
    parts::COARSE,
    sound::{Effect, Signals},
};
use porpoise::{camera::Ray, prelude::*};

const NOTCHES: f32 = 28.0; // clicks while the console comes apart

impl Explorer {
    pub fn step(&mut self, controls: &Controls) {
        self.signals = Signals::default();
        let chosen = self.chosen;
        self.idle = if controls.is_busy() { 0.0 } else { self.idle + STEP };
        let way = if self.mode == Mode::Tree { self.repeat.step(UP, DOWN) } else { self.repeat.step(LEFT, RIGHT) };
        match self.mode {
            Mode::Intro => self.step_intro(),
            Mode::Menu => self.step_menu(controls, way),
            Mode::Help => self.step_help(),
            _ if pressed(START) => self.open_menu(),
            _ => self.explore(controls, way),
        }
        if self.mode == Mode::InHand && self.chosen.is_none() {
            self.pick_up_or_drop();
        }

        self.machine.update(controls, self.still, &mut self.signals);
        self.keep_up_with_machine();
        self.fade();
        self.move_camera(controls.c_stick != point(0, 0));
        if self.pointing && self.pointer_moved {
            self.choose(self.part_under(self.camera().ray_through(self.pointer_on_page())));
        }
        let already_heard = self.signals.has(Effect::Group) || self.signals.has(Effect::DiscOut);
        if self.chosen.is_some() && self.chosen != chosen && !already_heard {
            self.play(Effect::Move);
        }
    }

    /// What the controller does while no menu is open.
    fn explore(&mut self, controls: &Controls, way: i32) {
        self.steer(controls);
        self.pull_apart(controls);
        if pressed(X) {
            self.see_through = !self.see_through;
            self.play(if self.see_through { Effect::XRay } else { Effect::Solid });
        }
        if self.mode == Mode::Tree {
            return self.step_tree(way);
        }
        if self.mode == Mode::View && [UP, DOWN, LEFT, RIGHT].into_iter().any(pressed) {
            self.open_tree();
            // The press that opens the list does not move its cursor too.
            self.repeat = Repeat { way: held(DOWN) as i32 - held(UP) as i32, wait: Repeat::PAUSE };
            return;
        }
        if self.mode == Mode::InHand {
            self.step_through_parts(way);
        }
        if pressed(A) {
            self.act();
        }
        if pressed(Y) {
            self.pick_up_or_drop();
        }
        if pressed(B) {
            self.go_back();
        }
    }

    /// Holding Z, the stick is a pointer and the C-stick moves the view instead of turning it, so letting go of Z goes straight back to turning. Nothing is chosen until the pointer moves, so moving the view leaves the choice alone; letting go keeps whatever it was on.
    fn steer(&mut self, controls: &Controls) {
        let points = held(Z) && self.mode == Mode::View;
        if points && !self.pointing {
            self.pointer = point(0, self.lifted());
            self.pointer_moved = false;
        }
        self.pointing = points;
        let stick = controls.stick;
        if stick != point(0, 0) {
            self.pointer_moved = true;
        }
        if points {
            const SPEED: f32 = 1.1 * STEP;
            let shape = page_width() / 480.0;
            self.pointer.x = (self.pointer.x + stick.x * SPEED).clamp(-0.92, 0.92);
            self.pointer.y = (self.pointer.y + stick.y * SPEED * shape).clamp(-0.92, 0.92);
        } else {
            // Pulling the stick down brings it closer: Luke's choice.
            self.zoom = (self.zoom * (stick.y * STEP * 1.6).growth()).clamp(0.3, 1.8);
        }
        if held(Z) {
            self.slide_view(controls.c_stick);
        } else {
            // The eye goes round the way you push. Luke chose these directions in Dolphin, where SDL read the C-stick backwards on an old Mayflash adapter: try them on a console before turning them round.
            self.goal.yaw += controls.c_stick.x * STEP * 160.43;
            self.goal.pitch = (self.goal.pitch + controls.c_stick.y * STEP * 126.05).clamp(-83.08, 83.08);
        }
    }

    /// Always by the same share of the picture, near or far. The eye follows the stick, so the console goes the other way.
    fn slide_view(&mut self, push: Point) {
        let far = self.eye.distance * STEP * 0.55;
        let most = if self.mode == Mode::InHand {
            self.eye.distance * 0.3
        } else {
            let plugged = self.machine.plugged[0].max(self.machine.plugged[1]);
            120.0 + 190.0 * self.machine.apart + 160.0 * plugged
        };
        self.pan += self.eye.right() * (push.x * far) + self.eye.up() * (push.y * far);
        let length = self.pan.length();
        if length > most {
            self.pan = self.pan * (most / length);
        }
    }

    /// Squeeze harder, move faster. It clicks as it moves.
    fn pull_apart(&mut self, controls: &Controls) {
        let before = self.machine.apart;
        let force = controls.right * controls.right - controls.left * controls.left;
        let apart = (before + force * STEP * 0.75).clamp(0.0, 1.0);
        self.machine.apart = apart;
        let inside = apart > 0.0 && apart < 1.0;
        if before != apart && !inside {
            self.signals.shake = 3;
            self.play(Effect::End);
        }
        let notch = (apart * NOTCHES) as i32;
        if notch != self.notch && inside {
            self.play(if notch & 1 == 1 { Effect::Ratchet1 } else { Effect::Ratchet2 });
        }
        self.notch = notch;
    }

    fn step_through_parts(&mut self, way: i32) {
        if way != 0 {
            self.step_part(way);
            self.pan = place(0, 0, 0);
        }
        let before = self.chosen;
        if pressed(DOWN) {
            self.step_group(1);
        }
        if pressed(UP) {
            self.step_group(-1);
        }
        if self.chosen != before {
            self.play(Effect::Group);
            self.pan = place(0, 0, 0);
        }
    }

    fn go_back(&mut self) {
        if self.mode == Mode::InHand {
            self.pick_up_or_drop();
        } else if self.chosen.is_some() {
            self.choose(None);
            self.play(Effect::Back);
        } else {
            self.zoom = 1.0;
            self.pan = place(0, 0, 0);
        }
    }

    /// The machine may have become another one, or have lost what is chosen.
    fn keep_up_with_machine(&mut self) {
        self.chosen = self.chosen.and_then(|part| self.machine.counterpart(part));
        if let Some(Node::Part(part)) = self.tree.node {
            self.tree.node = self.machine.counterpart(part).map(Node::Part).or(self.tree.node);
        }
        if self.mode == Mode::Tree {
            self.tree.grow(&self.machine);
        }
        if self.mode == Mode::InHand && self.chosen.is_none() {
            self.pick_up_or_drop();
        }
    }

    fn fade(&mut self) {
        let below = self.mode_below();
        self.alone = self.alone.towards((below == Mode::InHand) as u8, STEP * 3.5);
        self.panel = self.panel.follow((self.chosen.is_some() && self.is_free()) as u8, 9.0);
        self.side = self.side.follow((below == Mode::Tree) as u8, 9.0);
        self.glow = self.glow.towards(0, STEP * 1.2);
        self.lift_veil();
    }

    /// The part that a line meets first. Seen from here, the coarsest shape is right to about a pixel.
    pub fn part_under(&self, ray: Ray) -> Option<usize> {
        let enters = |part: usize| {
            let inside = ray.seen_from(self.machine.place(part));
            Some((inside.enters(PARTS[part].middle(), PARTS[part].half())?, part))
        };
        let mut boxes: Vec<(f32, usize)> =
            (0..PARTS.len()).filter(|part| self.shows(*part)).filter_map(enters).collect();
        boxes.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let (mut nearest, mut found) = (f32::MAX, None);
        for (enters, part) in boxes {
            if enters > nearest {
                break;
            }
            let case = self.machine.case(part, COARSE).filter(|_| !self.see_through);
            for model in self.machine.body(part, COARSE).into_iter().chain(case) {
                if let Some(distance) = model.hit_on(self.machine.place(part), ray).filter(|far| *far < nearest) {
                    (nearest, found) = (distance, Some(part));
                }
            }
        }
        found
    }
}
