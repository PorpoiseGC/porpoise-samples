//! What counts for how much, and what the player has to do. It knows nothing about where things are or how they look.
use crate::table::Part;

const BUMPER: i32 = 100;
const SLING: i32 = 50;
const SPIN: i32 = 60;
const BUOY: i32 = 500;
const LETTER: i32 = 500;
const BRIDGE: i32 = 2_500;
const HARBOUR: i32 = 1_000;
const ALL_THREE: i32 = 5_000;
const SHIP: i32 = 20_000;
const MOST_TIMES: i32 = 6;
const TASK_LASTS: u32 = 75 * 60; // updates
pub const SHIPS: usize = 6;

/// One ship comes home for each of these.
pub struct Task {
    pub words: &'static str,
    /// What has to be touched, and how often.
    counts: fn(Part) -> bool,
    times: i32,
}

pub const TASKS: [Task; SHIPS] = [
    Task { words: "Light the lamp: hit the bumpers", counts: |part| matches!(part, Part::Bumper(_)), times: 10 },
    Task { words: "Mark the way: hit the buoys", counts: |part| matches!(part, Part::Buoy(_)), times: 3 },
    Task { words: "Follow the current: turn the spinner", counts: |part| part == Part::Spinner, times: 12 },
    Task { words: "Open the road: cross the bridge", counts: |part| part == Part::Bridge, times: 2 },
    Task { words: "Signal the fleet: roll over S E A", counts: |part| matches!(part, Part::Letter(_)), times: 3 },
    Task {
        words: "Bring supplies: cross, then harbour",
        counts: |part| matches!(part, Part::Bridge | Part::Harbour),
        times: 3,
    },
];

/// Something that the player should see and hear.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum News {
    TaskBegins,
    TaskMissed,
    ShipHome,
    Letters,
    Buoys,
    Storm,
    StormOver,
}

impl News {
    pub fn words(self) -> &'static str {
        match self {
            News::TaskBegins => "A ship calls",
            News::TaskMissed => "The ship turned back",
            News::ShipHome => "Ship home!",
            News::Letters => "S E A: counts for more",
            News::Buoys => "The left side is safe",
            News::Storm => "STORM! Three balls",
            News::StormOver => "The storm is over",
        }
    }
}

pub struct Rules {
    pub score: i32,
    /// Everything counts for so many times its points.
    pub times: i32,
    pub letters: [bool; 3],
    pub buoys: [bool; 3],
    /// Throws the ball back once when it would be lost on the left.
    pub left_is_safe: bool,
    pub ships: usize,
    /// How much is left of the task, and for how many updates.
    pub left: i32,
    pub time: u32,
    pub storm: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            score: 0,
            times: 1,
            letters: [false; 3],
            buoys: [false; 3],
            left_is_safe: true,
            ships: 0,
            left: 0,
            time: 0,
            storm: false,
        }
    }
}

impl Rules {
    pub fn task(&self) -> Option<&'static Task> {
        (self.time > 0).then(|| &TASKS[self.ships])
    }

    pub fn update(&mut self) -> Option<News> {
        if self.time == 0 {
            return None;
        }
        self.time -= 1;
        (self.time == 0).then_some(News::TaskMissed)
    }

    /// Counts what a ball touched. When two things happen at once, the larger one is the news.
    pub fn touch(&mut self, part: Part) -> Option<News> {
        self.score(match part {
            Part::Bumper(_) => BUMPER,
            Part::Sling(_) => SLING,
            Part::Spinner => SPIN,
            Part::Bridge => BRIDGE,
            Part::Harbour => HARBOUR,
            Part::Buoy(number) if !self.buoys[number] => BUOY,
            Part::Letter(number) if !self.letters[number] => LETTER,
            _ => return None, // it is lit already, or worth nothing
        });
        let news = self.light(part);
        self.count_for_task(part).or(news).or_else(|| self.begin_task(part))
    }

    fn score(&mut self, points: i32) {
        let storm = if self.storm { 2 } else { 1 };
        self.score += points * self.times * storm;
    }

    fn light(&mut self, part: Part) -> Option<News> {
        match part {
            Part::Buoy(number) => {
                self.buoys[number] = true;
                if self.buoys != [true; 3] {
                    return None;
                }
                self.buoys = [false; 3];
                self.left_is_safe = true;
                self.score(ALL_THREE);
                Some(News::Buoys)
            }
            Part::Letter(number) => {
                self.letters[number] = true;
                if self.letters != [true; 3] {
                    return None;
                }
                self.letters = [false; 3];
                self.score(ALL_THREE);
                self.times = (self.times + 1).min(MOST_TIMES);
                Some(News::Letters)
            }
            _ => None,
        }
    }

    fn count_for_task(&mut self, part: Part) -> Option<News> {
        let task = self.task()?;
        if !(task.counts)(part) {
            return None;
        }
        self.left -= 1;
        if self.left > 0 {
            return None;
        }
        self.time = 0;
        self.ships += 1;
        self.score(SHIP);
        if self.ships < SHIPS {
            return Some(News::ShipHome);
        }
        self.ships = 0;
        self.storm = true;
        Some(News::Storm)
    }

    /// The harbour gives the next task when there is none.
    fn begin_task(&mut self, part: Part) -> Option<News> {
        if part != Part::Harbour || self.time > 0 || self.storm {
            return None;
        }
        self.time = TASK_LASTS;
        self.left = TASKS[self.ships].times;
        Some(News::TaskBegins)
    }

    /// The flippers also move the lit letters, so a good player can light the one that is missing.
    pub fn turn_letters(&mut self, to_the_right: bool) {
        if to_the_right {
            self.letters.rotate_right(1);
        } else {
            self.letters.rotate_left(1);
        }
    }

    pub fn end_storm(&mut self) -> News {
        self.storm = false;
        News::StormOver
    }

    /// The next ball starts with a smaller factor, and with the left side safe again.
    pub fn next_ball(&mut self) {
        self.times = 1;
        self.left_is_safe = true;
        self.time = 0;
    }
}
