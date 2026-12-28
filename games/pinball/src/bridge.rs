//! The bridge goes over the table, so a ball on it touches nothing and only rolls along its line.
use porpoise::prelude::*;

const STEEP: f32 = 0.08; // how much slower the ball gets in one update on the way up, and faster on the way down
const TOP: f32 = 0.45; // where the way down begins, as a share of the whole

pub struct Ride {
    /// How far the ball is, in dots, and how fast it goes.
    along: f32,
    speed: f32,
}

pub enum Rolls {
    On,
    /// Over the bridge, at this speed.
    Across(Point),
    /// It was too slow, and comes out where it went in.
    Back(Point),
}

impl Ride {
    pub fn new(speed: f32) -> Ride {
        Ride { along: 0.0, speed }
    }

    pub fn update(&mut self, way: &[Point]) -> Rolls {
        let whole = length_of(way);
        self.speed += if self.along < whole * TOP { -STEEP } else { STEEP };
        self.along += self.speed;
        if self.along < 0.0 {
            Rolls::Back((way[0] - way[1]).direction() * -self.speed)
        } else if self.along > whole {
            let [.., before, last] = way else { return Rolls::On };
            // A net at the end takes most of the speed away.
            Rolls::Across((*last - *before).direction() * 2.0)
        } else {
            Rolls::On
        }
    }

    pub fn place(&self, way: &[Point]) -> Point {
        let mut left = self.along;
        for ends in way.windows(2) {
            let length = (ends[1] - ends[0]).length();
            if left <= length {
                return ends[0].mix(ends[1], (left / length).max(0.0));
            }
            left -= length;
        }
        way[way.len() - 1]
    }
}

fn length_of(way: &[Point]) -> f32 {
    way.windows(2).map(|ends| (ends[1] - ends[0]).length()).sum()
}
