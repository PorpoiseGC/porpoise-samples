//! What the table looks like: the parts, the lighthouse and the numbers beside it.
use crate::{
    BALL, BUMPER, BUMPER_LIT, BUOY, BUOY_LIT, FLIPPER, SHIP, TABLE,
    play::Play,
    rules::{Rules, SHIPS},
    screens::BEST,
    table::{BALL_RADIUS, Part, Table, WALL_HALF},
};
use porpoise::prelude::*;

const GLOW: u32 = 12; // updates that something stays lit after a touch
const RAIL: Color = rgb(150, 178, 196);
const BRIDGE_COLOR: Color = rgb(232, 150, 84);
const SPIN: f32 = 34.0; // degrees in an update, just after a ball went through
const SLOWS_DOWN: f32 = 0.985;
const STANDS_STILL: f32 = 4.0;
const LAMP: Vec2 = Vec2 { x: 309.0, y: 286.0 };
const BEAM: f32 = 150.0;
const LEFT_SIDE: i32 = 18; // where the numbers start
const RIGHT_SIDE: i32 = 514;
const SIDE_WIDTH: i32 = 112;

/// What glows, turns or shakes. Nothing here changes the game, except that a lit part does not count twice.
pub struct Lights {
    bumpers: [u32; 3],
    slings: [u32; 2],
    /// Degrees, and degrees in one update.
    spinner: f32,
    spinning: f32,
    half_turns: i32,
    /// Degrees. The lamp looks at what the player should hit.
    beam: f32,
    pub lamp: Vec2,
    pub shake: Vec2,
}

impl Default for Lights {
    fn default() -> Lights {
        Lights {
            bumpers: [0; 3],
            slings: [0; 2],
            spinner: 0.0,
            spinning: 0.0,
            half_turns: 0,
            beam: 0.0,
            lamp: LAMP,
            shake: Vec2::default(),
        }
    }
}

impl Lights {
    /// Lights a part up. False when it is still lit from the last touch.
    pub fn touch(&mut self, part: Part) -> bool {
        let lit = match part {
            Part::Bumper(number) => &mut self.bumpers[number],
            Part::Sling(side) => &mut self.slings[side],
            Part::Spinner => {
                self.spinning = SPIN;
                return true;
            }
            _ => return true,
        };
        let is_new = *lit == 0;
        if is_new {
            *lit = GLOW;
        }
        is_new
    }

    /// Turns it further, and says when another half turn is done.
    pub fn spinner_turns(&mut self) -> bool {
        if self.spinning < STANDS_STILL {
            return false;
        }
        self.spinner += self.spinning;
        self.spinning *= SLOWS_DOWN * SLOWS_DOWN;
        let half_turns = (self.spinner / 180.0) as i32;
        let is_new = half_turns != self.half_turns;
        self.half_turns = half_turns;
        is_new
    }

    pub fn update(&mut self, table: &Table, rules: &Rules) {
        for lit in self.bumpers.iter_mut().chain(&mut self.slings) {
            *lit = lit.saturating_sub(1);
        }
        self.shake = self.shake * -0.7;
        match aim_of(table, rules) {
            Some(aim) => {
                let wanted = (aim - self.lamp).angle();
                self.beam += shortest_turn(self.beam, wanted) * 0.08;
            }
            None => self.beam += if rules.storm { 9.0 } else { 0.8 },
        }
        self.beam %= 360.0;
    }
}

/// From -180 to 180 degrees, so that the lamp never goes the long way round.
fn shortest_turn(from: f32, to: f32) -> f32 {
    (to - from + 900.0) % 360.0 - 180.0
}

/// Where the lamp should point: at what the task wants, or at the harbour, which gives the next one.
fn aim_of(table: &Table, rules: &Rules) -> Option<Vec2> {
    if rules.storm {
        return None;
    }
    let wanted = [table.bumpers[2], table.buoys[1], table.spinner, table.bridge[0], table.letters[1], table.bridge[0]];
    Some(if rules.task().is_some() { wanted[rules.ships] } else { table.harbour })
}

impl Play {
    pub fn draw_everything(&self) {
        background(NIGHT);
        scroll(self.lights.shake);
        draw(TABLE, vec2(TABLE.width() / 2.0 + 147.0, TABLE.height() / 2.0 + 16.0));
        self.draw_beam();
        self.draw_ships();
        self.draw_lines();
        self.draw_places();
        self.draw_parts();
        self.draw_balls(false);
        self.draw_bridge();
        self.draw_balls(true);
        self.sparks.draw();
        scroll(vec2(0, 0));
        self.draw_numbers();
        self.draw_task();
        self.draw_words();
    }

    fn draw_beam(&self) {
        let lamp = self.lights.lamp;
        let end = |side: f32| lamp + vec2(BEAM, 0).rotated(self.lights.beam + side);
        let (light, dark) = (GOLD.fade(0.45), GOLD.fade(0.0));
        quad_gradient([lamp, end(-13.0), end(13.0), lamp], [light, dark, dark, light]);
        circle(lamp, 7, GOLD);
    }

    /// The ships that are home lie around the lighthouse.
    fn draw_ships(&self) {
        for ship in 0..SHIPS {
            let at = self.lights.lamp + vec2(0, 46).rotated(ship as f32 * 34.0 - 85.0);
            let is_home = ship < self.rules.ships || self.rules.storm;
            draw(SHIP.tint(if is_home { OFF_WHITE } else { OFF_WHITE.fade(0.22) }), at);
        }
    }

    fn draw_lines(&self) {
        for ends in self.table.walls.iter().flat_map(|wall| wall.windows(2)) {
            line(ends[0], ends[1], WALL_HALF * 2.0, RAIL);
        }
        let lane = self.table.lane();
        if self.physics.balls.iter().all(|ball| ball.at.x < lane) {
            line(self.table.gate[0], self.table.gate[1], 2, RAIL);
        }
        for (side, corners) in self.table.slings.iter().enumerate() {
            let is_lit = self.lights.slings[side] > 0;
            line(corners[0], corners[1], 5, if is_lit { GOLD } else { RED });
            line(corners[1], corners[2], 3, RAIL);
            line(corners[2], corners[0], 3, RAIL);
        }
        let ball = self.table.ball;
        let top = ball.y + BALL_RADIUS + self.charge * 10.0;
        rectangle(ball.x - 9.0, top, 18, 3, ORANGE);
        if self.charge > 0.0 {
            rectangle(ball.x - 3.0, 430.0 - self.charge * 200.0, 6, self.charge * 200.0, ORANGE.fade(0.7));
        }
    }

    fn draw_places(&self) {
        for (number, at) in self.table.letters.iter().enumerate() {
            text_color(if self.rules.letters[number] { GOLD } else { OFF_WHITE.fade(0.35) });
            center_at!(at.x, at.y - 12.0, "{}", ["S", "E", "A"][number]);
        }
        circle(self.table.harbour, 14, RAIL);
        circle(self.table.harbour, 11, BLACK);
        // It turns about the line across the lane, so it looks lower and higher again.
        let high = 13.0 * vec2(1, 0).rotated(self.lights.spinner).x.abs() + 2.0;
        let spinner = self.table.spinner;
        rectangle(spinner.x - 11.0, spinner.y - high / 2.0, 22, high, SKY);
        if self.rules.left_is_safe {
            let arrow = vec2(self.table.walls[0][0].x + 14.0, 440);
            polygon(&[arrow + vec2(0, -9), arrow + vec2(8, 5), arrow + vec2(-8, 5)], GREEN);
        }
    }

    fn draw_parts(&self) {
        for (number, at) in self.table.bumpers.iter().enumerate() {
            let lit = self.lights.bumpers[number] as f32 / GLOW as f32;
            draw(if lit > 0.0 { BUMPER_LIT } else { BUMPER }.scale(0.84 + lit * 0.12), *at);
        }
        for (number, at) in self.table.buoys.iter().enumerate() {
            draw(if self.rules.buoys[number] { BUOY_LIT } else { BUOY }, *at);
        }
        for (side, pivot) in self.table.flippers.iter().enumerate() {
            draw(FLIPPER.scale(0.93).rotate(self.physics.angle(side)), *pivot);
        }
    }

    fn draw_balls(&self, on_bridge: bool) {
        for ball in self.physics.balls.iter().filter(|ball| ball.is_on_bridge() == on_bridge) {
            draw(BALL.scale(0.85), ball.at);
        }
    }

    /// Two rails, and nothing between them, so that the ball below stays visible.
    fn draw_bridge(&self) {
        for ends in self.table.bridge.windows(2) {
            let along = (ends[1] - ends[0]).direction() * 9.0;
            let aside = vec2(-along.y, along.x);
            line(ends[0] + aside, ends[1] + aside, 2, BRIDGE_COLOR);
            line(ends[0] - aside, ends[1] - aside, 2, BRIDGE_COLOR);
        }
    }

    fn draw_numbers(&self) {
        text_color(GRAY);
        text!(LEFT_SIDE, 40, "Score");
        text!(LEFT_SIDE, 110, "Balls");
        text!(LEFT_SIDE, 180, "Counts");
        text!(RIGHT_SIDE, 40, "Best");
        text_color(OFF_WHITE);
        text!(LEFT_SIDE, 66, "{}", self.rules.score);
        text!(LEFT_SIDE, 206, "times {}", self.rules.times * if self.rules.storm { 2 } else { 1 });
        text!(RIGHT_SIDE, 66, "{}", BEST.load().max(self.rules.score));
        for ball in 0..self.balls {
            draw(BALL, vec2(LEFT_SIDE + 10 + ball * 26, 150));
        }
    }

    /// What to do next, in words. The lamp shows where.
    fn draw_task(&self) {
        text_color(GOLD);
        if self.physics.waits() {
            paragraph(RIGHT_SIDE, 330, SIDE_WIDTH, "Hold A, then let go");
        }
        match self.rules.task() {
            Some(task) => {
                paragraph(RIGHT_SIDE, 120, SIDE_WIDTH, task.words);
                text_color(OFF_WHITE);
                text!(RIGHT_SIDE, 250, "{} to go", self.rules.left);
                text!(RIGHT_SIDE, 276, "{} s", self.rules.time / 60);
            }
            None if self.rules.storm => {
                paragraph(RIGHT_SIDE, 120, SIDE_WIDTH, "Storm! All points count twice");
            }
            None => {
                paragraph(RIGHT_SIDE, 120, SIDE_WIDTH, "Enter the harbour: a ship waits for you");
            }
        }
    }

    fn draw_words(&self) {
        if self.words.1 > 0 {
            text_color(GOLD);
            center_at!(self.table.middle(), 366, "{}", self.words.0);
        }
    }
}
