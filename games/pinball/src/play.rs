//! The game itself: points, balls, and what it all looks like.
use crate::{
    BALL, BUMPER, BUMPER_LIT, DING, FLIP, FLIPPER, JACKPOT, LAUNCH, LOST, POP, Pause, SLING, SPARK, TABLE, TARGET,
    TARGET_LIT,
    physics::Physics,
    screens::Over,
    table::{
        self, BUMPERS, DRAIN, GATE, LANE, PIVOTS, Part, SLINGS, TABLE_LEFT, TABLE_RIGHT, TARGETS, WALL_HALF, WALLS,
    },
};
use kit::{prelude::*, sound::play_with};

pub const BALLS: i32 = 3;
const PULLED: f32 = 0.3; // how far a shoulder button must go to lift a flipper
const CHARGE: f32 = 1.0 / 60.0; // how much stronger the launch gets with every update that A is held
const WEAKEST: f32 = 7.6; // of a launch, in metres a second
const STRONGEST: f32 = 9.6;
const GLOW: u32 = 12; // updates that something stays lit after a touch
const SAFE: u32 = 60 * 6; // a ball that is lost sooner after its launch comes back
const RAIL: Colour = rgb(150, 168, 214);

const BUMPER_POINTS: i32 = 100;
const SLING_POINTS: i32 = 50;
const TARGET_POINTS: i32 = 500;
const ALL_TARGETS_POINTS: i32 = 5000;

pub struct Play {
    pub physics: Physics,
    pub score: i32,
    pub balls: i32,
    /// Every time all targets are lit, everything counts for more.
    pub times: i32,
    pub targets: [bool; 3],
    bumpers_lit: [u32; 3],
    slings_lit: [u32; 2],
    lifted: [bool; 2],
    /// From 0 to 1, as long as A is held.
    charge: f32,
    pub since_launch: u32,
    sparks: Sparks,
    words: (&'static str, u32),
}

impl Default for Play {
    fn default() -> Self {
        Play {
            physics: Physics::new(),
            score: 0,
            balls: BALLS,
            times: 1,
            targets: [false; 3],
            bumpers_lit: [0; 3],
            slings_lit: [0; 2],
            lifted: [false; 2],
            charge: 0.0,
            since_launch: 0,
            sparks: Sparks::new(SPARK).pull(0.05),
            words: ("", 0),
        }
    }
}

impl Play {
    fn say(&mut self, words: &'static str) {
        self.words = (words, 100);
    }

    fn move_flippers(&mut self) {
        let lifted = [trigger_left() > PULLED, trigger_right() > PULLED];
        if (0..2).any(|side| lifted[side] && !self.lifted[side]) {
            play(FLIP);
        }
        self.lifted = lifted;
    }

    /// Holding A pulls the spring back, and letting go launches the ball.
    fn launch(&mut self) {
        if !self.physics.waits() {
            self.charge = 0.0;
        } else if held(A) {
            self.charge = (self.charge + CHARGE).min(1.0);
        } else if self.charge > 0.0 {
            self.physics.launch(WEAKEST + (STRONGEST - WEAKEST) * self.charge);
            self.charge = 0.0;
            self.since_launch = 0;
            play(LAUNCH);
        }
    }

    fn move_ball(&mut self) {
        let mut touched = vec![];
        self.physics.update(self.lifted, |part| touched.push(part));
        for part in touched {
            self.touch(part);
        }
    }

    /// Gives points for what the ball touched. While something is still lit, it does not count again.
    pub fn touch(&mut self, part: Part) {
        match part {
            Part::Bumper(number) if self.bumpers_lit[number] == 0 => {
                self.bumpers_lit[number] = GLOW;
                self.score += BUMPER_POINTS * self.times;
                self.sparks.burst(10, self.physics.ball(), GOLD);
                play_with(POP, 1.0, 1.0 + number as f32 * 0.2);
                rumble(0.5, 5);
            }
            Part::Sling(side) if self.slings_lit[side] == 0 => {
                self.slings_lit[side] = GLOW;
                self.score += SLING_POINTS * self.times;
                play(SLING);
            }
            Part::Target(number) if !self.targets[number] => {
                self.targets[number] = true;
                self.score += TARGET_POINTS * self.times;
                play(DING);
                self.look_at_targets();
            }
            _ => {}
        }
    }

    fn look_at_targets(&mut self) {
        if self.targets == [true; 3] {
            self.targets = [false; 3];
            self.score += ALL_TARGETS_POINTS * self.times;
            self.times += 1;
            self.sparks.burst(60, TARGETS[1], GREEN);
            self.say("All targets!");
            play(JACKPOT);
        }
    }

    fn look_for_lost_ball(&mut self) {
        if self.physics.ball().y < DRAIN {
            return;
        }
        self.physics.new_ball();
        if self.since_launch < SAFE {
            self.say("Have it back");
            return;
        }
        self.balls -= 1;
        play(LOST);
        self.say("Ball lost");
        if self.balls == 0 {
            fade_to(Over { score: self.score });
        }
    }

    fn draw_table(&self) {
        draw(TABLE.corner(), point(TABLE_LEFT, 480.0 - TABLE.height()));
        for wall in WALLS {
            for ends in wall.windows(2) {
                line(ends[0], ends[1], WALL_HALF * 2.0, RAIL);
            }
        }
        if !self.physics.waits() && self.physics.ball().x < LANE {
            line(GATE[0], GATE[1], 2, RAIL);
        }
        for (side, [top, bottom, back]) in SLINGS.into_iter().enumerate() {
            let colour = if self.slings_lit[side] > 0 { GOLD } else { PURPLE };
            line(top, bottom, 5, colour);
            line(bottom, back, 3, RAIL);
            line(back, top, 3, RAIL);
        }
    }

    fn draw_parts(&self) {
        for (number, at) in BUMPERS.into_iter().enumerate() {
            let lit = self.bumpers_lit[number] as f32 / GLOW as f32;
            draw(if lit > 0.0 { BUMPER_LIT } else { BUMPER }.scale(0.9 + lit * 0.12), at);
        }
        for (number, at) in TARGETS.into_iter().enumerate() {
            draw(if self.targets[number] { TARGET_LIT } else { TARGET }, at);
        }
        for (side, pivot) in PIVOTS.into_iter().enumerate() {
            draw(FLIPPER.turn(self.physics.angle(side)), pivot);
        }
    }

    /// The spring in the lane. It gets shorter while A is held.
    fn draw_spring(&self) {
        let top = table::BALL_WAITS.y + table::BALL_RADIUS + self.charge * 10.0;
        rectangle(LANE + 6.0, top, TABLE_RIGHT - LANE - 12.0, 3, ORANGE);
        if self.charge > 0.0 {
            rectangle(LANE + 12.0, 440.0 - self.charge * 200.0, 6, self.charge * 200.0 - 10.0, ORANGE.fade(0.7));
        }
    }

    fn draw_numbers(&self) {
        ink(GREY);
        text!(36, 60, "Score");
        text!(36, 130, "Balls");
        text!(490, 60, "Best");
        text!(490, 130, "Points");
        ink(WHITE);
        text!(36, 86, "{}", self.score);
        text!(490, 86, "{}", load("best", 0).max(self.score));
        text!(490, 156, "times {}", self.times);
        for ball in 0..self.balls {
            draw(BALL, point(46 + ball * 26, 170));
        }
        ink(GREY);
        text!(36, 380, "L and R:");
        text!(36, 404, "flippers");
        if self.physics.waits() {
            ink(ORANGE);
            text!(484, 380, "Hold A,");
            text!(484, 404, "then let go");
        }
        if self.words.1 > 0 {
            ink(GOLD);
            text!(self.words_left(), 256, "{}", self.words.0);
        }
    }

    /// The words stand in the middle of the table, which is not the middle of the screen.
    fn words_left(&self) -> f32 {
        (TABLE_LEFT + LANE) / 2.0 - SMALL.width(format_args!("{}", self.words.0)) / 2.0
    }
}

impl Scene for Play {
    fn update(&mut self) {
        if pressed(START) {
            open(Pause);
        }
        for lit in self.bumpers_lit.iter_mut().chain(&mut self.slings_lit) {
            *lit = lit.saturating_sub(1);
        }
        self.words.1 = self.words.1.saturating_sub(1);
        self.since_launch += 1;
        self.move_flippers();
        self.launch();
        self.move_ball();
        self.look_for_lost_ball();
        self.sparks.update();
    }

    fn draw(&self) {
        background(NIGHT);
        self.draw_table();
        self.draw_spring();
        self.draw_parts();
        draw(BALL, self.physics.ball());
        self.sparks.draw();
        self.draw_numbers();
    }
}
