mod common;

use common::*;
use together_home::sim::world::{Event, World};

// Floor top y = 80. Mushroom at col 11. Key and door sealed in a pocket.
const CORRIDOR: &str = "\
####################
#.............#KDD.#
#.............######
#..................#
#2.1.......m.......#
####################";

const WALLED: &str = "\
####################
#.............#KDD.#
#.............######
#..................#
#m.......#....2.1..#
####################";

const PLATFORM: &str = "\
####################
#.............#KDD.#
#.............######
#.......m..........#
#....######........#
#2.1...............#
####################";

const CORRIDOR_KEY: &str = "\
####################
#.............#.DD.#
#.............######
#..................#
#2.1.K.....m.......#
####################";

/// Drops player 0 onto the first mushroom and steps until the stomp; returns that step's events.
fn stomp(w: &mut World) -> Vec<Event> {
    let m = w.mushrooms[0].body;
    place(w, 0, m.x + 1.0, m.y - 30.0);
    for _ in 0..60 {
        w.step([IDLE, IDLE]);
        if w.mushrooms[0].squashed > 0 {
            return w.events.clone();
        }
    }
    panic!("never stomped");
}

#[test]
fn mushroom_walks_slowly_left_first() {
    let mut w = world_from(CORRIDOR);
    settle(&mut w);
    let x0 = w.mushrooms[0].body.x;
    run(&mut w, 60, [IDLE, IDLE]);
    let dx = w.mushrooms[0].body.x - x0;
    assert!((dx + 24.0).abs() < 0.5, "moved {dx}");
    assert_eq!(w.mushrooms[0].body.bottom(), 80.0);
}

#[test]
fn mushroom_turns_at_wall() {
    let mut w = world_from(WALLED);
    run(&mut w, 30, [IDLE, IDLE]);
    assert_eq!(w.mushrooms[0].dir, 1.0);
    let x = w.mushrooms[0].body.x;
    run(&mut w, 60, [IDLE, IDLE]);
    assert!(w.mushrooms[0].body.x > x + 20.0);
}

#[test]
fn mushroom_turns_at_ledge_instead_of_falling() {
    let mut w = world_from(PLATFORM);
    let mut turns = 0;
    let mut dir = w.mushrooms[0].dir;
    for _ in 0..900 {
        w.step([IDLE, IDLE]);
        let m = &w.mushrooms[0];
        if m.dir != dir {
            turns += 1;
            dir = m.dir;
        }
        assert!(m.body.bottom() <= 64.0 + 0.001, "fell off the platform");
    }
    assert!(turns >= 2, "turned {turns} times");
    let m = w.mushrooms[0].body;
    assert_eq!(m.bottom(), 64.0);
    assert!(m.right() > 80.0 && m.x < 176.0);
}

#[test]
fn side_touch_kills_player() {
    let mut w = world_from(CORRIDOR);
    for _ in 0..150 {
        w.step(p0(right()));
        if w.deaths[0] == 1 {
            return;
        }
    }
    panic!("walking into a mushroom should kill");
}

#[test]
fn stomp_kills_mushroom_and_bounces_player() {
    let mut w = world_from(CORRIDOR);
    settle(&mut w);
    let events = stomp(&mut w);
    assert!(events.iter().any(|e| matches!(e, Event::MushroomStomped { .. })));
    assert!(w.players[0].vy < 0.0, "no bounce");
    assert_eq!(w.deaths[0], 0);
    run(&mut w, 19, [IDLE, IDLE]);
    assert_eq!(w.mushrooms.len(), 1);
    run(&mut w, 1, [IDLE, IDLE]);
    assert_eq!(w.mushrooms.len(), 0);
}

#[test]
fn squashed_mushroom_is_harmless() {
    let mut w = world_from(CORRIDOR);
    settle(&mut w);
    stomp(&mut w);
    let m = w.mushrooms[0].body;
    place(&mut w, 0, m.x, 80.0 - 14.0);
    run(&mut w, 5, [IDLE, IDLE]);
    assert_eq!(w.deaths[0], 0);
}

#[test]
fn key_holder_touching_mushroom_drops_key() {
    let mut w = world_from(CORRIDOR_KEY);
    let mut had_key = false;
    for _ in 0..150 {
        w.step(p0(right()));
        had_key |= w.key.holder == Some(0);
        if w.deaths[0] == 1 {
            break;
        }
    }
    assert!(had_key);
    assert_eq!(w.deaths[0], 1);
    assert_eq!(w.key.holder, None);
    assert!(!w.key.used);
}

// Two mushrooms side by side (cols 10 and 11), 2 px apart.
const TWO_MUSHROOMS: &str = "\
####################
#.............#KDD.#
#.............######
#..................#
#2.1......mm.......#
####################";

#[test]
fn landing_on_two_mushrooms_at_once_stomps_both() {
    let mut w = world_from(TWO_MUSHROOMS);
    let (a, b) = (w.mushrooms[0].body, w.mushrooms[1].body);
    // Player 0 straddles the gap, just above both caps, falling.
    let gap = (a.right() + b.x) / 2.0;
    place(&mut w, 0, gap - 6.0, a.y - together_home::sim::physics::PLAYER_H - 1.0);
    w.players[0].vy = 120.0;
    let (mut died, mut stomps) = (false, 0);
    for _ in 0..3 {
        w.step([IDLE, IDLE]);
        died |= w.events.iter().any(|e| matches!(e, Event::Died { .. }));
        stomps += w.events.iter().filter(|e| matches!(e, Event::MushroomStomped { .. })).count();
    }
    assert!(!died, "stomping two mushrooms at once killed the player");
    assert_eq!(stomps, 2);
    assert!(w.mushrooms.iter().all(|m| m.squashed > 0), "both mushrooms should be squashed");
    assert!(w.players[0].vy < 0.0, "player should bounce");
}
