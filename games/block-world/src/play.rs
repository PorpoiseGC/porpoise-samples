//! The game itself. First the world is made, a little in each update; then you walk in it.
use crate::{
    DIG, PICK, PUT, Pause, READY, THUD,
    blocks::{Block, FOR_BUILDING},
    chunks::{self, Chunks},
    memory,
    target::{self, Target, target},
    terrain::{make_ground, plant_trees},
    walker::Walker,
    world::{HIGH, WIDE, World},
};
use kit::prelude::*;

const SKY_COLOUR: Colour = rgb(150, 200, 240);
const FOG: (f32, f32) = (26.0, 46.0); // from here on things fade, and there they are gone
const AGAIN: u32 = 14; // updates until the next block, as long as the button is held
const MOST_CHANGES: usize = 1500; // so that a save stays small
const PUSHED: f32 = 0.5; // how far a shoulder button must go

pub struct Play {
    pub seed: u32,
    pub world: World,
    pub chunks: Chunks,
    pub walker: Walker,
    pub target: Option<Target>,
    pub chosen: usize,
    /// How much of the world is made, in rows: first the ground, then the trees.
    rows: i32,
    pub ready: bool,
    /// Counts down until the shoulder buttons do something again.
    rest: u32,
    frame: Solid,
    words: (&'static str, u32),
}

impl Default for Play {
    fn default() -> Self {
        Play::new(load("seed", 7))
    }
}

impl Play {
    pub fn new(seed: u32) -> Play {
        Play {
            seed,
            world: World::empty(),
            chunks: Chunks::new(),
            walker: Walker::at(place(0, 0, 0)),
            target: None,
            chosen: 0,
            rows: 0,
            ready: false,
            rest: 0,
            frame: target::frame(),
            words: ("", 0),
        }
    }

    /// One piece of the work: a row of ground, a row of trees, or a chunk.
    fn make_some(&mut self) {
        if self.rows < WIDE {
            make_ground(&mut self.world, self.rows, self.seed);
        } else if self.rows < WIDE * 2 {
            plant_trees(&mut self.world, self.rows - WIDE, self.seed);
        }
        self.rows += 1;
        if self.rows == WIDE * 2 {
            self.world.repeat(&saved_changes(self.seed));
        }
        if self.rows > WIDE * 2 {
            self.chunks.work(&self.world);
            self.ready = self.chunks.waiting() == 0;
        }
        if self.ready {
            self.begin();
        }
    }

    fn begin(&mut self) {
        self.walker = Walker::at(self.world.start());
        play(READY);
        log!("world ready: {} chunks with {} faces", chunks::COUNT, self.chunks.faces());
        let [taken, most, left] = [memory::taken(), memory::most(), memory::left()].map(|bytes| bytes / 1024);
        log!("memory: {taken} KB taken, {most} KB at most, {left} KB left");
    }

    /// How much of the work is done, from 0 to 1.
    fn progress(&self) -> f32 {
        let all = WIDE as usize * 2 + chunks::COUNT;
        1.0 - (WIDE as usize * 2 - self.rows.min(WIDE * 2) as usize + self.chunks.waiting()) as f32 / all as f32
    }

    /// Puts another block at a spot, and has the chunks around it made again.
    fn change(&mut self, target: Target, block: Block) {
        if self.world.changes.len() >= MOST_CHANGES {
            self.words = ("This world is full of changes", 120);
            return;
        }
        let at = if block == Block::Air { target.block } else { target.before };
        self.world.change(at, block);
        self.chunks.changed(at, block == Block::Air);
        play(if block == Block::Air { DIG } else { PUT });
        rumble(0.4, 4);
    }

    fn use_hands(&mut self) {
        self.rest = self.rest.saturating_sub(1);
        let (dig, put) = (trigger_right() > PUSHED, trigger_left() > PUSHED);
        if !dig && !put {
            self.rest = 0;
        }
        let Some(target) = self.target else { return };
        if self.rest > 0 || dig == put {
            return;
        }
        if dig {
            self.change(target, Block::Air);
        } else if target.before.y < HIGH && !self.walker.is_in(target.before) {
            self.change(target, FOR_BUILDING[self.chosen]);
        }
        self.rest = AGAIN;
    }

    fn choose(&mut self) {
        let step = pressed(RIGHT) as usize + pressed(LEFT) as usize * (FOR_BUILDING.len() - 1);
        if step > 0 {
            self.chosen = (self.chosen + step) % FOR_BUILDING.len();
            play(PICK);
        }
    }

    fn walk(&mut self) {
        if self.walker.update(&self.world) {
            play(THUD);
        }
        self.target = target(&self.world, self.walker.eye(), self.walker.ahead());
    }

    fn draw_world(&self) {
        let eye = self.walker.eye();
        let view = Camera::new(eye, eye + self.walker.ahead()).angle(60.0).range(0.1, FOG.1 + 2.0);
        camera(view.fog(FOG.0, FOG.1, SKY_COLOUR));
        self.chunks.draw();
        if let Some(target) = self.target {
            draw(&self.frame, target.block.corner());
        }
    }

    fn draw_bar(&self) {
        const STEP: i32 = 44;
        let left = 320 - STEP * FOR_BUILDING.len() as i32 / 2;
        rectangle(left - 4, 404, STEP * FOR_BUILDING.len() as i32 + 8, 48, BLACK.fade(0.45));
        for (i, block) in FOR_BUILDING.iter().enumerate() {
            let middle = point(left + STEP * i as i32 + STEP / 2, 428);
            if i == self.chosen {
                rectangle(middle.x - 21.0, middle.y - 21.0, 42, 42, GOLD);
            }
            draw(block.side(), middle);
        }
    }

    fn draw_progress(&self) {
        background(NIGHT);
        title!(150, "Making the world");
        rectangle(160, 250, 320, 16, GREY.fade(0.4));
        rectangle(160, 250, 320.0 * self.progress(), 16, GREEN);
    }
}

/// What was changed in this world in an earlier game.
fn saved_changes(seed: u32) -> Vec<u32> {
    if load("seed", seed) == seed { load("changes", vec![]) } else { vec![] }
}

impl Scene for Play {
    fn update(&mut self) {
        if !self.ready {
            self.make_some();
            return;
        }
        if pressed(START) {
            save("seed", self.seed);
            save("changes", self.world.packed_changes());
            open(Pause);
        }
        self.words.1 = self.words.1.saturating_sub(1);
        self.choose();
        self.walk();
        self.use_hands();
        self.chunks.work(&self.world);
    }

    fn draw(&self) {
        if !self.ready {
            self.draw_progress();
            return;
        }
        background(SKY_COLOUR);
        self.draw_world();
        rectangle(311, 239, 18, 2, WHITE.fade(0.8));
        rectangle(319, 231, 2, 18, WHITE.fade(0.8));
        self.draw_bar();
        if self.words.1 > 0 {
            center!(370, "{}", self.words.0);
        }
    }
}
