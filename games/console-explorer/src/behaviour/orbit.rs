//! The camera goes round what it looks at.
use crate::{PARTS, explorer::*, machine::Machine, parts::is_on};
use porpoise::prelude::*;

const ANGLE: f32 = 30.0; // how much can be seen, from the top to the bottom
const BEFORE_SPIN: f32 = 30.0; // seconds until it turns by itself

/// Angles in degrees, and the rest in millimetres.
#[derive(Clone, Copy)]
pub struct Orbit {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub at: Place,
}

impl Orbit {
    pub const START: Orbit = Orbit { yaw: 28.648, pitch: 29.794, distance: 0.0, at: Place { x: 0.0, y: 0.0, z: 0.0 } };

    /// From what it looks at to the eye.
    pub fn back(&self) -> Place {
        let across = self.pitch.cosine();
        place(self.yaw.sine() * across, self.pitch.sine(), self.yaw.cosine() * across)
    }
    pub fn right(&self) -> Place {
        place(self.yaw.cosine(), 0, -self.yaw.sine())
    }
    pub fn up(&self) -> Place {
        self.back().cross(self.right())
    }
    pub fn eye(&self) -> Place {
        self.at + self.back() * self.distance
    }

    fn follow(&mut self, goal: &Orbit) {
        const SPEED: f32 = 9.0;
        self.yaw = self.yaw.follow(goal.yaw, SPEED);
        self.pitch = self.pitch.follow(goal.pitch, SPEED);
        self.distance = self.distance.follow(goal.distance, SPEED);
        self.at = goal.at.mix(self.at, 1.0 - 0.0f32.follow(1, SPEED));
    }

    /// Keeps the eye out of the console: out of a ball around its middle, which moves up when things are in the air, and out of one around an open lid.
    fn keep_outside(&mut self, machine: &Machine) {
        let height = self.at.y.clamp(46.0 - 120.0 * machine.apart, 46.0 + 240.0 * machine.apart);
        // Twice, because leaving one can lead into the other.
        for _ in 0..2 {
            self.leave_ball(place(0, height, 0), 138.0);
            if let Some(lid) = machine.known.lid.filter(|_| machine.lid.at > 0.0) {
                self.leave_ball(machine.middle(lid), (PARTS[lid].radius() + 6.0) * (machine.lid.at * 2.0).min(1.0));
            }
        }
    }

    fn leave_ball(&mut self, middle: Place, radius: f32) {
        let away = self.at - middle;
        let along = away.dot(self.back());
        let root = along * along - away.dot(away) + radius * radius;
        if root > 0.0 && (self.distance + along).abs() < root.root() {
            self.distance = root.root() - along;
        }
    }
}

impl Explorer {
    pub fn camera(&self) -> Camera {
        let half = page_width() / 2.0;
        Camera::new(self.eye.eye(), self.eye.at)
            .angle(ANGLE)
            .range(4.0, 3000.0)
            .middle(point(half + self.shifted() * half, 240.0 - self.lifted() * 240.0))
            .dark(rgb(50, 51, 66))
            .lamp(place(144, 438, 234), rgb(204, 194, 176))
            .sun(place(-300, 180, -260), rgb(64, 74, 100))
            .headlight(rgb(46, 46, 50))
    }

    /// How far the picture moves up to make room for the panel, as a share of half the screen.
    pub fn lifted(&self) -> f32 {
        self.panel * 0.34
    }
    /// And how far to the right, for the list of parts.
    fn shifted(&self) -> f32 {
        self.side * if self.settings.wide { 0.42 } else { 0.53 }
    }
    pub fn pointer_on_page(&self) -> Point {
        point((self.pointer.x + 1.0) * page_width() / 2.0, (1.0 - self.pointer.y) * 240.0)
    }

    /// `slides`: the player is moving the view now.
    pub fn move_camera(&mut self, slides: bool) {
        if self.settings.turns_when_idle && !self.still && self.idle > BEFORE_SPIN && self.is_free() {
            self.goal.yaw += 17.189 / 60.0;
        }
        let looking = self.mode_below() == Mode::InHand;
        let mut goal = self.wanted_view(looking);
        if self.pointing && !slides {
            goal.at = self.eye.at; // the picture holds still under the pointer
        }
        if !looking {
            goal.keep_outside(&self.machine);
        }
        if self.still && self.alone == looking as u8 as f32 {
            self.eye = goal;
            self.panel = (self.chosen.is_some() && self.is_free()) as u8 as f32;
            self.side = (self.mode_below() == Mode::Tree) as u8 as f32;
        } else if self.mode != Mode::Intro {
            self.eye.follow(&goal);
            if !looking && self.alone < 0.01 {
                self.eye.keep_outside(&self.machine);
            }
        }
    }

    fn wanted_view(&self, looking: bool) -> Orbit {
        let mut goal = self.goal;
        if let Some(chosen) = self.chosen.filter(|_| looking) {
            let (middle, radius) = self.machine.ball_around(chosen);
            goal.at = middle;
            goal.distance = (radius * 5.0 + 14.0) * self.zoom;
        } else {
            self.look_at_console(&mut goal);
        }
        if self.mode_below() == Mode::Tree {
            goal.distance *= if self.settings.wide { 1.15 } else { 1.42 }; // the console has half the screen
        }
        goal.at += self.pan;
        goal
    }

    fn look_at_console(&self, goal: &mut Orbit) {
        let Machine { apart, lid, known, .. } = &self.machine;
        let beside = self.mode_below() == Mode::Tree;
        goal.at = place(0, 46.0 + apart * (50.0 + lid.at * 20.0), 0);
        if let Some(chosen) = self.chosen {
            goal.at = goal.at.mix(self.machine.middle(chosen), if beside { 0.25 } else { 0.6 });
        }
        goal.distance = 490.0 * (1.0 + apart * (1.2 + lid.at * 0.2)) * self.zoom;
        if self.mode_below() == Mode::InHand || known.controllers == [None; 2] {
            return;
        }

        // Makes room for the controllers, or goes to the one that is chosen. Beside the list there is little space, so there the cursor decides.
        let [left, right] = [glide(self.machine.plugged[0]), glide(self.machine.plugged[1])];
        let (most, least) = (left.max(right), left.min(right));
        let on_controller = |part| known.controllers.into_iter().flatten().any(|whole| is_on(part, whole));
        let near = self.chosen.filter(|part| on_controller(*part) || beside && known.cable == Some(*part));
        if let Some(part) = near {
            goal.at = self.machine.middle(part);
            goal.distance = 430.0 * self.zoom;
        } else if if beside {
            known.controllers.into_iter().flatten().any(|controller| self.is_lit(controller))
        } else {
            self.chosen.is_none()
        } {
            goal.at += place((right - left) * 74.0, -24.0 * most, 92.0 * most);
            goal.distance *= 1.0 + (0.42 * most + 0.3 * least) * (1.0 - 0.75 * apart);
        }
    }
}
