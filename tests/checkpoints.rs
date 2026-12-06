mod common;

use common::*;
use together_home::sim::physics::{PLAYER_H, PLAYER_W, RESPAWN_FRAMES};
use together_home::sim::world::{spawn_in_tile, Event, World};

const FLOOR: f32 = 272.0;

/// An open room `width` tiles wide, starts in columns 3 and 5, flags on the
/// floor row in `flags`. Key and door are sealed in a pocket at the top right.
fn room(width: usize, flags: &[usize]) -> World {
    let mut rows: Vec<Vec<char>> = Vec::new();
    rows.push(vec!['#'; width]);
    for _ in 1..17 {
        let mut row = vec!['.'; width];
        row[0] = '#';
        row[width - 1] = '#';
        rows.push(row);
    }
    rows.push(vec!['#'; width]);
    let w = width;
    for (c, ch) in [(w - 6, '#'), (w - 5, 'K'), (w - 4, 'D'), (w - 3, 'D'), (w - 2, '#')] {
        rows[1][c] = ch;
    }
    for cell in &mut rows[2][w - 6..w - 1] {
        *cell = '#';
    }
    rows[16][3] = '1';
    rows[16][5] = '2';
    for &c in flags {
        rows[16][c] = 'C';
    }
    let text = rows.into_iter().map(|r| r.into_iter().collect::<String>()).collect::<Vec<_>>().join("\n");
    let mut world = world_from(&text);
    settle(&mut world);
    world
}

/// Walks player `i` until its centre is at `x`; counts `CheckpointLit` events on the way.
fn walk(w: &mut World, i: usize, x: f32) -> usize {
    let mut lit = 0;
    for _ in 0..2000 {
        let d = x - w.players[i].body.center_x();
        if d.abs() <= 0.75 {
            break;
        }
        let mut inputs = [IDLE, IDLE];
        inputs[i] = if d > 0.0 { right() } else { left() };
        w.step(inputs);
        lit += w.events.iter().filter(|e| matches!(e, Event::CheckpointLit { .. })).count();
    }
    lit
}

fn at_tile(w: &World, i: usize, tile: (usize, usize)) -> bool {
    let (x, y) = spawn_in_tile(tile, PLAYER_W, PLAYER_H);
    let b = w.players[i].body;
    b.x == x && b.y == y && w.players[i].vx == 0.0 && w.players[i].vy == 0.0 && w.players[i].alive()
}

fn tile_x(col: usize) -> f32 {
    col as f32 * 16.0 + 8.0
}

#[test]
fn flag_lights_only_when_both_players_touched_it() {
    let mut w = room(96, &[20]);
    assert_eq!(walk(&mut w, 1, tile_x(24)), 0);
    assert_eq!(w.flags[0].touched, [false, true]);
    assert!(!w.flags[0].lit);
    assert_eq!(w.respawn_flag, None);
    assert_eq!(walk(&mut w, 0, tile_x(22)), 1);
    assert!(w.flags[0].lit);
    assert_eq!(w.respawn_flag, Some(0));
}

#[test]
fn one_death_in_a_wide_level_brings_both_back_to_the_flag() {
    let mut w = room(96, &[20]);
    walk(&mut w, 1, tile_x(32));
    walk(&mut w, 0, tile_x(30));
    assert_eq!(w.respawn_flag, Some(0));
    w.kill(0);
    run(&mut w, RESPAWN_FRAMES - 1, [IDLE, right()]);
    assert!(!w.players[0].alive());
    w.step([IDLE, IDLE]);
    assert!(at_tile(&w, 0, (20, 16)), "P1 at {:?}", w.players[0].body);
    assert!(at_tile(&w, 1, (21, 16)), "P2 at {:?}", w.players[1].body);
    assert_eq!(w.deaths, [1, 0]);
}

#[test]
fn without_a_lit_flag_both_go_back_to_their_starts() {
    let mut w = room(96, &[60]);
    walk(&mut w, 1, tile_x(30));
    walk(&mut w, 0, tile_x(28));
    w.kill(1);
    run(&mut w, RESPAWN_FRAMES, [IDLE, IDLE]);
    assert!(at_tile(&w, 0, (3, 16)), "P1 at {:?}", w.players[0].body);
    assert!(at_tile(&w, 1, (5, 16)), "P2 at {:?}", w.players[1].body);
}

#[test]
fn partner_keeps_the_key_when_brought_back() {
    let mut w = room(96, &[20]);
    walk(&mut w, 1, tile_x(32));
    walk(&mut w, 0, tile_x(30));
    w.key.holder = Some(1);
    w.kill(0);
    run(&mut w, RESPAWN_FRAMES + 5, [IDLE, IDLE]);
    assert_eq!(w.key.holder, Some(1));
    let (k, p) = (w.key.body, w.players[1].body);
    assert!((k.center_x() - p.center_x()).abs() < 16.0, "key at {k:?}, holder at {p:?}");
}

#[test]
fn both_dying_together_respawn_once() {
    let mut w = room(96, &[20]);
    walk(&mut w, 1, tile_x(32));
    walk(&mut w, 0, tile_x(30));
    w.kill(0);
    w.kill(1);
    run(&mut w, RESPAWN_FRAMES, [IDLE, IDLE]);
    assert!(at_tile(&w, 0, (20, 16)) && at_tile(&w, 1, (21, 16)));
    assert_eq!(w.deaths, [1, 1]);
    run(&mut w, 100, [right(), right()]);
    assert!(w.players[0].body.x > tile_x(25), "brought back a second time");
}

#[test]
fn later_death_of_the_partner_is_covered_by_the_same_respawn() {
    let mut w = room(96, &[20]);
    walk(&mut w, 1, tile_x(32));
    walk(&mut w, 0, tile_x(30));
    w.kill(0);
    run(&mut w, 20, [IDLE, IDLE]);
    w.kill(1);
    run(&mut w, RESPAWN_FRAMES - 20, [IDLE, IDLE]);
    assert!(at_tile(&w, 0, (20, 16)) && at_tile(&w, 1, (21, 16)), "{:?}", w.players);
    assert_eq!(w.deaths, [1, 1]);
}

#[test]
fn dying_cannot_skip_ahead() {
    let mut w = room(96, &[40]);
    place(&mut w, 0, tile_x(40) - 6.0, FLOOR - PLAYER_H);
    run(&mut w, 5, [IDLE, IDLE]);
    assert_eq!(w.flags[0].touched, [true, false]);
    w.kill(1);
    run(&mut w, RESPAWN_FRAMES, [IDLE, IDLE]);
    assert!(!w.flags[0].lit);
    assert!(at_tile(&w, 0, (3, 16)) && at_tile(&w, 1, (5, 16)), "{:?}", w.players);
}

#[test]
fn one_screen_levels_respawn_only_the_dead_player() {
    let mut w = room(32, &[10]);
    walk(&mut w, 1, tile_x(20));
    walk(&mut w, 0, tile_x(12));
    assert_eq!(w.respawn_flag, Some(0));
    let p2 = w.players[1].body;
    w.kill(0);
    run(&mut w, RESPAWN_FRAMES, [IDLE, IDLE]);
    assert!(at_tile(&w, 0, (3, 16)), "P1 at {:?}", w.players[0].body);
    assert_eq!(w.players[1].body, p2);
}

/// On the way back (carrying the key home), walking past an older flag
/// together makes it the respawn point again.
#[test]
fn touching_an_old_flag_together_makes_it_the_respawn_point_again() {
    let mut w = room(96, &[20, 40]);
    // Leapfrog: the screen edge keeps them within 500 px of each other.
    walk(&mut w, 1, tile_x(30));
    walk(&mut w, 0, tile_x(28));
    walk(&mut w, 1, tile_x(46));
    walk(&mut w, 0, tile_x(44));
    assert_eq!(w.respawn_flag, Some(1));
    let back = walk(&mut w, 0, tile_x(16)) + walk(&mut w, 1, tile_x(14));
    assert_eq!(back, 1, "one CheckpointLit on the way back");
    assert_eq!(w.respawn_flag, Some(0));
    w.kill(1);
    run(&mut w, RESPAWN_FRAMES, [IDLE, IDLE]);
    assert!(at_tile(&w, 0, (20, 16)) && at_tile(&w, 1, (21, 16)), "{:?}", w.players);
}
