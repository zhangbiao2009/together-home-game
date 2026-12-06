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
