//! The console on the table: what is in it, what moves, and where every part is now.
use crate::{
    BEND_AT, GROUPS, PARTS, SCHEMES, STEP,
    behaviour::controls::Controls,
    parts::*,
    sound::{Effect, Signals},
};
use porpoise::{bend::Bend, math::Matrix, model::Colours, prelude::*};

const LID_OPENS: f32 = 50.2; // degrees
const DAMPER_GEAR: f32 = 24.0 / 4.2;
const BUTTON_TRAVEL: f32 = 1.3;
const DISC_FROM: f32 = 130.0; // how high above its place a disc begins
const CABLE_OUT: f32 = 190.0;
const CARD_OUT: f32 = 60.0;

/// What moves on a controller: ten buttons in the order of `HAND_PARTS`, then the control pad and both sticks.
const HAND_PARTS: [&str; 11] = ["a", "b", "x", "y", "start", "z", "trigger-l", "trigger-r", "dpad", "stick", "c-stick"];
const TRIGGERS: usize = 6;
const LEANING: usize = 8;
const LEANS: [f32; 3] = [5.157, 17.189, 12.605]; // degrees

pub struct Machine {
    /// Which of the four consoles, and what is plugged in.
    pub config: u32,
    /// What should be plugged in. `config` follows once it has moved.
    pub wanted: u32,
    pub scheme: usize,
    pub power: bool,
    pub apart: f32,
    pub lid: Lid,
    pub disc: bool,
    /// 0 is up in the air, and 1 in its place.
    pub disc_in: f32,
    /// How far each plug is in.
    pub plugged: [f32; PLUGS],
    /// How far down the buttons for the lid and the power are.
    pub pushed: [f32; 2],
    /// The lights go out for a moment when it starts again.
    pub blink: f32,
    /// What the controllers in the picture do, which copy yours.
    pub hands: [f32; 14],
    fan: f32,
    disc_turn: f32,
    pub known: Known,
    /// The parts of this console, group by group.
    pub order: Vec<usize>,
    moves: Vec<Move>,
    places: Vec<Matrix>,
    bends: Vec<(usize, [Bend; 2])>,
}

#[derive(Default)]
pub struct Lid {
    pub open: bool,
    /// How far open it is now.
    pub at: f32,
    was_open: bool,
    time: f32,
}

/// How far a part has moved by itself.
#[derive(Clone, Copy, Default)]
struct Move {
    shift: Place,
    spin: Place,
}

/// Parts that do something. Not every console has all of them.
#[derive(Default)]
pub struct Known {
    pub lid: Option<usize>,
    damper: Option<usize>,
    pub jewel: Option<usize>,
    pub open: Option<usize>,
    pub power: Option<usize>,
    pub reset: Option<usize>,
    pub disc: Option<usize>,
    pub spindle: Option<usize>,
    pub fan: Option<usize>,
    pub plugs: [Option<usize>; PLUGS],
    pub doors: [Option<usize>; 2],
    pub controllers: [Option<usize>; 2],
    pub cable: Option<usize>,
    pub hands: [[Option<usize>; HAND_PARTS.len()]; 2],
}

impl Known {
    fn find(config: u32) -> Known {
        let find = |id: &str| find(id, config);
        Known {
            lid: find("disc-lid"),
            damper: find("lid-damper"),
            jewel: find("jewel"),
            open: find("button-open"),
            power: find("button-power"),
            reset: find("button-reset"),
            disc: find("disc"),
            spindle: find("spindle"),
            fan: find("fan-rotor"),
            plugs: ["controller-plug", "wavebird-receiver", "memory-card-a", "memory-card-b"].map(find),
            doors: ["door-slot-a", "door-slot-b"].map(find),
            controllers: ["controller", "wavebird"].map(find),
            cable: find("controller-cable"),
            hands: ["controller", "wavebird"].map(|which| HAND_PARTS.map(|part| find(&format!("{which}-{part}")))),
        }
    }
}

impl Default for Machine {
    fn default() -> Machine {
        let bend = |(number, part): (usize, &'static Part)| Some((number, part.shape.bends?.map(Bend::new)));
        let mut machine = Machine {
            config: 0,
            wanted: 0,
            scheme: 0,
            power: false,
            apart: 0.0,
            lid: Lid::default(),
            disc: false,
            disc_in: 0.0,
            plugged: [0.0; PLUGS],
            pushed: [0.0; 2],
            blink: 0.0,
            hands: [0.0; 14],
            fan: 0.0,
            disc_turn: 0.0,
            known: Known::default(),
            order: Vec::new(),
            moves: vec![Move::default(); PARTS.len()],
            places: Vec::with_capacity(PARTS.len()),
            bends: PARTS.iter().enumerate().filter_map(bend).collect(),
        };
        machine.configure(0);
        machine.pose();
        machine
    }
}

impl Machine {
    pub fn configure(&mut self, config: u32) {
        self.config = config;
        self.known = Known::find(config);
        let in_group = |group| (0..PARTS.len()).filter(move |part| PARTS[*part].group == group);
        self.order = (0..GROUPS.len()).flat_map(in_group).filter(|part| PARTS[*part].belongs_in(config)).collect();
    }

    /// Whether it is on the table at all. A disc comes and goes.
    pub fn has(&self, part: usize) -> bool {
        let gone = self.known.disc == Some(part) && !self.disc && self.disc_in == 0.0;
        PARTS[part].belongs_in(self.config) && !gone
    }

    /// The same part in this console, which can be another one in the list.
    pub fn counterpart(&self, part: usize) -> Option<usize> {
        if PARTS[part].belongs_in(self.config) { Some(part) } else { find(PARTS[part].id, self.config) }
    }

    pub fn place(&self, part: usize) -> &Matrix {
        &self.places[part]
    }

    pub fn middle(&self, part: usize) -> Place {
        self.places[part].apply(PARTS[part].middle())
    }

    pub fn colours(&self) -> Colours {
        let scheme = &SCHEMES[self.scheme];
        if self.power && self.blink == 0.0 { scheme.lit } else { scheme.dark }
    }

    pub fn body(&self, part: usize, detail: usize) -> Option<Model> {
        if PARTS[part].shape.bends.is_none() {
            return PARTS[part].shape.body[detail].copied();
        }
        let (_, [near, far]) = self.bends.iter().find(|(number, _)| *number == part)?;
        Some(if matches!(detail, NEAR | CLOSE) { near.model() } else { far.model() })
    }

    pub fn case(&self, part: usize, detail: usize) -> Option<Model> {
        PARTS[part].shape.case[detail].copied()
    }

    /// The ball around a part and everything on it.
    pub fn ball_around(&self, whole: usize) -> (Place, f32) {
        let (mut low, mut high) = (place(1e9, 1e9, 1e9), place(-1e9, -1e9, -1e9));
        for part in (0..PARTS.len()).filter(|part| self.has(*part) && is_on(*part, whole)) {
            let (middle, half) = (self.middle(part), PARTS[part].half());
            let reach = |row: [f32; 4]| row[0].abs() * half.x + row[1].abs() * half.y + row[2].abs() * half.z;
            let [x, y, z] = self.places[part].0.map(reach);
            let (from, to) = (middle - place(x, y, z), middle + place(x, y, z));
            low = place(low.x.min(from.x), low.y.min(from.y), low.z.min(from.z));
            high = place(high.x.max(to.x), high.y.max(to.y), high.z.max(to.z));
        }
        ((low + high) * 0.5, (high - low).length() / 2.0)
    }

    pub fn swing_lid(&mut self, signals: &mut Signals) {
        self.lid.was_open = self.lid.at > 0.5;
        self.lid.open = !self.lid.was_open;
        self.lid.time = 0.0;
        self.pushed[0] = self.lid.open as u8 as f32;
        if self.lid.open {
            signals.play(Effect::LidOpen);
        }
    }

    pub fn switch_power(&mut self, signals: &mut Signals) {
        self.power = !self.power;
        signals.play(if self.power { Effect::PowerOn } else { Effect::PowerOff });
    }

    pub fn is_wanted(&self, plug: usize) -> bool {
        self.wanted & FIRST_PLUG << plug != 0
    }

    pub fn plug(&mut self, plug: usize, signals: &mut Signals) {
        self.wanted ^= FIRST_PLUG << plug;
        signals.play(if self.is_wanted(plug) { Effect::Lift } else { Effect::DiscOut });
    }

    /// Moves everything that moves by itself. For a still picture, things go to their places at once.
    pub fn update(&mut self, controls: &Controls, still: bool, signals: &mut Signals) {
        self.move_lid(signals);
        self.move_disc(still, signals);
        self.move_buttons();
        self.move_plugs(still, signals);
        self.move_hands(controls);
        self.pose();
    }

    fn part(&mut self, part: Option<usize>) -> Option<&mut Move> {
        part.map(|part| &mut self.moves[part])
    }
    fn shift(&mut self, part: Option<usize>, x: f32, y: f32, z: f32) {
        if let Some(part) = self.part(part) {
            part.shift = place(x, y, z);
        }
    }
    fn spin(&mut self, part: Option<usize>, x: f32, y: f32, z: f32) {
        if let Some(part) = self.part(part) {
            part.spin = place(x, y, z);
        }
    }

    fn move_lid(&mut self, signals: &mut Signals) {
        let lid = &mut self.lid;
        let goal = lid.open as u8 as f32;
        if lid.at != goal {
            lid.time += STEP / if lid.open { 1.9 } else { 1.3 };
            lid.at = lid_curve(lid.was_open, lid.time);
            if lid.time >= 1.0 {
                lid.at = goal;
                if !lid.open {
                    signals.shake = 3;
                    signals.play(Effect::LidShut);
                }
            }
        }
        let turn = lid.at * LID_OPENS;
        self.spin(self.known.lid, -turn, 0.0, 0.0);
        self.spin(self.known.damper, turn * DAMPER_GEAR, 0.0, 0.0);
    }

    fn move_disc(&mut self, still: bool, signals: &mut Signals) {
        let was = self.disc_in;
        self.disc_in = was.towards(self.disc as u8, STEP * 1.4);
        if was < 1.0 && self.disc_in == 1.0 {
            signals.play(Effect::DiscIn);
        }
        if self.power && !still {
            self.fan = (self.fan + STEP * 802.14) % 360.0;
            if self.disc_in == 1.0 {
                self.disc_turn = (self.disc_turn - STEP * 1145.92) % 360.0;
            }
        }
        self.shift(self.known.disc, 0.0, DISC_FROM * glide(1.0 - self.disc_in), 0.0);
        self.spin(self.known.disc, 0.0, self.disc_turn, 0.0);
        self.spin(self.known.fan, self.fan, 0.0, 0.0);
    }

    fn move_buttons(&mut self) {
        self.blink = self.blink.towards(0, STEP);
        self.pushed = self.pushed.map(|pushed| pushed.towards(0, STEP * 5.0));
        let [open, power] = self.pushed.map(|pushed| -BUTTON_TRAVEL * (180.0 * pushed).sine());
        self.shift(self.known.open, 0.0, open, 0.0);
        self.shift(self.known.power, 0.0, power, 0.0);
        self.shift(self.known.reset, 0.0, if self.blink > 0.1 { -BUTTON_TRAVEL } else { 0.0 }, 0.0);
    }

    /// What plugs in slides in and out. It stays a part of the console until it is all the way out.
    fn move_plugs(&mut self, still: bool, signals: &mut Signals) {
        for plug in 0..PLUGS {
            let bit = FIRST_PLUG << plug;
            let wanted = self.is_wanted(plug);
            if wanted && self.config & bit == 0 {
                self.configure(self.config | bit);
            }
            let was = self.plugged[plug];
            self.plugged[plug] = if still { wanted as u8 as f32 } else { was.towards(wanted as u8, STEP * 1.5) };
            if was < 1.0 && self.plugged[plug] == 1.0 && !still {
                signals.play(Effect::DiscIn);
                signals.shake = 2;
            }
            if !wanted && self.plugged[plug] == 0.0 && self.config & bit != 0 {
                self.configure(self.config & !bit);
            }

            let away = 1.0 - glide(self.plugged[plug]);
            self.shift(self.known.plugs[plug], 0.0, 0.0, if plug == 0 { CABLE_OUT } else { CARD_OUT } * away);
            if let Some(controller) = self.known.controllers.get(plug) {
                self.shift(*controller, 0.0, 0.0, CABLE_OUT * away);
            }
            if plug == 0 {
                self.shift(self.known.cable, 0.0, 0.0, CABLE_OUT * away);
            }
            if plug >= FIRST_CARD {
                // A card holds its door open until it is nearly out.
                let far = CARD_OUT * away + 44.0 * self.apart;
                let open = if self.config & bit != 0 { ((26.0 - far) / 9.0).clamp(0.0, 1.0) } else { 0.0 };
                self.spin(self.known.doors[plug - FIRST_CARD], open * 90.0, 0.0, 0.0);
            }
        }
    }

    /// The controllers in the picture do what yours does.
    fn move_hands(&mut self, controls: &Controls) {
        for (hand, goal) in self.hands.iter_mut().zip(controls.for_hands()) {
            *hand = hand.follow(goal, 28.0);
            if (*hand - goal).abs() < 0.01 {
                *hand = goal;
            }
        }
        let hands = self.hands;
        for which in 0..2 {
            if self.known.controllers[which].is_none() {
                continue;
            }
            let parts = self.known.hands[which];
            for button in 0..TRIGGERS {
                self.shift(parts[button], 0.0, -1.6 * hands[button], 0.0);
            }
            for trigger in TRIGGERS..LEANING {
                self.shift(parts[trigger], 0.0, 0.0, 4.5 * hands[trigger]);
            }
            for (i, lean) in LEANS.into_iter().enumerate() {
                let (across, up) = (hands[LEANING + 2 * i], hands[LEANING + 2 * i + 1]);
                self.spin(parts[LEANING + i], -lean * up, 0.0, -lean * across);
            }
        }
    }

    /// Works out where every part is. Parents come before their children in the list, so one pass is enough.
    fn pose(&mut self) {
        self.places.clear();
        for (part, moved) in PARTS.iter().zip(&self.moves) {
            let at = place_of(part.home).mix(place_of(part.apart), self.apart) + moved.shift;
            let mut own = Matrix::from_quaternion(part.turn, at);
            if moved.spin != place(0, 0, 0) {
                own = own.after(&Matrix::turned(moved.spin.x, moved.spin.y, moved.spin.z, place(0, 0, 0)));
            }
            let whole = part.parent.map_or(own, |parent| self.places[parent].after(&own));
            self.places.push(whole);
        }
        let pose = pose_of_cables(self.apart);
        for (_, bends) in &mut self.bends {
            bends.iter_mut().for_each(|bend| bend.pose(pose));
        }
    }
}

/// The file says how far apart the console is for each shape of a cable.
fn pose_of_cables(apart: f32) -> f32 {
    let before = BEND_AT[1..BEND_AT.len() - 1].iter().filter(|at| apart > **at).count();
    before as f32 + (apart - BEND_AT[before]) / (BEND_AT[before + 1] - BEND_AT[before])
}

/// How far open the lid is, `time` (0 to 1) into its swing. A spring lifts it while grease slows it; a hand pushes it shut until the latch clicks.
pub fn lid_curve(was_open: bool, time: f32) -> f32 {
    if time >= 1.0 {
        return !was_open as u8 as f32;
    }
    if !was_open {
        const SPRING: f32 = 6.2;
        let left = |u: f32| (1.0 + SPRING * u) * (-SPRING * u).growth();
        return (1.0 - left(((time - 0.07) / 0.93).max(0.0))) / (1.0 - left(1.0));
    }
    if time < 0.84 {
        return 1.0 - 0.955 * glide(time / 0.84);
    }
    let latch = (time - 0.84) / 0.16;
    if latch < 0.55 {
        return 0.045 - 0.007 * latch / 0.55;
    }
    let click = (latch - 0.55) / 0.45;
    0.038 * (1.0 - click * click)
}
