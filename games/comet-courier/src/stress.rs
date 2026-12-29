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
        log!("COMET stress {} {}", self.models, self.sprites);
    }
}
impl Scene for Stress {
    fn enter(&mut self) {
        log!("COMET scene stress");
        self.say();
    }
    fn update(&mut self) {
        if just_pressed(A) {
            self.sprites += 100;
            self.say();
        }
        if just_pressed(X) {
            self.models += 50;
            self.say();
        }
        if just_pressed(B) {
            fade_to(Title::default());
        }
    }
    fn draw(&self) {
        let now = update_count() as f32;
        camera(Camera::new(vec3(0, 14, 24), vec3(0, 0, 0)));
        for i in 0..self.models {
            let around = i as f32 * 137.5 + now * 0.3;
            let far = 2.0 + (i % 25) as f32 * 0.5;
            let at = vec3(around.cos_degrees() * far, (i / 25) as f32 - 2.0, around.sin_degrees() * far);
            draw([SHIP, CRYSTAL, ROCK][i % 3].scale(0.6).rotate(now * 2.0 + around), at);
        }
        for i in 0..self.sprites {
            let way = i as f32 * 29.0;
            let at = vec2(
                320.0 + (now * 0.7 + way).sin_degrees() * 300.0,
                240.0 + (now * 0.9 + way * 1.7).cos_degrees() * 220.0,
            );
            draw(if i % 2 == 0 { GEM } else { SPARK }, at);
        }
        text!(30, 20, "{} models, {} pictures", self.models, self.sprites);
    }
}
