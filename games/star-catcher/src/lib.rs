//! Star Catcher: catch the stars, dodge the rocks.
use porpoise::prelude::*;

#[cfg(test)]
mod tests;

assets!(); // everything in assets/, by name
scenes!(Title, Play, GameOver); // the game starts with the first one

#[derive(Default)]
struct Title;

impl Scene for Title {
    fn update(&mut self) {
        if just_pressed(A) {
            go(Play::default());
        }
    }

    fn draw(&self) {
        title!(150, "STAR CATCHER");
        center!(230, "Best score {}", load("best", 0));
        center!(300, "Press A to start");
    }
}

struct Play {
    ship: Vec2,
    stars: Vec<Vec2>,
    rocks: Vec<Vec2>,
    score: i32,
    lives: i32,
}

impl Default for Play {
    fn default() -> Self {
        Play { ship: vec2(320, 400), stars: vec![], rocks: vec![], score: 0, lives: 3 }
    }
}

impl Scene for Play {
    fn update(&mut self) {
        self.ship += stick() * 5;
        self.ship.keep_on_screen();

        if every(30) {
            self.stars.push(vec2(random(20, 620), -20));
        }
        if every(50) {
            self.rocks.push(vec2(random(20, 620), -20));
        }
        for star in &mut self.stars {
            star.y += 3.0;
        }
        for rock in &mut self.rocks {
            rock.y += 4.0;
        }

        let caught = self.stars.remove_if(|star| star.near(self.ship, 28));
        if caught > 0 {
            self.score += caught;
            play(COIN);
        }

        let hits = self.rocks.remove_if(|rock| rock.near(self.ship, 24));
        if hits > 0 {
            self.lives -= hits;
            play(CRASH);
            rumble(0.8, 15);
        }

        self.stars.remove_if(|star| star.is_below_screen());
        self.rocks.remove_if(|rock| rock.is_below_screen());

        if self.lives <= 0 {
            if self.score > load("best", 0) {
                save("best", self.score);
            }
            go(GameOver { score: self.score });
        }
    }

    fn draw(&self) {
        for star in &self.stars {
            draw(STAR, star);
        }
        for rock in &self.rocks {
            draw(ROCK, rock);
        }
        draw(SHIP, self.ship);

        text!(40, 30, "Stars {}", self.score);
        for i in 0..self.lives {
            draw(HEART, vec2(600 - i * 30, 40));
        }
    }
}

#[derive(Default)]
struct GameOver {
    score: i32,
}

impl Scene for GameOver {
    fn update(&mut self) {
        if just_pressed(A) {
            go(Title);
        }
    }

    fn draw(&self) {
        title!(150, "GAME OVER");
        center!(230, "You caught {} stars", self.score);
        center!(300, "Press A");
    }
}
