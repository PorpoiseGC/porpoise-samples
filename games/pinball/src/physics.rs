//! The balls and what they bounce off, moved by rapier2d. Nothing else in the game knows about rapier.
use crate::{
    bridge::{Ride, Rolls},
    table::*,
};
use porpoise::prelude::*;
use rapier2d::prelude::{
    ColliderBuilder, ColliderHandle, PhysicsWorld, RigidBodyBuilder, RigidBodyHandle, Rotation, Vector,
};

const PIXELS: f32 = 100.0; // in one metre: rapier expects things to be about as large as people and boxes
const UPDATES: f32 = 60.0; // in a second
const PULL: f32 = 6.2; // the table is tilted, so less than the 9.8 of a real fall
pub const STEPS: usize = 2; // in one update, so that a fast flipper does not jump over the ball
const FLIP: f32 = 10.0; // degrees in one step
const FASTEST: f32 = 13.0; // metres in a second
const BUMPER_KICK: f32 = 4.6;
const SLING_KICK: f32 = 4.2;
const SAVING_KICK: f32 = 9.0;
const HARBOUR_KICK: Point = Point { x: 1.6, y: 2.4 };
const STAYS_IN_HARBOUR: u32 = 70; // updates
const REACH: f32 = 11.0; // how near the ball must come to a letter, the spinner or the harbour
const MOUTH: f32 = 17.0; // the same for the bridge, which is as wide as its walls
const ONTO_BRIDGE: f32 = 2.0; // dots in an update; slower balls just pass

pub struct Physics {
    table: Table,
    world: PhysicsWorld,
    pub balls: Vec<Ball>,
    gate: ColliderHandle,
    flippers: Vec<RigidBodyHandle>,
    /// Degrees up from where they rest, for left and right.
    lift: [f32; 2],
    parts: Vec<(ColliderHandle, Part)>,
}

pub struct Ball {
    body: RigidBodyHandle,
    shape: ColliderHandle,
    pub at: Point,
    /// Dots in one update.
    pub speed: Point,
    state: State,
    /// What it is over right now, so that this counts once.
    over: Option<Part>,
}

enum State {
    Rolls,
    OnBridge(Ride),
    /// For so many more updates.
    InHarbour(u32),
}

impl Ball {
    /// Balls on the bridge are drawn above everything else.
    pub fn is_on_bridge(&self) -> bool {
        matches!(self.state, State::OnBridge(_))
    }
}

impl Physics {
    /// The table with a ball that waits in the lane.
    pub fn new(table: Table) -> Physics {
        let mut world = PhysicsWorld::new();
        world.gravity = Vector::new(0.0, PULL);
        world.integration_parameters.dt = 1.0 / (UPDATES * STEPS as f32);
        let mut parts = add_table(&mut world, &table);
        let gate = world.insert_collider(bar(table.gate[0], table.gate[1]).enabled(false), None);
        let flippers = table.flippers.iter().map(|pivot| add_flipper(&mut world, *pivot, &mut parts)).collect();
        let mut physics = Physics { table, world, balls: vec![], gate, flippers, lift: [0.0; 2], parts };
        for side in 0..2 {
            let rotation = Rotation::new(physics.angle(side) * RADIANS);
            physics.world.bodies[physics.flippers[side]].set_rotation(rotation, true);
        }
        physics.new_ball();
        physics
    }

    /// Puts one more ball in the lane.
    pub fn new_ball(&mut self) {
        let at = self.table.ball;
        let body = RigidBodyBuilder::dynamic().translation(metres(at)).ccd_enabled(true).can_sleep(false);
        let shape = ColliderBuilder::ball(BALL_RADIUS / PIXELS).restitution(0.4).friction(0.1);
        let (body, shape) = self.world.insert(body, shape);
        self.balls.push(Ball { body, shape, at, speed: Point::default(), state: State::Rolls, over: None });
    }

    /// Takes lost balls off the table, and says how many there were.
    pub fn take_lost_balls(&mut self) -> usize {
        let before = self.balls.len();
        let world = &mut self.world;
        self.balls.retain(|ball| {
            let stays = ball.at.y < DRAIN;
            if !stays {
                world.remove_body(ball.body);
            }
            stays
        });
        before - self.balls.len()
    }

    /// The angle of a flipper in degrees, clockwise from the right.
    pub fn angle(&self, side: usize) -> f32 {
        let left = FLIPPER_REST - self.lift[side];
        if side == 0 { left } else { 180.0 - left }
    }

    /// Whether a ball lies still in the lane.
    pub fn waits(&self) -> bool {
        self.balls.iter().any(|ball| self.waits_there(ball))
    }

    fn waits_there(&self, ball: &Ball) -> bool {
        ball.at.near(self.table.ball, 14) && ball.speed.length() < 0.3
    }

    /// Shoots the ball that waits. `speed` is in metres a second.
    pub fn launch(&mut self, speed: f32) {
        if let Some(number) = self.balls.iter().position(|ball| self.waits_there(ball)) {
            self.give_speed(number, point(0, -speed));
        }
    }

    /// Pushes the whole table, which every ball feels.
    pub fn nudge(&mut self, push: Point) {
        for number in 0..self.balls.len() {
            let speed = self.balls[number].speed * (UPDATES / PIXELS);
            self.give_speed(number, speed + push);
        }
    }

    /// Throws a ball back up that rolls to the drain at the side.
    pub fn save_at_side(&mut self) {
        if let Some(number) = self.balls.iter().position(|ball| matches!(ball.over, Some(Part::Outside(_)))) {
            self.give_speed(number, point(0, -SAVING_KICK));
        }
    }

    #[cfg(test)]
    pub fn put_ball(&mut self, at: Point) {
        self.world.bodies[self.balls[0].body].set_translation(metres(at), true);
        self.balls[0].at = at;
        self.give_speed(0, Point::default());
    }

    /// In metres a second.
    pub fn give_speed(&mut self, number: usize, speed: Point) {
        self.world.bodies[self.balls[number].body].set_linvel(Vector::new(speed.x, speed.y), true);
    }

    /// One update of the game. Calls `touch` for each part that a ball touches, with the place of the ball.
    pub fn update(&mut self, lifted: [bool; 2], mut touch: impl FnMut(Part, Point)) {
        for _ in 0..STEPS {
            self.move_flippers(lifted);
            self.world.step();
            for number in 0..self.balls.len() {
                self.look_where_it_is(number);
                self.find_touches(number, &mut touch);
            }
        }
        for number in 0..self.balls.len() {
            self.find_places(number, &mut touch);
            self.move_by_hand(number, &mut touch);
        }
        let lane = self.table.lane();
        let is_open = self.balls.iter().any(|ball| ball.at.x > lane - BALL_RADIUS);
        self.world.colliders[self.gate].set_enabled(!is_open);
    }

    fn move_flippers(&mut self, lifted: [bool; 2]) {
        for (side, up) in lifted.into_iter().enumerate() {
            let goal = if up { FLIPPER_REST * 2.0 } else { 0.0 };
            self.lift[side] = self.lift[side].towards(goal, FLIP);
            let rotation = Rotation::new(self.angle(side) * RADIANS);
            self.world.bodies[self.flippers[side]].set_next_kinematic_rotation(rotation);
        }
    }

    /// Copies place and speed out of rapier, and holds back a ball that is too fast.
    fn look_where_it_is(&mut self, number: usize) {
        let ball = &mut self.balls[number];
        if !matches!(ball.state, State::Rolls) {
            return;
        }
        let body = &mut self.world.bodies[ball.body];
        let speed = body.linvel();
        let length = point(speed.x, speed.y).length();
        if length > FASTEST {
            body.set_linvel(speed * (FASTEST / length), true);
        }
        let (at, speed) = (body.translation(), body.linvel());
        ball.at = point(at.x, at.y) * PIXELS;
        ball.speed = point(speed.x, speed.y) * (PIXELS / UPDATES);
    }

    fn find_touches(&mut self, number: usize, touch: &mut impl FnMut(Part, Point)) {
        let ball = &self.balls[number];
        let mut kick = None;
        for pair in self.world.contact_pairs_with(ball.shape).filter(|pair| pair.has_any_active_contact()) {
            let other = if pair.collider1 == ball.shape { pair.collider2 } else { pair.collider1 };
            let Some((_, part)) = self.parts.iter().find(|(shape, _)| *shape == other) else { continue };
            touch(*part, ball.at);
            kick = kick.or(self.kick(*part, ball.at));
        }
        if let Some(speed) = kick {
            self.give_speed(number, speed);
        }
    }

    /// The speed that bumpers and slings give to the ball: straight away from them.
    fn kick(&self, part: Part, ball: Point) -> Option<Point> {
        match part {
            Part::Bumper(number) => Some((ball - self.table.bumpers[number]).direction() * BUMPER_KICK),
            Part::Sling(side) => {
                let [top, bottom, _] = self.table.slings[side][..] else { return None };
                let along = (bottom - top).direction();
                let away = if side == 0 { point(along.y, -along.x) } else { point(-along.y, along.x) };
                ((ball - top).dot(away) > 0.0).then(|| away * SLING_KICK)
            }
            _ => None,
        }
    }

    /// Places that a ball rolls over and does not bounce off.
    fn find_places(&mut self, number: usize, touch: &mut impl FnMut(Part, Point)) {
        let ball = &self.balls[number];
        if !matches!(ball.state, State::Rolls) {
            return;
        }
        let over = self.place_under(ball);
        let is_new = over != ball.over;
        let (at, speed) = (ball.at, ball.speed.length());
        self.balls[number].over = over;
        let Some(place) = over.filter(|_| is_new) else { return };
        match place {
            Part::Bridge if speed > ONTO_BRIDGE && self.goes_up_bridge(number) => {
                self.lift_off(number, State::OnBridge(Ride::new(speed)));
            }
            Part::Bridge => {}
            Part::Harbour => {
                self.lift_off(number, State::InHarbour(STAYS_IN_HARBOUR));
                touch(place, at);
            }
            _ => touch(place, at),
        }
    }

    fn place_under(&self, ball: &Ball) -> Option<Part> {
        let table = &self.table;
        let near = |place: Point| ball.at.near(place, REACH);
        if let Some(number) = table.letters.iter().position(|letter| near(*letter)) {
            return Some(Part::Letter(number));
        }
        let (left, right) = (table.flippers[0], table.flippers[1]);
        if ball.at.y > left.y && ball.at.x < left.x - FLIPPER_LONG {
            return Some(Part::Outside(0));
        }
        if ball.at.y > right.y && ball.at.x > right.x + FLIPPER_LONG && ball.at.x < table.lane() {
            return Some(Part::Outside(1));
        }
        if ball.at.near(table.bridge[0], MOUTH) {
            return Some(Part::Bridge);
        }
        [(table.spinner, Part::Spinner), (table.harbour, Part::Harbour)]
            .into_iter()
            .find_map(|(place, part)| near(place).then_some(part))
    }

    fn goes_up_bridge(&self, number: usize) -> bool {
        let way = self.table.bridge[1] - self.table.bridge[0];
        self.balls[number].speed.dot(way) > 0.0
    }

    /// From here on the ball touches nothing, until `put_down`.
    fn lift_off(&mut self, number: usize, state: State) {
        self.balls[number].state = state;
        self.world.bodies[self.balls[number].body].set_enabled(false);
    }

    fn put_down(&mut self, number: usize, speed: Point) {
        let ball = &mut self.balls[number];
        ball.state = State::Rolls;
        let body = &mut self.world.bodies[ball.body];
        body.set_enabled(true);
        body.set_translation(metres(ball.at), true);
        self.give_speed(number, speed);
    }

    fn move_by_hand(&mut self, number: usize, touch: &mut impl FnMut(Part, Point)) {
        let ball = &mut self.balls[number];
        match &mut ball.state {
            State::Rolls => {}
            State::InHarbour(0) => self.put_down(number, HARBOUR_KICK),
            State::InHarbour(left) => {
                *left -= 1;
                ball.at = self.table.harbour;
            }
            State::OnBridge(ride) => {
                let rolls = ride.update(&self.table.bridge);
                ball.at = ride.place(&self.table.bridge);
                match rolls {
                    Rolls::On => {}
                    Rolls::Back(speed) => self.put_down(number, speed * (UPDATES / PIXELS)),
                    Rolls::Across(speed) => {
                        touch(Part::Bridge, ball.at);
                        self.put_down(number, speed * (UPDATES / PIXELS));
                    }
                }
            }
        }
    }
}

const RADIANS: f32 = core::f32::consts::PI / 180.0;

fn metres(at: Point) -> Vector {
    Vector::new(at.x / PIXELS, at.y / PIXELS)
}

/// A wall with round ends.
fn bar(from: Point, to: Point) -> ColliderBuilder {
    ColliderBuilder::capsule_from_endpoints(metres(from), metres(to), WALL_HALF / PIXELS)
        .restitution(0.45)
        .friction(0.1)
}

fn add_flipper(world: &mut PhysicsWorld, pivot: Point, parts: &mut Vec<(ColliderHandle, Part)>) -> RigidBodyHandle {
    let body = RigidBodyBuilder::kinematic_position_based().translation(metres(pivot));
    let tip = Vector::new(FLIPPER_LONG / PIXELS, 0.0);
    let shape = ColliderBuilder::capsule_from_endpoints(Vector::new(0.0, 0.0), tip, FLIPPER_HALF / PIXELS);
    let (body, shape) = world.insert(body, shape.restitution(0.3).friction(0.3));
    parts.push((shape, Part::Flipper));
    body
}

/// Everything that never moves.
fn add_table(world: &mut PhysicsWorld, table: &Table) -> Vec<(ColliderHandle, Part)> {
    let mut parts = vec![];
    let mut add = |shape: ColliderBuilder, part| parts.push((world.insert_collider(shape, None), part));
    for ends in table.walls.iter().flat_map(|wall| wall.windows(2)) {
        add(bar(ends[0], ends[1]), Part::Wall);
    }
    for (number, at) in table.bumpers.iter().enumerate() {
        let shape = ColliderBuilder::ball(BUMPER_RADIUS / PIXELS).translation(metres(*at));
        add(shape.restitution(0.8), Part::Bumper(number));
    }
    for (number, at) in table.buoys.iter().enumerate() {
        let half = metres(BUOY_HALF);
        let shape = ColliderBuilder::cuboid(half.x, half.y).translation(metres(*at));
        add(shape.restitution(0.6), Part::Buoy(number));
    }
    for (side, corners) in table.slings.iter().enumerate() {
        let shape = ColliderBuilder::triangle(metres(corners[0]), metres(corners[1]), metres(corners[2]));
        add(shape.restitution(0.4), Part::Sling(side));
    }
    parts
}
