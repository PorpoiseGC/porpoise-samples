//! What A does, which depends on the part that is chosen, and picking parts up.
use crate::{
    PARTS,
    explorer::*,
    parts::{FIRST_CARD, PLUGS},
    sound::Effect,
};
use porpoise::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Deed {
    Lid,
    Power,
    Reset,
    Disc,
    Plug(usize),
    PickUp,
}

impl Explorer {
    fn deed(&self) -> Option<Deed> {
        let known = &self.machine.known;
        let is = |part: Option<usize>| part == self.chosen;
        if self.chosen.is_none() {
            return Some(Deed::Lid);
        }
        if self.mode == Mode::InHand {
            return None; // a part in the hand is not connected to anything
        }
        let can_reach_spindle = !self.machine.disc && (self.machine.lid.open || self.machine.apart > 0.02);
        Some(if is(known.lid) || is(known.open) || is(known.jewel) {
            Deed::Lid
        } else if is(known.power) {
            Deed::Power
        } else if is(known.reset) && self.machine.power {
            Deed::Reset
        } else if is(known.disc) || is(known.spindle) && can_reach_spindle {
            Deed::Disc
        } else {
            self.chosen_plug().map_or(Deed::PickUp, Deed::Plug)
        })
    }

    /// The plug that the chosen part belongs to. The door of a slot stands for its card.
    fn chosen_plug(&self) -> Option<usize> {
        let known = &self.machine.known;
        let is_door = |plug: usize| plug >= FIRST_CARD && known.doors[plug - FIRST_CARD] == self.chosen;
        (0..PLUGS).find(|plug| self.chosen.is_some() && (known.plugs[*plug] == self.chosen || is_door(*plug)))
    }

    /// What A does now, in words.
    pub fn action(&self) -> Option<&'static str> {
        Some(match self.deed()? {
            Deed::Lid if self.machine.lid.open => "Close the lid",
            Deed::Lid => "Open the lid",
            Deed::Power if self.machine.power => "Turn off",
            Deed::Power => "Turn on",
            Deed::Reset => "Press reset",
            Deed::Disc if self.machine.disc => "Take the disc out",
            Deed::Disc => "Put a disc in",
            Deed::Plug(plug) if !self.machine.is_wanted(plug) => "Put a card in",
            Deed::Plug(plug) if plug < FIRST_CARD => "Unplug it",
            Deed::Plug(_) => "Take the card out",
            Deed::PickUp => "Pick it up",
        })
    }

    pub fn act(&mut self) {
        match self.deed() {
            Some(Deed::Lid) => self.machine.swing_lid(&mut self.signals),
            Some(Deed::Power) => {
                self.machine.switch_power(&mut self.signals);
                self.machine.pushed[1] = 1.0;
                self.signals.shake = 2;
            }
            Some(Deed::Reset) => {
                self.play(Effect::Reset);
                self.machine.blink = 0.3;
                self.signals.shake = 2;
            }
            Some(Deed::Disc) => self.flip_disc(),
            Some(Deed::Plug(plug)) => self.machine.plug(plug, &mut self.signals),
            Some(Deed::PickUp) => self.pick_up_or_drop(),
            None => {}
        }
    }

    pub fn flip_disc(&mut self) {
        self.machine.disc = !self.machine.disc;
        if self.machine.disc {
            if !self.machine.lid.open && self.machine.apart < 0.02 {
                self.machine.swing_lid(&mut self.signals);
            }
            return;
        }
        self.play(Effect::DiscOut);
        if self.chosen.is_some() && self.chosen == self.machine.known.disc {
            self.choose(self.machine.known.spindle);
        }
    }

    pub fn pick_up_or_drop(&mut self) {
        self.pan = place(0, 0, 0);
        if self.mode == Mode::InHand {
            self.mode = Mode::View;
            self.goal = self.goal_before;
            self.play(Effect::Drop);
        } else if self.chosen.is_some() {
            self.goal_before = self.goal;
            self.mode = Mode::InHand;
            self.zoom = 1.0;
            self.goal.pitch = self.goal.pitch.clamp(14.324, 68.755);
            self.play(Effect::Lift);
        }
    }

    /// The next part, or the one before it. When nothing is chosen it begins where it was.
    pub fn step_part(&mut self, way: i32) {
        let order = &self.machine.order;
        let find = |part: Option<usize>| order.iter().position(|other| Some(*other) == part);
        let mut at = match (find(self.chosen), find(self.last)) {
            (Some(at), _) => at,
            (None, Some(_)) => return self.choose(self.last),
            (None, None) if way > 0 => order.len() - 1,
            (None, None) => 0,
        };
        loop {
            at = next(at, way, order.len());
            if self.machine.has(order[at]) {
                return self.choose(Some(order[at]));
            }
        }
    }

    /// The first part of the next group.
    pub fn step_group(&mut self, way: i32) {
        let order = &self.machine.order;
        let Some(start) = order.iter().position(|part| Some(*part) == self.chosen) else {
            return self.step_part(way);
        };
        let group = |at: usize| PARTS[order[at]].group;
        let mut at = start;
        while group(at) == group(start) {
            at = next(at, way, order.len());
        }
        while at > 0 && group(at - 1) == group(at) {
            at -= 1;
        }
        while !self.machine.has(order[at]) {
            at = next(at, 1, order.len());
        }
        self.choose(Some(order[at]));
    }
}

fn next(at: usize, way: i32, count: usize) -> usize {
    (at as i32 + way).rem_euclid(count as i32) as usize
}
