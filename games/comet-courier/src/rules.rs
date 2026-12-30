//! The rules of the game. They know nothing of pictures or sounds: `step` says what happened.
use porpoise::prelude::*;

pub const CRYSTALS: i32 = 10;
const FIELD: f32 = 20.0; // from the middle to the edge
const SHIP: f32 = 0.8; // how large things are, from their middle
const CRYSTAL: f32 = 0.9;
const ROCK: f32 = 1.0;
const TOP_SPEED: f32 = 12.0 / 60.0;
const SPEED_UP: f32 = 40.0 / 3600.0;
const SLOW_DOWN: f32 = 24.0 / 3600.0;

pub struct Rock {
    pub at: Vec3,
    speed: Vec3,
    pub placed: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    Collected(Vec3),
    Hit,
    Won,
    Lost,
}
#[derive(Default)]
pub struct Controls {
    pub steer: Vec2,
    pub safe: bool,
    pub take_crystal: bool,
    pub drop_rock: bool,
}

pub struct Game {
    pub ship: Vec3,
    speed: Vec3,
    pub heading: f32,
    pub crystal: Vec3,
    pub rocks: Vec<Rock>,
    pub crystals: i32,
    pub score: i32,
    pub lives: i32,
    pub blink: u32,
    time: u32,
}

fn somewhere(size: f32, away_from: Vec3, gap: f32) -> Vec3 {
    let reach = FIELD - size;
    loop {
        let at = vec3(random(-reach, reach), 0, random(-reach, reach));
        if !at.near(away_from, gap) {
            return at;
        }
    }
}

impl Game {
    /// Everybody gets the same rocks and crystals, so that scores can be compared.
    pub fn new(difficulty: usize) -> Game {
        Game::from_seed(difficulty, 0x2F6E2B1)
    }
    pub fn from_seed(difficulty: usize, seed: u32) -> Game {
        set_random_seed(seed);
        let middle = Vec3::default();
        let pace = [2.0, 3.0, 4.0][difficulty] / 60.0;
        let rocks = (0..[24, 32, 40][difficulty])
            .map(|_| {
                let way: f32 = random(0.0, 360.0);
                Rock {
                    at: somewhere(ROCK, middle, 6.0),
                    speed: vec3(way.cos_degrees(), 0, way.sin_degrees()) * pace,
                    placed: false,
                }
            })
            .collect();
        Game {
            ship: middle,
            speed: middle,
            heading: 0.0,
            crystal: somewhere(CRYSTAL, middle, 4.0),
            rocks,
            crystals: 0,
            score: 0,
            lives: 3,
            blink: 0,
            time: 60 * 60,
        }
    }
    pub fn seconds_left(&self) -> u32 {
        self.time.div_ceil(60)
    }
    pub fn ship_is_visible(&self) -> bool {
        (self.blink / 4).is_multiple_of(2)
    }

    /// One sixtieth of a second.
    pub fn step(&mut self, controls: Controls) -> Option<Event> {
        self.blink = self.blink.saturating_sub(1);
        self.time -= 1;
        if self.time == 0 {
            return Some(Event::Lost);
        }
        self.fly(controls.steer);
        for rock in &mut self.rocks {
            rock.drift();
        }
        if controls.take_crystal {
            self.ship = self.crystal;
        }
        if controls.drop_rock {
            self.rocks[0].at = self.ship;
            self.rocks[0].placed = true;
        }
        self.collect().or_else(|| self.crash(controls.safe))
    }

    fn fly(&mut self, steer: Vec2) {
        let wish = vec3(steer.x, 0, steer.y);
        let steering = wish.length() > 0.0;
        self.speed = self.speed.move_towards(wish * TOP_SPEED, if steering { SPEED_UP } else { SLOW_DOWN });
        self.ship += self.speed;
        let reach = FIELD - SHIP;
        self.ship.x = self.ship.x.clamp(-reach, reach);
        self.ship.z = self.ship.z.clamp(-reach, reach);
        if steering {
            self.heading = wish.heading();
        }
    }
    fn collect(&mut self) -> Option<Event> {
        if !self.ship.near(self.crystal, SHIP + CRYSTAL) {
            return None;
        }
        self.crystals += 1;
        self.score += 100;
        if self.crystals == CRYSTALS {
            self.score += self.time as i32 / 60 * 10;
            return Some(Event::Won);
        }
        let taken = self.crystal;
        self.crystal = somewhere(CRYSTAL, self.ship, 4.0);
        Some(Event::Collected(taken))
    }
    /// `safe` is for tests: then only a rock that a test placed can hurt.
    fn crash(&mut self, safe: bool) -> Option<Event> {
        if self.blink > 0 {
            return None;
        }
        let rock = self.rocks.iter_mut().find(|rock| (rock.placed || !safe) && self.ship.near(rock.at, SHIP + ROCK))?;
        rock.placed = false;
        self.lives -= 1;
        self.blink = 90;
        Some(if self.lives == 0 { Event::Lost } else { Event::Hit })
    }
}
impl Rock {
    fn drift(&mut self) {
        if self.placed {
            return;
        }
        self.at += self.speed;
        let reach = FIELD - ROCK;
        if self.at.x.abs() > reach && self.at.x * self.speed.x > 0.0 {
            self.speed.x = -self.speed.x;
        }
        if self.at.z.abs() > reach && self.at.z * self.speed.z > 0.0 {
            self.speed.z = -self.speed.z;
        }
    }
}
