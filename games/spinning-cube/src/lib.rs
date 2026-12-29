//! The smallest program with depth: a cube that spins, and that the stick turns.
use porpoise::prelude::*;

assets!();
scenes!(Cube);

#[derive(Default)]
struct Cube {
    turn: f32,
    tilt: f32,
}

impl Scene for Cube {
    fn update(&mut self) {
        self.turn += 1.0 + stick().x * 4.0;
        self.tilt += stick().y * 4.0;
    }

    fn draw(&self) {
        camera(Camera::new(vec3(0, 2, 6), vec3(0, 0, 0)));
        draw(CUBE.rotate(self.turn).tilt(self.tilt), vec3(0, 0, 0));
        center!(430, "Turn the cube with the stick");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use porpoise::testing::*;

    it!("turns by itself, and faster with the stick", {
        start(Cube::default());
        wait(60);
        expect(current_scene::<Cube>().turn).to_be(60.0);

        push_stick(1, 0);
        wait(60);
        expect(current_scene::<Cube>().turn).to_be_greater_than(300);
    });
}
