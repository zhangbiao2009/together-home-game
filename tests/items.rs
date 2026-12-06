mod common;

use common::*;
use together_home::sim::physics::PLAYER_H;
use together_home::sim::world::{Event, World};

// P2 (index 1) starts left of P1 (index 0) so P1 can walk right freely.
// Floor top y = 112. Key col 6, fruit col 12, door cols 16-17 rows 5-6.
const ITEMS: &str = "\
####################
#..................#
#..................#
#..................#
#..................#
#...............DD.#
#2.1..K.....f...DD.#
####################";

// Floor top y = 80, spikes at cols 5-6.
const SPIKES: &str = "\
################
#..........#KDD#
#..........#####
#..............#
#2.1.^^........#
################";

const GAP: &str = "\
################
#..........#KDD#
#..........#####
#..............#
#2.1...........#
####...#########";

const SPIKE_KEY: &str = "\
################
#..........#.DD#
#..........#####
#..............#
#2.1.K..^^^....#
################";

const GAP_KEY: &str = "\
################
#..........#.DD#
#..........#####
#..............#
#2.1.K.........#
######...#######";

const NO_KEY_PATH: &str = "\
################
#..........#K..#
#..........#####
#........DD....#
#2.1.....DD....#
################";

/// Steps until `cond` holds (at most `max` frames); returns the events of every step.
fn step_until(
    w: &mut World,
    inputs: [together_home::sim::player::PlayerInput; 2],
    max: u32,
    cond: impl Fn(&World) -> bool,
) -> Vec<Event> {
    let mut seen = Vec::new();
    for _ in 0..max {
        w.step(inputs);
        seen.extend(w.events.iter().cloned());
        if cond(w) {
            return seen;
        }
    }
    panic!("condition not reached in {max} frames");
}

fn pick_up_key(w: &mut World) {
    step_until(w, p0(right()), 120, |w| w.key.holder == Some(0));
    run(w, 1, [IDLE, IDLE]);
}

#[test]
fn spike_kills_counts_death_and_respawns_after_60_frames() {
    let mut w = world_from(SPIKES);
    let spawn = w.players[0].spawn;
    let events = step_until(&mut w, p0(right()), 120, |w| w.deaths[0] == 1);
    assert!(events.iter().any(|e| matches!(e, Event::Died { player: 0, .. })));
    assert!(!w.players[0].alive());
    run(&mut w, 59, [IDLE, IDLE]);
    assert!(!w.players[0].alive());
    run(&mut w, 1, [IDLE, IDLE]);
    assert!(w.players[0].alive());
    assert_eq!((w.players[0].body.x, w.players[0].body.y), spawn);
    assert_eq!(w.deaths, [1, 0]);
}

#[test]
fn falling_below_level_kills() {
    let mut w = world_from(GAP);
    step_until(&mut w, p0(right()), 180, |w| w.deaths[0] == 1);
}

#[test]
fn dead_player_is_not_solid_and_cannot_take_items() {
    let mut w = world_from(ITEMS);
    settle(&mut w);
    let fruit = w.fruits[0].body;
    w.kill(0);
    place(&mut w, 0, fruit.x, fruit.y);
    run(&mut w, 40, p1(right()));
    assert_eq!(w.fruit_count, [0, 0]);
    assert_eq!(w.fruits[0].taken_by, None);
    assert!(w.players[1].body.x > 3.0 * 16.0 + 14.0, "walked through the dead player's spot");
}

#[test]
fn key_follows_holder() {
    let mut w = world_from(ITEMS);
    let events = step_until(&mut w, p0(right()), 120, |w| w.key.holder == Some(0));
    assert!(events.contains(&Event::KeyTaken { player: 0 }));
    for _ in 0..20 {
        w.step(p0(right()));
        let (k, p) = (w.key.body, w.players[0].body);
        assert!((k.center_x() - p.center_x()).abs() < 0.01);
        assert!((k.bottom() - (p.y - 4.0)).abs() < 0.01, "key not above head");
    }
}

#[test]
fn key_drops_and_falls_where_holder_died() {
    let mut w = world_from(ITEMS);
    pick_up_key(&mut w);
    run(&mut w, 10, p0(jump()));
    let death_x = w.players[0].body.center_x();
    assert!(!w.players[0].on_ground);
    w.kill(0);
    assert_eq!(w.key.holder, None);
    assert!(w.key.falling);
    run(&mut w, 60, [IDLE, IDLE]);
    assert!(!w.key.falling);
    assert_eq!(w.key.body.bottom(), 112.0);
    assert!((w.key.body.center_x() - death_x).abs() < 1.0);
}

#[test]
fn key_dropped_onto_spikes_returns_to_spawn() {
    let mut w = world_from(SPIKE_KEY);
    pick_up_key(&mut w);
    place(&mut w, 0, 8.0 * 16.0 + 2.0, 30.0);
    w.kill(0);
    run(&mut w, 60, [IDLE, IDLE]);
    assert_eq!(w.key.holder, None);
    assert!(!w.key.falling);
    assert_eq!(w.key.body, w.key.spawn);
}

#[test]
fn key_dropped_below_level_returns_to_spawn() {
    let mut w = world_from(GAP_KEY);
    pick_up_key(&mut w);
    place(&mut w, 0, 7.0 * 16.0 + 2.0, 50.0);
    w.kill(0);
    run(&mut w, 90, [IDLE, IDLE]);
    assert!(!w.key.falling);
    assert_eq!(w.key.body, w.key.spawn);
}

#[test]
fn partner_can_grab_dropped_key() {
    let mut w = world_from(ITEMS);
    pick_up_key(&mut w);
    w.kill(0);
    step_until(&mut w, p1(right()), 120, |w| w.key.holder == Some(1));
}

#[test]
fn door_opens_when_holder_touches_it() {
    let mut w = world_from(ITEMS);
    let events = step_until(&mut w, p0(right()), 300, |w| w.door_open);
    assert!(events.contains(&Event::DoorOpened));
    assert!(w.key.used);
    assert_eq!(w.key.holder, None);
}

#[test]
fn door_without_key_stays_closed() {
    let mut w = world_from(NO_KEY_PATH);
    run(&mut w, 150, p0(right()));
    assert!(w.players[0].body.x > w.door.right(), "should have walked past the door");
    assert!(!w.door_open);
}

fn stand_in_door(w: &mut World, i: usize, offset: f32) {
    let floor = w.door.bottom();
    let x = w.door.x + offset;
    place(w, i, x, floor - PLAYER_H);
}

#[test]
fn one_player_in_open_door_is_not_complete() {
    let mut w = world_from(ITEMS);
    w.door_open = true;
    stand_in_door(&mut w, 0, 4.0);
    run(&mut w, 10, [IDLE, IDLE]);
    assert!(!w.complete);
}

#[test]
fn both_players_in_closed_door_is_not_complete() {
    let mut w = world_from(ITEMS);
    stand_in_door(&mut w, 0, 2.0);
    stand_in_door(&mut w, 1, 16.0);
    run(&mut w, 10, [IDLE, IDLE]);
    assert!(!w.complete);
}

#[test]
fn both_players_in_open_door_completes_and_freezes_timer() {
    let mut w = world_from(ITEMS);
    w.door_open = true;
    stand_in_door(&mut w, 0, 2.0);
    stand_in_door(&mut w, 1, 16.0);
    w.step([IDLE, IDLE]);
    assert!(w.complete);
    let frame = w.frame;
    assert_eq!(w.elapsed_seconds(), frame as f32 / 60.0);
    run(&mut w, 10, p0(left()));
    assert_eq!(w.frame, frame);
    assert!(w.complete);
}

#[test]
fn player_can_walk_back_out_of_open_door() {
    let mut w = world_from(ITEMS);
    w.door_open = true;
    stand_in_door(&mut w, 0, 4.0);
    run(&mut w, 30, p0(left()));
    assert!(w.players[0].body.center_x() < w.door.x);
    assert!(!w.complete);
}

#[test]
fn fruit_counts_for_whoever_touches_it_once() {
    let mut w = world_from(ITEMS);
    let events = step_until(&mut w, p0(right()), 200, |w| w.fruit_count[0] == 1);
    assert!(events.iter().any(|e| matches!(e, Event::FruitTaken { player: 0, .. })));
    assert_eq!(w.fruits[0].taken_by, Some(0));
    run(&mut w, 300, [right(), right()]);
    assert!(w.players[1].body.x > w.fruits[0].body.right(), "p2 should have crossed the fruit");
    assert_eq!(w.fruit_count, [1, 0]);
}

#[test]
fn landing_on_partner_emits_squashed_event() {
    let mut w = world_from(ITEMS);
    settle(&mut w);
    let p1 = w.players[1].body;
    place(&mut w, 0, p1.x, p1.y - 40.0);
    let events = step_until(&mut w, [IDLE, IDLE], 60, |w| w.players[0].on_ground);
    assert!(events.contains(&Event::Squashed { player: 1 }));
}
