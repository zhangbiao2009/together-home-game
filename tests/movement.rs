mod common;

use common::*;
use together_home::sim::physics::*;
use together_home::sim::player::PlayerInput;
use together_home::sim::world::World;

// Player 2, the key and the door are parked in a sealed pocket (top right).
const FLAT: &str = "\
################
#.........#2KDD#
#.........######
#..............#
#1.............#
################";

const HIGH_START: &str = "\
################
#1........#2KDD#
#.........######
#..............#
#..............#
################";

const LEDGE: &str = "\
################
#.........#2KDD#
#.........######
#1.............#
#######........#
#..............#
#..............#
#..............#
################";

const STEP_2: &str = "\
################
#.........#2KDD#
#.........######
#..............#
#.....##########
#1....##########
################";

const WALL_3: &str = "\
################
#.........#2KDD#
#.........######
#.....##########
#.....##########
#1....##########
################";

const LOW_CEILING: &str = "\
################
#.........#2KDD#
#####.....######
#..............#
#1.............#
################";

fn overlaps_wall(w: &World, b: Aabb) -> bool {
    let c0 = (b.x / TILE).floor() as i32;
    let c1 = ((b.right() - 0.001) / TILE).floor() as i32;
    let r0 = (b.y / TILE).floor() as i32;
    let r1 = ((b.bottom() - 0.001) / TILE).floor() as i32;
    (r0..=r1).any(|r| {
        (c0..=c1).any(|c| w.level.tile(c, r) == together_home::sim::level::Tile::Wall)
    })
}

fn rise_with(inputs: impl Fn(u32) -> PlayerInput) -> f32 {
    let mut w = world_from(FLAT);
    settle(&mut w);
    let start = w.players[0].body.y;
    let mut min_y = start;
    for f in 0..90 {
        w.step(p0(inputs(f)));
        min_y = min_y.min(w.players[0].body.y);
    }
    start - min_y
}

#[test]
fn falls_and_lands_on_floor() {
    let mut w = world_from(HIGH_START);
    run(&mut w, 120, [IDLE, IDLE]);
    assert!(w.players[0].on_ground);
    assert_eq!(w.players[0].body.bottom(), 5.0 * 16.0);
}

#[test]
fn walks_right_at_run_speed() {
    let mut w = world_from(FLAT);
    settle(&mut w);
    let x0 = w.players[0].body.x;
    run(&mut w, 60, p0(right()));
    assert!((w.players[0].body.x - x0 - 90.0).abs() < 0.01, "{}", w.players[0].body.x - x0);
    assert_eq!(w.players[0].facing, 1);
}

#[test]
fn wall_stops_walking() {
    let mut w = world_from(FLAT);
    for _ in 0..300 {
        w.step(p0(right()));
        assert!(!overlaps_wall(&w, w.players[0].body));
    }
    assert_eq!(w.players[0].body.right(), 15.0 * 16.0);
}

#[test]
fn jump_height_is_between_two_and_three_tiles() {
    let rise = rise_with(|_| jump());
    assert!(rise > 32.0 && rise < 48.0, "rise {rise}");
}

#[test]
fn short_tap_jumps_lower_than_held_jump() {
    let held = rise_with(|_| jump());
    let tap = rise_with(|f| if f < 3 { jump() } else { IDLE });
    assert!(tap < held - 10.0, "tap {tap} held {held}");
}

#[test]
fn holding_jump_does_not_rejump_on_landing() {
    let mut w = world_from(FLAT);
    settle(&mut w);
    let mut takeoffs = 0;
    let mut prev_vy = w.players[0].vy;
    for _ in 0..120 {
        w.step(p0(jump()));
        let vy = w.players[0].vy;
        if prev_vy >= 0.0 && vy < -200.0 {
            takeoffs += 1;
        }
        prev_vy = vy;
    }
    assert_eq!(takeoffs, 1);
}

/// Walks right off the ledge, waits `wait` more airborne frames, then presses jump.
fn vy_after_late_jump(wait: u32) -> f32 {
    let mut w = world_from(LEDGE);
    settle(&mut w);
    let mut guard = 0;
    while w.players[0].on_ground {
        w.step(p0(right()));
        guard += 1;
        assert!(guard < 200, "never left the ledge");
    }
    run(&mut w, wait, p0(right()));
    w.step(p0(jump_right()));
    w.players[0].vy
}

#[test]
fn coyote_jump_works_just_after_walking_off_ledge() {
    assert!(vy_after_late_jump(3) < -150.0);
}

#[test]
fn no_jump_long_after_walking_off_ledge() {
    assert!(vy_after_late_jump(12) > 0.0);
}

/// Frames (1-based) until a player dropped from HIGH_START first touches the floor.
fn landing_frame() -> u32 {
    let mut w = world_from(HIGH_START);
    for k in 1..200 {
        w.step([IDLE, IDLE]);
        if w.players[0].on_ground {
            return k;
        }
    }
    panic!("never landed");
}

/// Presses (and holds) jump `early` frames before the landing frame; returns whether it jumped.
fn jumps_after_landing_when_pressed_early(early: u32) -> bool {
    let land = landing_frame();
    let mut w = world_from(HIGH_START);
    run(&mut w, land - early - 1, [IDLE, IDLE]);
    let mut jumped = false;
    for _ in 0..30 {
        w.step(p0(jump()));
        if w.players[0].vy < -150.0 {
            jumped = true;
        }
    }
    jumped
}

#[test]
fn jump_buffer_works_just_before_landing() {
    assert!(jumps_after_landing_when_pressed_early(4));
}

#[test]
fn jump_buffer_expires() {
    assert!(!jumps_after_landing_when_pressed_early(10));
}

#[test]
fn can_reach_two_tile_ledge_alone() {
    let mut w = world_from(STEP_2);
    run(&mut w, 60, p0(right()));
    run(&mut w, 60, p0(jump_right()));
    assert!(w.players[0].on_ground);
    assert_eq!(w.players[0].body.bottom(), 4.0 * 16.0);
}

#[test]
fn cannot_reach_three_tile_ledge_alone() {
    let mut w = world_from(WALL_3);
    run(&mut w, 60, p0(right()));
    run(&mut w, 120, p0(jump_right()));
    assert_eq!(w.players[0].body.bottom(), 6.0 * 16.0);
    assert!(w.players[0].body.right() <= 6.0 * 16.0);
}

#[test]
fn head_bonk_on_ceiling_stops_rise() {
    let mut w = world_from(LOW_CEILING);
    settle(&mut w);
    let ceiling = 3.0 * 16.0;
    let mut bonked = false;
    for _ in 0..60 {
        w.step(p0(jump()));
        let p = &w.players[0];
        assert!(p.body.y >= ceiling - 0.001, "went into ceiling: {}", p.body.y);
        if p.body.y <= ceiling + 0.001 {
            bonked = true;
            assert!(p.vy >= 0.0, "still rising after bonk: {}", p.vy);
        }
    }
    assert!(bonked);
    assert!(w.players[0].on_ground);
}

#[test]
fn simulation_is_deterministic() {
    let script = |f: u32, who: u32| PlayerInput {
        left: (f / (37 + who)) % 2 == 1,
        right: (f / (37 + who)) % 2 == 0,
        jump: f % (23 + who) < 5,
    };
    let mut a = world_from(STEP_2);
    let mut b = world_from(STEP_2);
    for f in 0..600 {
        let inputs = [script(f, 0), script(f, 1)];
        a.step(inputs);
        b.step(inputs);
    }
    assert_eq!(a.players, b.players);
    assert_eq!(a.frame, 600);
}
