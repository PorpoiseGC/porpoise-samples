//! The game itself: what happens in the cellar, and what it looks like.
use crate::{
    CELLAR, CRYSTAL, DAYLIGHT, EMPTY, FANFARE, GRUMBLE, HEART, HIT, KEY, OUCH, Pause, SPARK, SPLAT, TAKE, WAND, ZAP,
    creature::{Creature, in_front},
    level::Level,
    map::Map,
    player::{MOST_LIVES, Player},
    screens::{Lost, Won},
};
use porpoise::prelude::*;

const DARK: Color = rgb(20, 16, 28);
const RELOAD: u32 = 16; // updates between two shots
const REACH: f32 = 2.2; // how near something must be to pick it up
const GATE_REACH: f32 = 5.0;
const CRYSTALS_IN_ONE: i32 = 6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thing {
    Key,
    Heart,
    Crystal,
}

pub struct Play {
    pub level: Level,
    pub player: Player,
    pub creatures: Vec<Creature>,
    pub things: Vec<(Thing, Vec2)>,
    pub map: Map,
    pub updates: u32,
    /// Counts down after a shot.
    reload: u32,
    sparks: Particles,
    /// Something to say, and for how long.
    words: (&'static str, u32),
}

impl Default for Play {
    fn default() -> Self {
        Play::in_level(CELLAR)
    }
}

impl Play {
    pub fn in_level(text: &str) -> Play {
        let level = Level::from_text(text);
        let start = level.find('@').first().copied().unwrap_or_default();
        let mut things = vec![];
        for (letter, thing) in [('k', Thing::Key), ('h', Thing::Heart), ('c', Thing::Crystal)] {
            things.extend(level.find(letter).into_iter().map(|at| (thing, at)));
        }
        Play {
            player: Player::new(start),
            creatures: Creature::all_in(&level),
            things,
            map: Map::new(&level),
            level,
            updates: 0,
            reload: 0,
            sparks: Particles::new(SPARK),
            words: ("Find the key", 180),
        }
    }

    fn say(&mut self, words: &'static str) {
        self.words = (words, 120);
    }

    fn shoot(&mut self) {
        self.reload = self.reload.saturating_sub(1);
        if !just_pressed(A) || self.reload > 0 {
            return;
        }
        if self.player.crystals == 0 {
            play(EMPTY);
            self.say("The wand is empty. Look for crystals");
            return;
        }
        self.player.crystals -= 1;
        self.reload = RELOAD;
        play(ZAP);
        let direction = self.player.ahead();
        if let Some(number) = in_front(&self.creatures, &self.level, self.player.at, direction) {
            self.hit(number, direction);
        }
    }

    fn hit(&mut self, number: usize, direction: Vec2) {
        let creature = &mut self.creatures[number];
        creature.hit(&self.level, direction);
        let dead = creature.lives == 0;
        if let Some(at) = world_to_screen(creature.foot() + vec3(0, 1, 0)) {
            self.sparks.burst(if dead { 40 } else { 12 }, at, if dead { GREEN } else { SKY });
        }
        if dead {
            self.creatures.remove(number);
        }
        play(if dead { SPLAT } else { HIT });
    }

    fn move_creatures(&mut self) {
        for creature in &mut self.creatures {
            if creature.update(&self.level, self.player.at) {
                play(GRUMBLE);
            }
            if creature.can_bite(self.player.at) && self.player.hurt() {
                play(OUCH);
                rumble(0.9, 18);
            }
        }
        if self.player.lives <= 0 {
            fade_to(Lost);
        }
    }

    fn pick_up(&mut self) {
        let near = self.things.iter().position(|(thing, at)| {
            at.near(self.player.at, REACH) && (*thing != Thing::Heart || self.player.lives < MOST_LIVES)
        });
        let Some(number) = near else { return };
        play(TAKE);
        match self.things.remove(number).0 {
            Thing::Key => {
                self.player.has_key = true;
                self.say("The key! Now find the gate");
            }
            Thing::Heart => self.player.lives += 1,
            Thing::Crystal => self.player.crystals += CRYSTALS_IN_ONE,
        }
    }

    /// The gate sinks when somebody with the key comes near.
    fn move_gate(&mut self) {
        let near = self.level.gates.iter().any(|gate| gate.near(self.player.at, GATE_REACH));
        if near && !self.player.has_key {
            self.say("The gate is locked. Find the key");
        }
        if self.level.open > 0.0 || (near && self.player.has_key) {
            self.level.open = self.level.open.move_towards(1, 0.01);
        }
    }

    fn leave(&mut self) {
        if self.level.at(self.player.at) == 'E' {
            play(FANFARE);
            fade_to(Won { seconds: self.updates / 60 });
        }
    }

    fn draw_things(&self) {
        for (thing, at) in &self.things {
            let picture = match thing {
                Thing::Key => KEY,
                Thing::Heart => HEART,
                Thing::Crystal => CRYSTAL,
            };
            let height = 0.6 + 0.2 * (update_count() as f32 * 3.0).sin_degrees();
            draw(picture.billboard(1.2), vec3(at.x, height, at.y));
        }
        for at in &self.level.exits {
            draw(DAYLIGHT.billboard(3.6), vec3(at.x, 0, at.y));
        }
    }

    fn draw_wand(&self) {
        let swing = (self.player.walked * 70.0).sin_degrees() * 8.0;
        let kick = self.reload as f32 * 2.0;
        let tip = vec2(415.0 + swing, 340.0 + swing.abs() + kick);
        draw(WAND.scale(1.7), tip + vec2(35, 60));
        if self.reload > RELOAD / 2 {
            draw(SPARK.scale(9.0).tint(SKY).glow(), tip + vec2(26, -20));
        }
    }

    fn draw_numbers(&self) {
        for i in 0..self.player.lives {
            draw(HEART, vec2(52 + i * 32, 50));
        }
        draw(CRYSTAL, vec2(52, 88));
        text!(74, 76, "{}", self.player.crystals);
        if self.player.has_key {
            draw(KEY, vec2(52, 126));
        }
        if self.words.1 > 0 {
            center!(420, "{}", self.words.0);
        }
    }
}

impl Scene for Play {
    fn update(&mut self) {
        if just_pressed(START) {
            open(Pause);
        }
        self.updates += 1;
        self.words.1 = self.words.1.saturating_sub(1);
        self.player.update(&self.level);
        self.map.look_around(self.player.at);
        self.shoot();
        self.move_creatures();
        self.pick_up();
        self.move_gate();
        self.leave();
        self.sparks.update();
    }

    fn draw(&self) {
        background(DARK);
        camera(self.player.camera().fog(6.0, 44.0, DARK));
        self.level.draw();
        self.draw_things();
        for creature in &self.creatures {
            creature.draw();
        }
        self.sparks.draw();
        self.draw_wand();
        line(vec2(312, 240), vec2(328, 240), 2, OFF_WHITE.fade(0.6));
        line(vec2(320, 232), vec2(320, 248), 2, OFF_WHITE.fade(0.6));
        if self.player.pain() > 0.0 {
            rectangle(0, 0, 640, 480, RED.fade(self.player.pain() * 0.5));
        }
        self.map.draw(&self.level, &self.player);
        self.draw_numbers();
    }
}
