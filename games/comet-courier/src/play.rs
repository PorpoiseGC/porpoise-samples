//! The game itself: loading, playing, the pause and the results.
use crate::{
    rules::{CRYSTALS, Controls, Event, Game},
    *,
};

#[derive(Default)]
pub struct Loading {
    file: Option<Pending>,
    shown: u32,
}

impl Scene for Loading {
    fn enter(&mut self) {
        log!("COMET scene loading");
        self.file = Some(read_file("backdrop.bin"));
    }
    fn update(&mut self) {
        self.shown += 1;
        let Some(answer) = self.file.as_mut().and_then(|file| file.take()) else { return };
        let sky = answer.ok().and_then(|bytes| Canvas::from_blocks(512, 512, &bytes));
        if sky.is_some() {
            log!("COMET backdrop ok {} {}", self.shown * 1000 / 60, self.shown);
        } else {
            log!("COMET backdrop none");
        }
        fade_to(Play::new(sky));
    }
    fn draw(&self) {
        draw(SPINNER.rotate(self.shown as f32 * 6.0), vec2(320, 220));
        center!(280, "Loading");
    }
}

pub struct Play {
    game: Game,
    pub sky: Option<Canvas>,
    sparks: Particles,
    eye: Vec3,
}

impl Play {
    pub fn new(sky: Option<Canvas>) -> Play {
        Play { game: Game::new(LEVEL.load()), sky, sparks: Particles::new(SPARK), eye: vec3(0, 0, 0) }
    }
    fn view(&self) -> Camera {
        Camera::new(self.eye + vec3(0, 11, 13), self.eye)
    }

    /// What the rules said, and what the player sees and hears of it.
    fn react(&mut self, event: Event) {
        match event {
            Event::Collected(at) => {
                play(COLLECT);
                log!("COMET crystal {} {}", self.game.crystals, self.game.score);
                if let Some(at) = world_to_screen(at) {
                    self.sparks.burst(24, at, SKY);
                }
            }
            Event::Hit | Event::Lost => {
                play(BANG);
                if RUMBLE_ON.load() {
                    rumble(1.0, 20);
                }
                if self.game.seconds_left() > 0 {
                    log!("COMET hit {}", self.game.lives);
                }
            }
            Event::Won => {
                play(COLLECT);
                log!("COMET crystal {} {}", self.game.crystals, self.game.score);
            }
        }
        if event == Event::Won || event == Event::Lost {
            fade_to(Results::new(event == Event::Won, self.game.score));
        }
    }
}
impl Default for Play {
    fn default() -> Play {
        Play::new(None)
    }
}

impl Scene for Play {
    fn enter(&mut self) {
        log!("COMET scene play");
    }

    fn update(&mut self) {
        if just_pressed(START) {
            open(Pause::default());
            return;
        }
        let safe = held(L);
        let event = self.game.step(Controls {
            steer: stick(),
            safe,
            take_crystal: safe && just_pressed(Z),
            drop_rock: safe && just_pressed(Y),
        });
        self.eye = self.eye.lerp(self.game.ship, 0.08);
        self.sparks.update();
        if every(30) {
            log!("COMET pos {:.2} {:.2}", self.game.ship.x, self.game.ship.z);
        }
        if let Some(event) = event {
            self.react(event);
        }
    }

    fn draw(&self) {
        let game = &self.game;
        let turn = update_count() as f32;
        if let Some(sky) = &self.sky {
            draw(sky.image().size(640.0, 480.0), vec2(320, 240));
        }

        camera(self.view());
        draw(GROUND, vec3(0, 0, 0));
        draw(CRYSTAL.rotate(turn * 3.0), game.crystal + vec3(0, 0.9, 0));
        for (i, rock) in game.rocks.iter().enumerate() {
            draw(ROCK.rotate(turn + i as f32 * 40.0).tilt(turn), rock.at + vec3(0, 0.8, 0));
        }
        if game.ship_is_visible() {
            draw(SHIP.rotate(game.heading), game.ship + vec3(0, 0.7, 0));
        }

        self.sparks.draw();
        draw(GEM, vec2(44, 42));
        text!(66, 28, "{} / {CRYSTALS}", game.crystals);
        center!(28, "{}", game.seconds_left());
        right!(600, 28, "{}", game.score);
        for i in 0..game.lives {
            draw(HEART, vec2(44 + i * 34, 440));
        }
    }
}

#[derive(Default)]
pub struct Pause {
    row: usize,
}

impl Scene for Pause {
    fn is_overlay(&self) -> bool {
        true
    }
    fn enter(&mut self) {
        log!("COMET scene pause\nCOMET paused");
    }
    fn update(&mut self) {
        if just_pressed(START) || just_pressed(B) {
            self.unpause();
        }
    }
    fn menu(&mut self, menu: &mut Menu) {
        menu.sounds(SELECT, SELECT);
        if menu.button("Resume") {
            self.unpause();
        }
        if menu.button("Restart") {
            fade_to(Loading::default());
        }
        if menu.button("Quit") {
            fade_to(Title::default());
        }
        say_row(menu, &mut self.row);
    }
    fn draw(&self) {
        dim(0.6);
        title!(130, "Paused");
    }
}
impl Pause {
    fn unpause(&self) {
        log!("COMET resumed");
        close();
    }
}

#[derive(Default)]
pub struct Results {
    won: bool,
    score: i32,
    best: i32,
    shown: u32,
    ready: bool,
}

impl Results {
    fn new(won: bool, score: i32) -> Results {
        log!("COMET result {} {score}", if won { "won" } else { "lost" });
        let best = BEST.load();
        BEST.save(best.max(score));
        porpoise::save::save_again();
        Results { won, score, best, ..Results::default() }
    }
}
impl Scene for Results {
    fn update(&mut self) {
        self.shown += 1;
        if !self.ready && !card_is_busy() {
            self.ready = true;
            say_card();
            log!("COMET scene results");
        }
        if self.ready && just_pressed(A) {
            fade_to(Title::default());
        }
    }
    fn draw(&self) {
        title!(130, "{}", if self.won { "Delivered!" } else { "Lost in space" });
        center!(220, "Score {}", self.score);
        center!(254, "Best score {}", self.best.max(self.score));
        if self.score > self.best {
            let size = ease_out_back(self.shown as f32 / 30.0);
            draw(GEM.scale(size * 1.5), vec2(220, 330));
            draw(GEM.scale(size * 1.5), vec2(420, 330));
            text_color(GOLD);
            center!(318, "New best!");
            text_color(OFF_WHITE);
        }
        center!(420, "Press A");
    }
}
