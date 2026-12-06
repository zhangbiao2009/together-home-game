mod common;

use common::*;
use together_home::sim::physics::PLAYER_H;
use together_home::sim::world::World;

// Key and door are parked in a sealed pocket (top right). Floor top is y = 96.
const ROOM: &str = "\
################
#..........#KDD#
#..........#####
#..............#
#..............#
#1.2...........#
################";

const LOW_BLOCK: &str = "\
################
#..........#KDD#
#..........#####
#..............#
#.......#......#
#1.2...........#
################";

const WALL_3: &str = "\
################
#..........#KDD#
#..........#####
#.......########
#.......########
#1.2....########
################";

const LOW_CEILING: &str = "\
################
#..........#KDD#
#######....#####
#..............#
#..............#
#1.2...........#
################";

const FLOOR: f32 = 96.0;

/// Player 1 stands on the floor at x; player 0 rests on player 1's head.
fn stacked(map: &str, x: f32) -> World {
    let mut w = world_from(map);
    place(&mut w, 1, x, FLOOR - PLAYER_H);
    place(&mut w, 0, x, FLOOR - 2.0 * PLAYER_H);
    w
}

fn on_head(w: &World, top: usize, bottom: usize) -> bool {
    let (a, b) = (w.players[top].body, w.players[bottom].body);
    (a.bottom() - b.y).abs() < 0.05 && a.overlaps_x(&b)
}

fn assert_no_overlaps(w: &World) {
    let (a, b) = (w.players[0].body, w.players[1].body);
    assert!(!penetrate(a, b), "players overlap: {a:?} {b:?}");
    assert!(!overlaps_wall(w, a), "p0 in wall: {a:?}");
    assert!(!overlaps_wall(w, b), "p1 in wall: {b:?}");
}

#[test]
fn player_dropped_on_partner_stands_on_head() {
    let mut w = world_from(ROOM);
    settle(&mut w);
    let p1 = w.players[1].body;
    place(&mut w, 0, p1.x + 3.0, p1.y - 40.0);
    run(&mut w, 60, [IDLE, IDLE]);
    assert!(on_head(&w, 0, 1));
    assert!(w.players[0].on_ground);
}

#[test]
fn landing_on_head_squashes_partner_without_bounce() {
    let mut w = world_from(ROOM);
    settle(&mut w);
    let p1 = w.players[1].body;
    place(&mut w, 0, p1.x, p1.y - 40.0);
    let mut landed_at = None;
    for f in 0..60 {
        w.step([IDLE, IDLE]);
        if landed_at.is_none() && w.players[0].on_ground {
            landed_at = Some(f);
            assert!(w.players[1].squash > 0, "partner not squashed on impact");
        }
    }
    assert!(landed_at.is_some());
    // No bounce: after landing, the lander never moves up again.
    let mut w2 = world_from(ROOM);
    settle(&mut w2);
    place(&mut w2, 0, p1.x, p1.y - 40.0);
    let mut lowest = f32::MIN;
    for f in 0..60 {
        w2.step([IDLE, IDLE]);
        let y = w2.players[0].body.y;
        if f >= landed_at.unwrap() {
            assert!(y >= lowest - 0.001, "lander moved up after landing");
        }
        lowest = lowest.max(y);
    }
}

#[test]
fn gentle_step_onto_head_does_not_squash() {
    let mut w = stacked(ROOM, 50.0);
    for _ in 0..30 {
        w.step([IDLE, IDLE]);
        assert_eq!(w.players[1].squash, 0);
    }
    assert!(on_head(&w, 0, 1));
}

#[test]
fn rider_moves_with_carrier() {
    let mut w = stacked(ROOM, 50.0);
    run(&mut w, 5, [IDLE, IDLE]);
    let (x0, x1) = (w.players[0].body.x, w.players[1].body.x);
    run(&mut w, 30, p1(right()));
    let d0 = w.players[0].body.x - x0;
    let d1 = w.players[1].body.x - x1;
    assert!(d1 > 40.0, "carrier did not walk: {d1}");
    assert!((d0 - d1).abs() < 0.01, "rider {d0} carrier {d1}");
    assert!(on_head(&w, 0, 1));
}

#[test]
fn rider_is_scraped_off_by_low_wall() {
    let mut w = stacked(LOW_BLOCK, 50.0);
    run(&mut w, 5, [IDLE, IDLE]);
    run(&mut w, 60, p1(right()));
    run(&mut w, 30, [IDLE, IDLE]);
    assert_eq!(w.players[0].body.right(), 8.0 * 16.0, "rider should stop at the block");
    assert_eq!(w.players[0].body.bottom(), FLOOR, "rider should fall to the floor");
    assert!(w.players[1].body.x > w.players[0].body.x + 10.0);
    assert_no_overlaps(&w);
}

#[test]
fn walking_into_partner_is_blocked() {
    let mut w = world_from(ROOM);
    settle(&mut w);
    let p1_x = w.players[1].body.x;
    run(&mut w, 60, p0(right()));
    assert_eq!(w.players[0].body.right(), p1_x);
    assert_eq!(w.players[1].body.x, p1_x);
}

#[test]
fn carrier_jump_launches_rider() {
    let mut w = stacked(ROOM, 50.0);
    run(&mut w, 5, [IDLE, IDLE]);
    let start = w.players[0].body.y;
    let mut min_y = start;
    for _ in 0..60 {
        w.step(p1(jump()));
        assert_no_overlaps(&w);
        min_y = min_y.min(w.players[0].body.y);
    }
    assert!(start - min_y >= 30.0, "rider only rose {}", start - min_y);
}

#[test]
fn stacked_rider_reaches_three_tile_ledge() {
    // Carrier stands against the 3-high wall (wall starts at x = 128).
    let mut w = stacked(WALL_3, 128.0 - 12.0);
    run(&mut w, 5, [IDLE, IDLE]);
    run(&mut w, 60, p0(jump_right()));
    assert!(w.players[0].on_ground);
    assert_eq!(w.players[0].body.bottom(), 3.0 * 16.0);
}

#[test]
fn stack_jump_under_low_ceiling_does_not_overlap() {
    let mut w = stacked(LOW_CEILING, 50.0);
    run(&mut w, 5, [IDLE, IDLE]);
    for _ in 0..60 {
        w.step(p1(jump()));
        assert_no_overlaps(&w);
        assert!(w.players[0].body.y >= 3.0 * 16.0 - 0.001);
    }
    for f in 0..120u32 {
        let a = if f % 7 < 3 { jump() } else { IDLE };
        let b = if f % 5 < 2 { jump() } else { IDLE };
        w.step([a, b]);
        assert_no_overlaps(&w);
    }
}

#[test]
fn respawn_overlap_ghosts_until_separated() {
    let mut w = world_from(ROOM);
    settle(&mut w);
    let p1 = w.players[1].body;
    place(&mut w, 0, p1.x, p1.y); // exactly on top of each other
    run(&mut w, 30, p0(right()));
    assert_eq!(w.players[1].body, p1, "partner was pushed");
    assert_eq!(w.players[0].body.bottom(), FLOOR, "player was ejected vertically");
    assert!(w.players[0].body.x > p1.right(), "did not walk out");
    // Separated: collisions are back on.
    run(&mut w, 60, p0(left()));
    assert_eq!(w.players[0].body.x, p1.right());
}

// Tall rooms for the "how high can two players get" facts in README.md.
// Floor top is y = 160; the wall starts at x = 128.
const WALL_5: &str = "\
#..............#
#..............#
#..............#
#..............#
#..........KDD.#
#.......########
#.......########
#.......########
#.......########
#1.2....########
################";

const WALL_6: &str = "\
#..............#
#..............#
#..............#
#..........KDD.#
#.......########
#.......########
#.......########
#.......########
#.......########
#1.2....########
################";

/// Carrier (player 1) stands against the wall with player 0 on its head.
/// The carrier jumps; the rider holds right and presses jump `k` frames
/// later. Returns true if the rider ends up standing on the wall's top.
fn mid_air_double_climb(map: &str, k: u32, wall_top: f32) -> bool {
    double_climb(map, wall_top, k, u32::MAX, u32::MAX)
}

/// Like `mid_air_double_climb`, but the carrier holds jump only for its first
/// `carrier_hold` frames and the rider only for `rider_hold` frames from `k`.
fn double_climb(map: &str, wall_top: f32, k: u32, carrier_hold: u32, rider_hold: u32) -> bool {
    const TALL_FLOOR: f32 = 160.0;
    let mut w = world_from(map);
    place(&mut w, 1, 128.0 - 12.0, TALL_FLOOR - PLAYER_H);
    place(&mut w, 0, 128.0 - 12.0, TALL_FLOOR - 2.0 * PLAYER_H);
    run(&mut w, 5, [IDLE, IDLE]);
    for t in 0..120 {
        let rider = if t >= k && t - k < rider_hold { jump_right() } else { right() };
        let carrier = if t < carrier_hold { jump() } else { IDLE };
        w.step([rider, carrier]);
    }
    w.players[0].on_ground && (w.players[0].body.bottom() - wall_top).abs() < 0.05
}

/// How long each player holds jump: all the way, or a quick tap (5 frames).
const HOLDS: [(u32, u32); 4] = [(u32::MAX, u32::MAX), (5, u32::MAX), (u32::MAX, 5), (5, 5)];

#[test]
fn two_players_can_climb_a_five_tile_wall() {
    let wins: Vec<u32> = (0..60).filter(|&k| mid_air_double_climb(WALL_5, k, 80.0)).collect();
    assert!(!wins.is_empty(), "no rider jump timing got up 5 tiles");
}

#[test]
fn two_players_cannot_climb_a_six_tile_wall() {
    for (ch, rh) in HOLDS {
        let wins: Vec<u32> = (0..60).filter(|&k| double_climb(WALL_6, 64.0, k, ch, rh)).collect();
        assert!(wins.is_empty(), "holds {ch}/{rh}: rider got up 6 tiles with jump at frames {wins:?}");
    }
}

/// Kids tap jump. A launch must not depend on holding it down.
#[test]
fn launch_works_with_quick_taps() {
    let wins = |ch, rh| -> Vec<u32> { (0..60).filter(|&k| double_climb(WALL_5, 80.0, k, ch, rh)).collect() };
    let held = wins(u32::MAX, u32::MAX);
    assert!(!held.is_empty());
    for (ch, rh) in HOLDS {
        assert_eq!(wins(ch, rh), held, "holds {ch}/{rh} launch differently from holding");
    }
}

/// Only a launch ignores letting go early: a rider jumping off a partner who
/// stands still can still make a short hop.
#[test]
fn jump_off_a_standing_partner_can_still_be_short() {
    let peak = |hold: u32| {
        let mut w = stacked(ROOM, 100.0);
        run(&mut w, 5, [IDLE, IDLE]);
        let mut top = f32::MAX;
        for t in 0..60 {
            w.step(p0(if t < hold { jump() } else { IDLE }));
            top = top.min(w.players[0].body.y);
        }
        top
    };
    assert!(peak(4) > peak(60) + 8.0, "tap {} vs hold {}", peak(4), peak(60));
}

/// The rider has a third of a second to press jump, but must still wait a
/// moment: pressing together with the carrier is not a launch.
#[test]
fn launch_window_is_wide_but_needs_a_wait() {
    let wins: Vec<u32> = (0..60).filter(|&k| mid_air_double_climb(WALL_5, k, 80.0)).collect();
    assert!(wins.len() >= 20, "window is only {} frames: {wins:?}", wins.len());
    assert!(wins.iter().all(|&k| k >= 6), "pressing together still launched: {wins:?}");
    assert!(wins.windows(2).all(|p| p[1] == p[0] + 1), "window has holes: {wins:?}");
}
