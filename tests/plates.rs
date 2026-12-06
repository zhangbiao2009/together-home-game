mod common;

use common::*;
use together_home::sim::level::Tile;
use together_home::sim::physics::PLAYER_H;
use together_home::sim::player::PlayerInput;
use together_home::sim::world::{Event, World};

// Gate cells at col 6, rows 3-4 (x 96..112); wall above them to the ceiling.
// Plate at col 2. Floor top is y = 80.
const GATE_ROOM: &str = "\
################
#.....#........#
#.....#........#
#.....G........#
#1P2..G....KDD.#
################";

// Same room, players on the right; the mushroom walks left onto the plate.
const MUSHROOM_ROOM: &str = "\
################
#.....#........#
#.....#........#
#.....G........#
#.P.m.G..1.2KDD#
################";

// A trapdoor (cols 5-8, row 3) over a pit whose floor top is y = 112.
// The mushroom in the right pocket walks onto the plate after ~45 frames.
const TRAPDOOR: &str = "\
################
#K...........DD#
#..............#
#...#GGGG#.....#
#...#....#.....#
#...#....#.....#
#1.2#....#P.m..#
################";

const FLOOR: f32 = 80.0;

fn gate(w: &World, col: i32, row: i32) -> Tile {
    w.level.tile(col, row)
}

/// Steps `frames` times and counts how often `want` was emitted.
fn count(w: &mut World, frames: u32, inputs: [PlayerInput; 2], want: &Event) -> usize {
    let mut n = 0;
    for _ in 0..frames {
        w.step(inputs);
        n += w.events.iter().filter(|e| *e == want).count();
    }
    n
}

fn assert_nobody_in_walls(w: &World) {
    for (i, p) in w.players.iter().enumerate() {
        if p.alive() {
            assert!(!overlaps_wall(w, p.body), "player {i} inside a wall: {:?}", p.body);
        }
    }
    let (a, b) = (w.players[0].body, w.players[1].body);
    assert!(!penetrate(a, b), "players overlap: {a:?} {b:?}");
}

/// Puts player `i` standing on the plate at col 2.
fn on_plate(w: &mut World, i: usize) {
    place(w, i, 2.0 * 16.0 + 2.0, FLOOR - PLAYER_H);
}

#[test]
fn closed_gate_blocks_walking() {
    let mut w = world_from(GATE_ROOM);
    assert_eq!(gate(&w, 6, 4), Tile::Gate);
    run(&mut w, 90, p1(right()));
    assert!(w.players[1].body.right() <= 96.0 + 0.01, "walked into the gate: {:?}", w.players[1].body);
    assert_eq!(gate(&w, 6, 4), Tile::Gate);
}

#[test]
fn standing_on_plate_opens_gate_and_partner_walks_through() {
    let mut w = world_from(GATE_ROOM);
    on_plate(&mut w, 0);
    let opened = count(&mut w, 1, [IDLE, IDLE], &Event::GateOpened);
    assert_eq!(opened, 1);
    assert!(w.plates_pressed[0]);
    assert_eq!(gate(&w, 6, 3), Tile::GateOpen);
    assert_eq!(gate(&w, 6, 4), Tile::GateOpen);
    for _ in 0..120 {
        w.step(p1(right()));
        assert_nobody_in_walls(&w);
    }
    assert!(w.players[1].body.x > 112.0, "partner did not get through: {:?}", w.players[1].body);
}

#[test]
fn stepping_off_the_plate_closes_the_gate() {
    let mut w = world_from(GATE_ROOM);
    on_plate(&mut w, 0);
    run(&mut w, 2, [IDLE, IDLE]);
    let closed = count(&mut w, 30, p0(left()), &Event::GateClosed);
    assert_eq!(closed, 1);
    assert!(!w.plates_pressed[0]);
    assert_eq!(gate(&w, 6, 3), Tile::Gate);
    assert_eq!(gate(&w, 6, 4), Tile::Gate);
}

#[test]
fn gate_cell_waits_for_the_player_standing_in_it() {
    let mut w = world_from(GATE_ROOM);
    on_plate(&mut w, 0);
    run(&mut w, 2, [IDLE, IDLE]);
    // Partner stands in the lower gate cell; the holder walks off the plate.
    place(&mut w, 1, 98.0, FLOOR - PLAYER_H);
    run(&mut w, 30, p0(left()));
    assert_eq!(gate(&w, 6, 3), Tile::Gate, "empty cell above should close");
    assert_eq!(gate(&w, 6, 4), Tile::GateOpen, "occupied cell must stay open");
    assert_nobody_in_walls(&w);
    for _ in 0..40 {
        w.step(p1(right()));
        assert_nobody_in_walls(&w);
    }
    assert!(w.players[1].body.x >= 112.0);
    assert_eq!(gate(&w, 6, 4), Tile::Gate, "cell should close once empty");
}

#[test]
fn mushroom_on_plate_opens_gate() {
    let mut w = world_from(MUSHROOM_ROOM);
    let mut opened = false;
    for _ in 0..200 {
        w.step([IDLE, IDLE]);
        opened |= gate(&w, 6, 4) == Tile::GateOpen;
    }
    assert!(opened, "the mushroom never opened the gate");
}

#[test]
fn dropped_key_in_gate_cell_keeps_that_cell_open() {
    let mut w = world_from(GATE_ROOM);
    on_plate(&mut w, 0);
    run(&mut w, 2, [IDLE, IDLE]);
    w.key.body.x = 96.0 + 3.0;
    w.key.body.y = 64.0 + 3.0;
    w.key.falling = true;
    run(&mut w, 30, p0(left()));
    assert_eq!(gate(&w, 6, 3), Tile::Gate);
    assert_eq!(gate(&w, 6, 4), Tile::GateOpen, "closed on the key");
}

#[test]
fn trapdoor_opens_under_a_standing_pair_and_both_fall() {
    let mut w = world_from(TRAPDOOR);
    // Pair stacked on the trapdoor (top y = 48).
    place(&mut w, 0, 100.0, 48.0 - PLAYER_H);
    place(&mut w, 1, 100.0, 48.0 - 2.0 * PLAYER_H);
    let mut opened_at = None;
    for f in 0..200 {
        w.step([IDLE, IDLE]);
        assert_nobody_in_walls(&w);
        if opened_at.is_none() && w.events.contains(&Event::GateOpened) {
            opened_at = Some(f);
        }
    }
    assert!(opened_at.is_some_and(|f| f > 5), "trapdoor should open after the pair settled: {opened_at:?}");
    let (bottom, top) = (w.players[0].body, w.players[1].body);
    assert!(w.players[0].on_ground);
    assert_eq!(bottom.bottom(), 112.0, "lower player should land on the pit floor");
    assert!((top.bottom() - bottom.y).abs() < 0.05, "upper player should still ride: {top:?} {bottom:?}");
}

#[test]
fn jumped_event_once_per_jump() {
    let mut w = world_from(GATE_ROOM);
    settle(&mut w);
    let first = count(&mut w, 60, p0(jump()), &Event::Jumped { player: 0 });
    assert_eq!(first, 1);
    run(&mut w, 2, [IDLE, IDLE]);
    let second = count(&mut w, 60, p0(jump()), &Event::Jumped { player: 0 });
    assert_eq!(second, 1);
}

#[test]
fn level_complete_fires_once() {
    let mut w = world_from("##########\n#........#\n#1K.2DD#.#\n##########");
    let done = count(&mut w, 300, [right(), right()], &Event::LevelComplete);
    assert!(w.complete);
    assert_eq!(done, 1);
}

#[test]
fn dropped_key_on_a_trapdoor_falls_when_it_opens() {
    let mut w = world_from(TRAPDOOR);
    // Drop the key onto the trapdoor (top y = 48), well before the mushroom
    // reaches the plate.
    w.key.body.x = 110.0;
    w.key.body.y = 20.0;
    w.key.falling = true;
    run(&mut w, 20, [IDLE, IDLE]);
    assert_eq!(w.key.body.bottom(), 48.0, "key should rest on the closed trapdoor");
    run(&mut w, 180, [IDLE, IDLE]);
    assert_eq!(w.key.body.bottom(), 112.0, "key should fall to the pit floor once the trapdoor opens");
}
