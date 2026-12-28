use super::*;
use crate::{
    blocks::Block,
    chunks::{Chunks, build},
    target::target,
    terrain::{height, noise},
    walker::Walker,
    world::{Spot, World, spot},
};
use kit::testing::*;

/// A floor of stone at height 0, and air above it.
fn flat_world() -> World {
    let mut world = World::empty();
    for z in 0..world::WIDE {
        for x in 0..world::WIDE {
            world.set(spot(x, 0, z), Block::Stone);
        }
    }
    world
}

/// The game in a flat world that is ready, with somebody in the middle who looks down at the ground ahead.
fn in_a_flat_world() -> Play {
    let mut play = Play::new(1);
    play.world = flat_world();
    while play.chunks.waiting() > 0 {
        play.chunks.work(&play.world);
    }
    play.ready = true;
    play.walker = Walker::at(place(40.5, 1, 40.5));
    play.walker.tilt = -45.0;
    play
}

/// The kit's tests can push the stick, but have no word for the shoulder buttons.
fn pull(left: u8, right: u8) {
    kit::sys::console(|console| {
        console.pads[0].l = left;
        console.pads[0].r = right;
    });
}

fn faces(world: &World) -> u32 {
    build(world, spot(0, 0, 0)).1
}

it!("starts on the title, and makes a world a little at a time", {
    start(Title);
    see("BLOCK WORLD");
    dont_see("Go on in your world");

    press(A);
    see("Making the world");
    expect(the::<Play>().ready).to_be(false);

    wait(world::WIDE as u32 * 2 + chunks::COUNT as u32);
    expect(the::<Play>().ready).to_be(true);
    hear(READY);
    expect(the::<Play>().walker.foot.y).to_be_above(3);
});

it!("makes noise that is smooth and stays between 0 and 1", {
    for i in 0..500 {
        let x = i as f32 * 0.05 - 10.0;
        let here = noise(x, 3.3, 42);
        expect((0.0..=1.0).contains(&here)).to_be(true);
        expect((here - noise(x + 0.05, 3.3, 42)).abs()).to_be_below(0.1);
    }
});

it!("makes the same hills from the same number, and others from another", {
    let hills = |seed| (0..60).map(|x| height(x, 20, seed)).collect::<Vec<_>>();
    expect(hills(5)).to_be(hills(5));
    expect(hills(5)).not().to_be(hills(6));
});

it!("only builds faces that can be seen", {
    let mut world = World::empty();
    world.set(spot(5, 5, 5), Block::Stone);
    expect(faces(&world)).to_be(6);

    world.set(spot(6, 5, 5), Block::Stone);
    expect(faces(&world)).to_be(10);
});

it!("leaves out the bottom and the sides of the world", {
    expect(faces(&flat_world())).to_be(16 * 16);
});

it!("makes only the chunk again that changed", {
    let world = flat_world();
    let mut chunks = Chunks::new();
    while chunks.waiting() > 0 {
        chunks.work(&world);
    }
    chunks.changed(spot(8, 8, 8), true);
    expect(chunks.waiting()).to_be(1);

    chunks.work(&world);
    chunks.changed(spot(15, 8, 8), true); // at the border, so the chunk next door shows it too
    expect(chunks.waiting()).to_be(2);
});

it!("finds the block that somebody looks at, and the spot in front of it", {
    let world = flat_world();
    let found = target(&world, place(5.5, 2.5, 5.5), place(0, -1, 0)).unwrap();
    expect(found.block).to_be(spot(5, 0, 5));
    expect(found.before).to_be(spot(5, 1, 5));

    expect(target(&world, place(5.5, 2.5, 5.5), place(0, 1, 0))).to_be(None);
    expect(target(&world, place(5.5, 9.5, 5.5), place(0, -1, 0))).to_be(None);
});

it!("counts spots below zero the right way", {
    expect(Spot::of(place(-0.5, 0.5, 1.5))).to_be(spot(-1, 0, 1));
});

it!("falls onto the ground and stays there", {
    let world = flat_world();
    let mut walker = Walker::at(place(5.5, 4, 5.5));
    for _ in 0..120 {
        walker.update(&world);
    }
    expect(walker.on_ground).to_be(true);
    expect(walker.foot.y).to_be(1.0);
});

it!("jumps onto one block, but not onto two", {
    for (wall, reached) in [(1, 2.0), (2, 1.0)] {
        let mut play = in_a_flat_world();
        for x in 30..50 {
            for z in 30..38 {
                for y in 1..=wall {
                    play.world.set(spot(x, y, z), Block::Dirt);
                }
            }
        }
        start(play);
        push_stick(0, -1);
        hold(A);
        wait(90);
        release(A);
        wait(40);
        expect(the::<Play>().walker.foot.y).to_be(reached);
    }
});

it!("cannot leave the world", {
    let mut play = in_a_flat_world();
    play.walker.foot = place(1.5, 1, 1.5);
    start(play);
    push_stick(-1, -1);
    wait(120);
    expect(the::<Play>().walker.foot.x).to_be_above(0);
    expect(the::<Play>().walker.foot.y).to_be(1.0);
});

it!("digs with R and puts a block with L", {
    start(in_a_flat_world());
    wait(2);
    let found = the::<Play>().target.unwrap();

    pull(255, 0);
    wait(2);
    expect(the::<Play>().world.get(found.before)).to_be(Some(Block::Grass));
    hear(PUT);

    pull(0, 0);
    wait(2);
    pull(0, 255);
    wait(2);
    expect(the::<Play>().world.get(found.before)).to_be(Some(Block::Air));
    hear(DIG);
});

it!("puts no block into the one who walks", {
    let mut play = in_a_flat_world();
    play.walker.tilt = -85.0;
    start(play);
    pull(255, 0);
    wait(30);
    expect(the::<Play>().world.changes.len()).to_be(0);
});

it!("chooses a block with the D-pad, round and round", {
    start(in_a_flat_world());
    press(LEFT);
    expect(the::<Play>().chosen).to_be(7);
    press(RIGHT);
    press(RIGHT);
    expect(the::<Play>().chosen).to_be(1);
});

it!("keeps the changes for the next time", {
    start(in_a_flat_world());
    wait(2);
    let dug = the::<Play>().target.unwrap().block;
    pull(0, 255);
    wait(2);
    pull(0, 0);
    press(START);
    see("Paused");
    wait(5);

    restart(Title);
    see("Go on in your world");
    press(A);
    wait(world::WIDE as u32 * 2 + chunks::COUNT as u32);
    expect(the::<Play>().world.get(dug)).to_be(Some(Block::Air));
    expect(the::<Play>().world.changes.len()).to_be(1);
});

it!("says when nothing can be kept", {
    start(in_a_flat_world());
    with_card(Card::Missing);
    press(START);
    wait(5);
    see("No memory card");
});
