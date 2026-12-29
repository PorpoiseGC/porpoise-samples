//! The game itself: the hero in the level, coins, hearts and the moving view.
use crate::{
    hero::{HALF, Hero, Wish},
    level::Level,
    screens::DAY,
    *,
};

pub const HEARTS: i32 = 3;
const HURT_TIME: u32 = 45; // how long the hero tumbles before they come back
const MIDDLE: f32 = 320.0;
const FOREST: Color = rgb(84, 156, 136); // under the hills
const STICK_COUNTS: f32 = 0.3; // less than this is not meant

pub struct Play {
    pub level: Level,
    pub hero: Hero,
    /// Where the hero comes back after they are hurt.
    pub home: Vec2,
    pub hearts: i32,
    pub coins: i32,
    pub all_coins: i32,
    pub updates: u32,
    /// More than 0 while the hero tumbles.
    pub hurt: u32,
}

impl Default for Play {
    fn default() -> Self {
        Play::in_level(LEVEL)
    }
}

impl Play {
    pub fn in_level(text: &str) -> Play {
        let level = Level::from_text(text);
        Play {
            hero: Hero::new(level.start),
            home: level.start,
            hearts: HEARTS,
            coins: 0,
            all_coins: level.coins(),
            updates: 0,
            hurt: 0,
            level,
        }
    }

    fn look_around(&mut self) {
        let found = self.level.find(self.hero.at, HALF);
        if found.coins > 0 {
            self.coins += found.coins;
            play(DING);
        }
        if let Some(flag) = found.flag.filter(|flag| *flag != self.home) {
            self.home = flag;
            play(CHECK);
            log!("flag");
        }
        let fell = self.hero.at.y - HALF.y > self.level.height() as f32;
        if found.hurt || fell {
            self.get_hurt();
        } else if found.goal {
            log!("won");
            go(Won::new(self.updates, self.coins, self.all_coins));
        }
    }

    fn get_hurt(&mut self) {
        self.hearts -= 1;
        self.hurt = HURT_TIME;
        self.hero.speed = vec2(0, -7);
        play(OUCH);
        rumble(0.7, 15);
        log!("hurt, {} left", self.hearts);
    }

    /// The hero flies up and falls out of the picture. No wall stops them.
    fn tumble(&mut self) {
        self.hero.speed.y += 0.5;
        self.hero.at.y += self.hero.speed.y;
        self.hurt -= 1;
        if self.hurt > 0 {
            return;
        }
        if self.hearts > 0 {
            self.hero = Hero::new(self.home);
        } else {
            go(TryAgain { coins: self.coins });
        }
    }

    /// The top left corner of what is on the screen. The hero is in the middle, except near the ends.
    pub fn view(&self) -> Vec2 {
        let furthest = (self.level.width() as f32 - 2.0 * MIDDLE).max(0.0);
        let x = (self.hero.at.x - MIDDLE).clamp(0.0, furthest);
        vec2(x as i32, 0) // whole pixels keep the squares sharp
    }

    fn draw_hero(&self) {
        let picture = HERO.frame(self.hero.frame(), 2, 1);
        let at = self.hero.at - vec2(0, 2); // the picture is a little higher than the box
        let turn = (HURT_TIME - self.hurt) as f32 * 9.0;
        match (self.hurt > 0, self.hero.looks_left) {
            (true, _) => draw(picture.rotate(turn), at),
            (false, true) => draw(picture.mirror(), at),
            (false, false) => draw(picture, at),
        }
    }

    fn draw_words(&self) {
        draw(COIN_DISC, vec2(50, 44));
        text!(68, 32, "{} of {}", self.coins, self.all_coins);
        for i in 0..self.hearts {
            draw(HEART, vec2(590 - i * 32, 44));
        }
    }
}

/// What the buttons say.
fn wish() -> Wish {
    let across = stick().x + held(RIGHT) as i32 as f32 - held(LEFT) as i32 as f32;
    let run = if across.abs() < STICK_COUNTS { 0.0 } else { across.clamp(-1.0, 1.0) };
    Wish { run, jump_now: just_pressed(A), jump_held: held(A) }
}

/// Clouds and hills are further away, so they move more slowly than the level.
pub fn draw_far_away(view: Vec2) {
    const CLOUDS: [(i32, i32); 5] = [(60, 120), (290, 95), (520, 135), (760, 100), (980, 125)];
    const HILLS: i32 = 9;
    const VALLEY: i32 = 389; // where the hills end
    scroll(view * 0.2);
    for at in CLOUDS {
        draw(CLOUD, at);
    }
    scroll(view * 0.4);
    for i in 0..HILLS {
        draw(HILL, vec2(i * 250, VALLEY - 60));
    }
    scroll((0, 0));
    rectangle(0, VALLEY, 640, 480 - VALLEY, FOREST);
}

impl Scene for Play {
    fn enter(&mut self) {
        background(DAY);
        play_music(TUNE);
    }

    fn update(&mut self) {
        if just_pressed(START) {
            open(Pause);
            return;
        }
        if self.hurt > 0 {
            self.tumble();
            return;
        }
        self.updates += 1;
        if self.hero.step(wish(), &self.level) {
            play(JUMP);
        }
        self.look_around();
        if every(2) {
            log!("at {} {}", self.hero.at.x as i32, self.hero.at.y as i32); // for the script in flows/
        }
    }

    fn draw(&self) {
        let view = self.view();
        draw_far_away(view);
        scroll(view);
        self.level.draw(view, self.home);
        self.draw_hero();
        scroll((0, 0));
        self.draw_words();
    }
}
