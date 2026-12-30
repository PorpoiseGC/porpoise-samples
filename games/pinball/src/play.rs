//! One game: the buttons, the balls that are left, and what is heard and felt.
use crate::{
    DING, FLIP, HORN, JACKPOT, LAUNCH, LOST, POP, Pause, SLING, SPARK, THUNDER, TICK, WHOOSH,
    physics::Physics,
    rules::{News, Rules},
    screens::Over,
    table::{Part, Table},
    view::Lights,
};
use porpoise::{prelude::*, sound::play_with};

pub const BALLS: i32 = 3;
const PULLED: f32 = 0.3; // how far a shoulder button must go to lift a flipper
const CHARGE: f32 = 1.0 / 60.0; // how much stronger the launch gets with every update that A is held
const WEAKEST: f32 = 7.6; // of a launch, in metres a second
const STRONGEST: f32 = 9.8;
const SAFE: u32 = 60 * 8; // a ball that is lost sooner after its launch comes back, once
const WORDS_STAY: u32 = 110;
const NUDGE: f32 = 0.9; // metres a second
const NUDGE_COSTS: u32 = 70; // updates until it is forgotten
const TOO_MUCH: u32 = 160; // and the table tilts
const STORM_BALLS: u32 = 2; // besides the one that is there
const BETWEEN_STORM_BALLS: u32 = 80;

pub struct Play {
    pub table: Table,
    pub physics: Physics,
    pub rules: Rules,
    pub lights: Lights,
    pub balls: i32,
    pub lifted: [bool; 2],
    /// From 0 to 1, as long as A is held.
    pub charge: f32,
    pub since_launch: u32,
    given_back: bool,
    /// Grows with every push, and the table tilts when it is too much.
    pushed: u32,
    pub tilted: bool,
    /// Balls that the storm still brings, and updates until the next one.
    storm_balls: u32,
    next_storm_ball: u32,
    pub sparks: Particles,
    pub words: (&'static str, u32),
}

impl Default for Play {
    fn default() -> Self {
        Play::on(crate::own_table())
    }
}

impl Play {
    pub fn on(table: Table) -> Play {
        Play {
            physics: Physics::new(table.clone()),
            table,
            rules: Rules::default(),
            lights: Lights::default(),
            balls: BALLS,
            lifted: [false; 2],
            charge: 0.0,
            since_launch: 0,
            given_back: false,
            pushed: 0,
            tilted: false,
            storm_balls: 0,
            next_storm_ball: 0,
            sparks: Particles::new(SPARK).gravity(0.05),
            words: ("", 0),
        }
    }

    fn say(&mut self, words: &'static str) {
        self.words = (words, WORDS_STAY);
    }

    fn move_flippers(&mut self) {
        let lifted = [trigger_left() > PULLED, trigger_right() > PULLED].map(|pulled| pulled && !self.tilted);
        for side in 0..2 {
            if lifted[side] && !self.lifted[side] {
                play(FLIP);
                self.rules.turn_letters(side == 1);
            }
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
            self.shoot(WEAKEST + (STRONGEST - WEAKEST) * self.charge);
            self.charge = 0.0;
            self.since_launch = 0;
        }
    }

    fn shoot(&mut self, speed: f32) {
        self.physics.launch(speed);
        play(LAUNCH);
    }

    /// B pushes the table up, left and right push it to the side. Whoever does it too often loses the ball.
    fn nudge(&mut self) {
        self.pushed = self.pushed.saturating_sub(1);
        let push = [(B, vec2(0, -NUDGE)), (LEFT, vec2(-NUDGE, 0)), (RIGHT, vec2(NUDGE, 0))];
        let Some((_, push)) = push.into_iter().find(|(button, _)| just_pressed(*button)) else { return };
        if self.tilted || self.physics.waits() {
            return;
        }
        self.physics.nudge(push);
        self.lights.shake = push * 5.0;
        rumble(1.0, 12);
        self.pushed += NUDGE_COSTS;
        if self.pushed > TOO_MUCH {
            self.tilted = true;
            self.say("TILT");
            play(LOST);
        }
    }

    fn move_balls(&mut self) {
        let mut touched = vec![];
        self.physics.update(self.lifted, |part, at| touched.push((part, at)));
        for (part, at) in touched {
            self.touch(part, at);
        }
    }

    pub fn touch(&mut self, part: Part, at: Vec2) {
        if self.tilted || !self.lights.touch(part) {
            return;
        }
        match part {
            Part::Outside(0) if self.rules.left_is_safe => {
                self.rules.left_is_safe = false;
                self.physics.save_at_side();
                self.say("Saved!");
                play(LAUNCH);
            }
            Part::Bumper(number) => {
                self.sparks.burst(10, at, GOLD);
                play_with(POP, 1.0, 1.0 + number as f32 * 0.2);
                rumble(1.0, 12);
            }
            Part::Sling(_) => play(SLING),
            Part::Buoy(_) | Part::Letter(_) => play(DING),
            Part::Bridge => play(WHOOSH),
            Part::Harbour => play(HORN),
            _ => {}
        }
        // One pass turns the spinner a few times, and those count while it turns.
        if part != Part::Spinner {
            let news = self.rules.touch(part);
            self.tell(news);
        }
    }

    fn turn_spinner(&mut self) {
        if self.lights.spinner_turns() && !self.tilted {
            play(TICK);
            let news = self.rules.touch(Part::Spinner);
            self.tell(news);
        }
    }

    fn tell(&mut self, news: Option<News>) {
        let Some(news) = news else { return };
        self.say(news.words());
        log!("news {news:?}");
        match news {
            News::TaskBegins | News::StormOver => {}
            News::TaskMissed => play(LOST),
            News::Letters | News::Buoys => play(JACKPOT),
            News::ShipHome => {
                play(JACKPOT);
                self.sparks.burst(50, self.lights.lamp, GOLD);
            }
            News::Storm => {
                play(THUNDER);
                rumble(1.0, 40);
                self.storm_balls = STORM_BALLS;
                self.next_storm_ball = BETWEEN_STORM_BALLS;
            }
        }
    }

    fn bring_storm_balls(&mut self) {
        if self.storm_balls == 0 {
            return;
        }
        self.next_storm_ball = self.next_storm_ball.saturating_sub(1);
        if self.next_storm_ball == 0 && !self.physics.waits() {
            self.physics.new_ball();
            self.shoot(STRONGEST);
            self.since_launch = 0;
            self.storm_balls -= 1;
            self.next_storm_ball = BETWEEN_STORM_BALLS;
        }
    }

    fn look_for_lost_balls(&mut self) {
        if self.physics.take_lost_balls() == 0 {
            return;
        }
        if self.rules.storm && self.storm_balls == 0 && self.physics.balls.len() == 1 {
            let news = self.rules.end_storm();
            self.tell(Some(news));
        }
        if !self.physics.balls.is_empty() {
            return;
        }
        self.physics.new_ball();
        if self.since_launch < SAFE && !self.given_back && !self.tilted {
            self.given_back = true;
            self.say("Have it back");
            return;
        }
        self.lose_ball();
    }

    fn lose_ball(&mut self) {
        self.balls -= 1;
        self.tilted = false;
        self.given_back = false;
        self.storm_balls = 0;
        self.rules.storm = false;
        self.rules.next_ball();
        play(LOST);
        self.say("Ball lost");
        if self.balls == 0 {
            fade_to(Over { score: self.rules.score });
        }
    }
}

impl Scene for Play {
    fn update(&mut self) {
        if just_pressed(START) {
            open(Pause);
        }
        self.words.1 = self.words.1.saturating_sub(1);
        self.since_launch += 1;
        self.move_flippers();
        self.launch();
        self.nudge();
        self.move_balls();
        self.turn_spinner();
        self.bring_storm_balls();
        self.look_for_lost_balls();
        let news = self.rules.update();
        self.tell(news);
        self.lights.update(&self.table, &self.rules);
        self.sparks.update();
    }

    fn draw(&self) {
        self.draw_everything();
    }
}
