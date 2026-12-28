//! Reads where everything on the table is from `assets/layout.txt`. The physics and the drawing both ask here.
use porpoise::prelude::*;

pub const DRAIN: f32 = 474.0; // a ball below this is lost
pub const BALL_RADIUS: f32 = 8.0; // half as wide as it is
pub const WALL_HALF: f32 = 3.0;
pub const BUMPER_RADIUS: f32 = 23.0;
pub const BUOY_HALF: Point = Point { x: 6.0, y: 13.0 }; // half its size
pub const FLIPPER_LONG: f32 = 50.0; // from the pivot to the middle of its round tip
pub const FLIPPER_HALF: f32 = 6.5;
pub const FLIPPER_REST: f32 = 28.0; // degrees down from level, and as far up when it is lifted

/// What a ball can touch or reach.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Wall,
    Flipper,
    Bumper(usize),
    Buoy(usize),
    Sling(usize),
    Letter(usize),
    Spinner,
    Harbour,
    /// The ball went all the way over it.
    Bridge,
    /// The ball rolls to the drain at the side of the table, 0 for left and 1 for right.
    Outside(usize),
}

#[derive(Default, Clone)]
pub struct Table {
    /// Lines that the ball bounces off, each from point to point.
    pub walls: Vec<Vec<Point>>,
    /// Closes the lane as soon as the ball has left it.
    pub gate: Vec<Point>,
    pub ball: Point,
    /// Left and right.
    pub flippers: Vec<Point>,
    /// Corners of the triangles above the flippers. The first two are the side that kicks.
    pub slings: Vec<Vec<Point>>,
    pub letters: Vec<Point>,
    pub bumpers: Vec<Point>,
    pub buoys: Vec<Point>,
    pub spinner: Point,
    pub harbour: Point,
    pub bridge: Vec<Point>,
}

impl Table {
    /// Says which line it does not understand, or what is missing.
    pub fn read(text: &str) -> Result<Table, String> {
        let mut table = Table::default();
        for (number, line) in text.lines().enumerate() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            table.add(line).ok_or_else(|| format!("Line {} makes no sense: {line}", number + 1))?;
        }
        table.complete()
    }

    fn add(&mut self, line: &str) -> Option<()> {
        let (kind, places) = line.split_once(' ')?;
        let points: Vec<Point> = places.split_whitespace().map(read_point).collect::<Option<_>>()?;
        let first = *points.first()?;
        match kind {
            "wall" => self.walls.push(points),
            "gate" => self.gate = points,
            "ball" => self.ball = first,
            "flipper" => self.flippers.push(first),
            "sling" => self.slings.push(points),
            "letter" => self.letters.push(first),
            "bumper" => self.bumpers.push(first),
            "buoy" => self.buoys.push(first),
            "spinner" => self.spinner = first,
            "harbour" => self.harbour = first,
            "bridge" => self.bridge = points,
            _ => return None,
        }
        Some(())
    }

    /// The rules count on these numbers.
    fn complete(self) -> Result<Table, String> {
        let wanted = [
            ("gate with 2 points", self.gate.len() == 2),
            ("2 flippers", self.flippers.len() == 2),
            ("2 slings with 3 corners", self.slings.len() == 2 && self.slings.iter().all(|sling| sling.len() == 3)),
            ("3 letters", self.letters.len() == 3),
            ("3 bumpers", self.bumpers.len() == 3),
            ("3 buoys", self.buoys.len() == 3),
            ("bridge", self.bridge.len() > 1),
        ];
        match wanted.iter().find(|(_, there)| !there) {
            Some((what, _)) => Err(format!("The table needs a {what}")),
            None => Ok(self),
        }
    }

    /// Where the lane begins in which a ball waits.
    pub fn lane(&self) -> f32 {
        self.gate[0].x
    }

    /// The middle between the flippers, which is not the middle of the screen.
    pub fn middle(&self) -> f32 {
        (self.flippers[0].x + self.flippers[1].x) / 2.0
    }
}

fn read_point(text: &str) -> Option<Point> {
    let (x, y) = text.split_once(',')?;
    Some(point(x.parse::<f32>().ok()?, y.parse::<f32>().ok()?))
}
