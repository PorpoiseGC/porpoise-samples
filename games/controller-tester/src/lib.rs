//! Controller tester: shows what all four controllers do, and remembers what already worked.
use porpoise::{
    input::{hide_controller_message, player, rumble_player},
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

#[derive(Default)]
struct Tester {
    /// What worked so far, for each controller.
    seen: [Seen; PLAYERS],
}

impl Scene for Tester {
    fn enter(&mut self) {
        accent(ORANGE);
        hide_controller_message();
    }

    fn update(&mut self) {
        for number in 1..=PLAYERS {
            self.test(number);
        }
    }

    fn draw(&self) {
        center!(26, "Controller tester");
        text_color(GRAY);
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

        if pad.just_pressed(A) {
            play(CLICK);
        }
        if pad.held(A) {
            rumble_player(number, 1.0, 2);
        }
    }
}

fn advice() -> &'static str {
    if (1..=PLAYERS).any(|number| player(number).connected()) {
        "Try everything.  A shakes.  B and START begin again."
    } else {
        "Plug a controller into any port"
    }
}
