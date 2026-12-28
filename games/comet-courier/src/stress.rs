//! A crowd, to see how much fits in a picture.
use crate::*;

pub struct Stress {
    models: usize,
    sprites: usize,
}
impl Default for Stress {
    fn default() -> Stress {
        Stress { models: 100, sprites: 200 }
    }
}

impl Stress {
    fn say(&self) {
        log!("TRIAL stress {} {}", self.models, self.sprites);
    }
}
impl Scene for Stress {
    fn enter(&mut self) {
        log!("TRIAL scene stress");
        self.say();
    }
    fn update(&mut self) {
        if pressed(A) {
            self.sprites += 100;
            self.say();
        }
        if pressed(X) {
            self.models += 50;
            self.say();
        }
        if pressed(B) {
            fade_to(Title::default());
        }
    }
    fn draw(&self) {
        let now = time() as f32;
        camera(Camera::new(place(0, 14, 24), place(0, 0, 0)));
        for i in 0..self.models {
            let around = i as f32 * 137.5 + now * 0.3;
            let far = 2.0 + (i % 25) as f32 * 0.5;
            let at = place(around.cosine() * far, (i / 25) as f32 - 2.0, around.sine() * far);
            draw([SHIP, CRYSTAL, ROCK][i % 3].scale(0.6).turn(now * 2.0 + around), at);
        }
        for i in 0..self.sprites {
            let way = i as f32 * 29.0;
            let at = point(320.0 + (now * 0.7 + way).sine() * 300.0, 240.0 + (now * 0.9 + way * 1.7).cosine() * 220.0);
            draw(if i % 2 == 0 { GEM } else { SPARK }, at);
        }
        text!(30, 20, "{} models, {} pictures", self.models, self.sprites);
    }
}
