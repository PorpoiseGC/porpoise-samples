//! The ball and what it bounces off, moved by rapier2d. Nothing else in the game knows about rapier.
use crate::table::*;
use kit::prelude::*;
use rapier2d::prelude::{
    ColliderBuilder, ColliderHandle, PhysicsWorld, RigidBodyBuilder, RigidBodyHandle, Rotation, Vector,
};

const PIXELS: f32 = 100.0; // in one metre: rapier expects things to be about as large as people and boxes
const PULL: f32 = 6.2; // the table is tilted, so less than the 9.8 of a real fall
pub const STEPS: usize = 2; // in one update, so that a fast flipper does not jump over the ball
const FLIP: f32 = 10.0; // degrees in one step
const FASTEST: f32 = 13.0; // metres in a second
const BUMPER_KICK: f32 = 4.6;
const SLING_KICK: f32 = 4.2;

pub struct Physics {
    world: PhysicsWorld,
    ball: RigidBodyHandle,
    ball_shape: ColliderHandle,
    gate: ColliderHandle,
    flippers: [RigidBodyHandle; 2],
    /// Degrees up from where they rest, for left and right.
    lift: [f32; 2],
    parts: Vec<(ColliderHandle, Part)>,
}

impl Physics {
    /// The table with a ball that waits in the lane.
    pub fn new() -> Physics {
        let mut world = PhysicsWorld::new();
        world.gravity = Vector::new(0.0, PULL);
        world.integration_parameters.dt = 1.0 / (60 * STEPS) as f32;

        let ball = RigidBodyBuilder::dynamic().translation(metres(BALL_WAITS)).ccd_enabled(true).can_sleep(false);
        let (ball, ball_shape) =
            world.insert(ball, ColliderBuilder::ball(BALL_RADIUS / PIXELS).restitution(0.4).friction(0.1));

        let mut parts = add_table(&mut world);
        let gate = world.insert_collider(bar(GATE[0], GATE[1]).enabled(false), None);
        let flippers = PIVOTS.map(|pivot| {
            let body = RigidBodyBuilder::kinematic_position_based().translation(metres(pivot));
            let tip = Vector::new(FLIPPER_LONG / PIXELS, 0.0);
            let shape = ColliderBuilder::capsule_from_endpoints(Vector::new(0.0, 0.0), tip, FLIPPER_HALF / PIXELS);
            let (body, shape) = world.insert(body, shape.restitution(0.3).friction(0.3));
            parts.push((shape, Part::Flipper));
            body
        });
        let mut new = Physics { world, ball, ball_shape, gate, flippers, lift: [0.0; 2], parts };
        for side in 0..2 {
            let rotation = Rotation::new(new.angle(side) * RADIANS);
            new.world.bodies[flippers[side]].set_rotation(rotation, true);
        }
        new
    }

    pub fn ball(&self) -> Point {
        let at = self.world.bodies[self.ball].translation();
        point(at.x, at.y) * PIXELS
    }

    /// Pixels in one update.
    pub fn speed(&self) -> Point {
        let speed = self.world.bodies[self.ball].linvel();
        point(speed.x, speed.y) * (PIXELS / 60.0)
    }

    /// The angle of a flipper in degrees, clockwise from the right.
    pub fn angle(&self, side: usize) -> f32 {
        let left = FLIPPER_REST - self.lift[side];
        if side == 0 { left } else { 180.0 - left }
    }

    /// A ball that lies still at a point.
    pub fn put_ball(&mut self, at: Point) {
        let ball = &mut self.world.bodies[self.ball];
        ball.set_translation(metres(at), true);
        ball.set_linvel(Vector::new(0.0, 0.0), true);
    }

    pub fn new_ball(&mut self) {
        self.put_ball(BALL_WAITS);
        self.world.colliders[self.gate].set_enabled(false);
    }

    /// Whether the ball lies still in the lane.
    pub fn waits(&self) -> bool {
        self.ball().near(BALL_WAITS, 14) && self.speed().length() < 0.3
    }

    /// `speed` is in metres a second.
    pub fn launch(&mut self, speed: f32) {
        self.world.bodies[self.ball].set_linvel(Vector::new(0.0, -speed), true);
    }

    /// One update of the game. Calls `touch` for each part that the ball touches.
    pub fn update(&mut self, lifted: [bool; 2], mut touch: impl FnMut(Part)) {
        for _ in 0..STEPS {
            self.move_flippers(lifted);
            self.world.step();
            self.find_touches(&mut touch);
            self.slow_down();
        }
        if self.ball().x < LANE - BALL_RADIUS {
            self.world.colliders[self.gate].set_enabled(true);
        }
    }

    fn move_flippers(&mut self, lifted: [bool; 2]) {
        for (side, up) in lifted.into_iter().enumerate() {
            let goal = if up { FLIPPER_REST * 2.0 } else { 0.0 };
            self.lift[side] = self.lift[side].towards(goal, FLIP);
            let rotation = Rotation::new(self.angle(side) * RADIANS);
            self.world.bodies[self.flippers[side]].set_next_kinematic_rotation(rotation);
        }
    }

    fn find_touches(&mut self, touch: &mut impl FnMut(Part)) {
        let mut kick = None;
        for pair in self.world.contact_pairs_with(self.ball_shape).filter(|pair| pair.has_any_active_contact()) {
            let other = if pair.collider1 == self.ball_shape { pair.collider2 } else { pair.collider1 };
            let Some((_, part)) = self.parts.iter().find(|(shape, _)| *shape == other) else { continue };
            touch(*part);
            kick = kick.or(self.kick(*part));
        }
        if let Some(speed) = kick {
            self.world.bodies[self.ball].set_linvel(Vector::new(speed.x, speed.y), true);
        }
    }

    /// The speed that bumpers and slings give to the ball: straight away from them.
    fn kick(&self, part: Part) -> Option<Point> {
        match part {
            Part::Bumper(number) => Some((self.ball() - BUMPERS[number]).direction() * BUMPER_KICK),
            Part::Sling(side) => {
                let [top, bottom, _] = SLINGS[side];
                let along = (bottom - top).direction();
                let away = if side == 0 { point(along.y, -along.x) } else { point(-along.y, along.x) };
                let gap = self.ball() - top;
                let in_front = gap.x * away.x + gap.y * away.y > 0.0;
                in_front.then(|| away * SLING_KICK)
            }
            _ => None,
        }
    }

    fn slow_down(&mut self) {
        let ball = &mut self.world.bodies[self.ball];
        let speed = ball.linvel();
        let length = point(speed.x, speed.y).length();
        if length > FASTEST {
            ball.set_linvel(speed * (FASTEST / length), true);
        }
    }
}

const RADIANS: f32 = core::f32::consts::PI / 180.0;

fn metres(at: Point) -> Vector {
    Vector::new(at.x / PIXELS, at.y / PIXELS)
}

/// A wall with round ends.
fn bar(from: (f32, f32), to: (f32, f32)) -> ColliderBuilder {
    let ends = [from, to].map(|(x, y)| metres(point(x, y)));
    ColliderBuilder::capsule_from_endpoints(ends[0], ends[1], WALL_HALF / PIXELS).restitution(0.45).friction(0.1)
}

/// Everything that never moves.
fn add_table(world: &mut PhysicsWorld) -> Vec<(ColliderHandle, Part)> {
    let mut parts = vec![];
    for wall in WALLS {
        for ends in wall.windows(2) {
            parts.push((world.insert_collider(bar(ends[0], ends[1]), None), Part::Wall));
        }
    }
    for (number, at) in BUMPERS.into_iter().enumerate() {
        let shape = ColliderBuilder::ball(BUMPER_RADIUS / PIXELS).translation(metres(at)).restitution(0.8);
        parts.push((world.insert_collider(shape, None), Part::Bumper(number)));
    }
    for (number, at) in TARGETS.into_iter().enumerate() {
        let half = metres(TARGET_HALF);
        let shape = ColliderBuilder::cuboid(half.x, half.y).translation(metres(at)).restitution(0.6);
        parts.push((world.insert_collider(shape, None), Part::Target(number)));
    }
    for (side, corners) in SLINGS.into_iter().enumerate() {
        let [a, b, c] = corners.map(metres);
        parts.push((
            world.insert_collider(ColliderBuilder::triangle(a, b, c).restitution(0.4), None),
            Part::Sling(side),
        ));
    }
    parts
}
