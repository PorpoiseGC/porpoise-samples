//! Runs one program, and stops for a pause menu.
use crate::{
    chip::{Chip, LARGEST, Trouble},
    keys::keys_down,
    screen::Screen,
    *,
};

pub const SPEEDS: [&str; 3] = ["Slow", "Normal", "Fast"];
const STEPS: [u32; 3] = [6, 11, 25]; // instructions in each update
pub const NORMAL: usize = 1;

pub struct Runner {
    name: String,
    program: Vec<u8>,
    pub chip: Chip,
    pub screen: Screen,
    pub trouble: Option<Trouble>,
    beeps: bool,
}

impl Default for Runner {
    fn default() -> Runner {
        Runner::new("Bounce", BOUNCE)
    }
}

impl Runner {
    pub fn new(name: &str, program: &[u8]) -> Runner {
        Runner {
            name: name.to_owned(),
            program: program.to_vec(),
            chip: Chip::with(program),
            screen: Screen::default(),
            trouble: None,
            beeps: false,
        }
    }

    fn run(&mut self) {
        self.chip.keys = keys_down();
        let speed = load("speed", NORMAL).min(STEPS.len() - 1);
        for _ in 0..STEPS[speed] {
            if let Err(trouble) = self.chip.step(random(0, 255) as u8) {
                log!("trouble {trouble:?}");
                self.trouble = Some(trouble);
                return;
            }
        }
    }

    /// The beep is a sound that goes round, so it starts and stops at once. A `Stream` would be a tenth of a second late.
    fn sound(&mut self) {
        let wanted = self.chip.beep > 0 && self.trouble.is_none();
        if wanted && !self.beeps {
            music(BEEP);
        } else if !wanted && self.beeps {
            stop_music();
        }
        self.beeps = wanted;
    }

    fn silence(&mut self) {
        self.beeps = false;
        stop_music();
    }
}

impl Scene for Runner {
    fn update(&mut self) {
        if pressed(START) {
            self.silence();
            open(Pause::over(self));
            return;
        }
        if self.trouble.is_none() {
            self.run();
        }
        self.sound();
        self.chip.tick();
        self.screen.follow(&self.chip);
    }

    fn draw(&self) {
        ink(SKY);
        center!(28, "{}", self.name);
        self.screen.draw(point(320, 216));
        if let Some(trouble) = self.trouble {
            ink(ORANGE);
            center!(382, "{}", explain(trouble));
            ink(WHITE);
            center!(416, "Press START");
            return;
        }
        ink(GREY);
        if self.chip.is_waiting_for_key() {
            center!(382, "The program waits for a button");
        } else {
            center!(382, "D-pad 2 4 6 8    A 5    B 0    X 7    Y 9    L 1    R 3");
        }
        center!(416, "Z with A B X Y L R: A to F    START menu");
    }
}

pub fn explain(trouble: Trouble) -> String {
    match trouble {
        Trouble::Unknown(word) => format!("The program stopped: {word:04X} is not an instruction"),
        Trouble::OutsideMemory => "The program stopped: it left the memory".to_owned(),
        Trouble::TooManyCalls => "The program stopped: too many calls".to_owned(),
        Trouble::NoCall => "The program stopped: it left a call that never was".to_owned(),
    }
}

/// Why these bytes cannot be a program, or nothing.
pub fn refuse(program: &[u8]) -> Option<String> {
    if program.is_empty() {
        return Some("The file is empty".to_owned());
    }
    (program.len() > LARGEST).then(|| format!("{} bytes are too many. A program has at most {LARGEST}", program.len()))
}

/// Over the program. It keeps a copy of the bytes, so that it can start again.
#[derive(Default)]
pub struct Pause {
    name: String,
    program: Vec<u8>,
    speed: usize,
}

impl Pause {
    fn over(runner: &Runner) -> Pause {
        let speed = load("speed", NORMAL).min(SPEEDS.len() - 1);
        Pause { name: runner.name.clone(), program: runner.program.clone(), speed }
    }
}

impl Scene for Pause {
    fn see_through(&self) -> bool {
        true
    }

    fn menu(&mut self, menu: &mut Menu) {
        if menu.button("Go on") {
            close();
        }
        if menu.pick("Speed", &mut self.speed, &SPEEDS) {
            save("speed", self.speed);
        }
        if menu.button("Start again") {
            go(Runner::new(&self.name, &self.program));
        }
        if menu.button("Other programs") {
            go(Picker::default());
        }
    }

    fn update(&mut self) {
        if pressed(START) || pressed(B) {
            close();
        }
    }

    fn draw(&self) {
        dim(0.75);
        title!(120, "Paused");
    }
}
