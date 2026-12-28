//! Controller tester: shows what all four controllers do, and remembers what already worked.
use kit::{
    input::{controller_trouble_is_mine, player, rumble_player},
    prelude::*,
};

mod panel;
mod seen;
#[cfg(test)]
mod tests;

use seen::Seen;

assets!();
scenes!(Tester);

const PLAYERS: usize = 4;
const FIRST_LOOK: u32 = 30; // updates until the kit is sure which controllers are there

#[derive(Default)]
struct Tester {
    /// What worked so far, for each controller.
    seen: [Seen; PLAYERS],
}

impl Scene for Tester {
    fn enter(&mut self) {
        controller_trouble_is_mine();
    }

    fn update(&mut self) {
        for number in 1..=PLAYERS {
            self.test(number);
        }
    }

    fn draw(&self) {
        center!(26, "Controller tester");
        ink(GREY);
        center!(424, "{}", advice());
        panel::draw_all(&self.seen);
    }
}

impl Tester {
    /// Looks at one controller, counted from 1.
    fn test(&mut self, number: usize) {
        let pad = player(number);
        let seen = &mut self.seen[number - 1];
        let starts_over = pad.held(B) && pad.held(START);
        if !pad.connected() || starts_over {
            *seen = Seen::default();
            return;
        }

        let was_complete = seen.is_complete();
        seen.look_at(pad);
        if seen.is_complete() && !was_complete {
            play(COMPLETE);
        }

        if pad.pressed(A) {
            play(CLICK);
        }
        if pad.held(A) {
            rumble_player(number, 1.0, 2);
        }
    }
}

/// Whether a controller is there. In the first half second the kit still says yes for every port.
fn is_there(number: usize) -> bool {
    time() > FIRST_LOOK && player(number).connected()
}

fn advice() -> &'static str {
    if (1..=PLAYERS).any(is_there) {
        "Try everything.  A shakes.  B and START begin again."
    } else {
        "Plug a controller into any port"
    }
}
