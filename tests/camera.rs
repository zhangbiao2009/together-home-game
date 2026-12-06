mod common;

use common::*;
use together_home::sim::physics::{PLAYER_H, VIEW_W};
use together_home::sim::world::World;

const FLOOR: f32 = 272.0;

/// An open room `width` tiles wide with the starts in columns `s1` and `s2`.
/// Key and door are sealed in a pocket at the top right.
fn wide(width: usize, s1: usize, s2: usize) -> String {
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
    rows[1][w - 6] = '#';
    rows[1][w - 5] = 'K';
    rows[1][w - 4] = 'D';
    rows[1][w - 3] = 'D';
    rows[1][w - 2] = '#';
    for cell in &mut rows[2][w - 6..w - 1] {
        *cell = '#';
    }
    rows[16][s1] = '1';
    rows[16][s2] = '2';
    rows.into_iter().map(|r| r.into_iter().collect::<String>()).collect::<Vec<_>>().join("\n")
}

fn centre(w: &World, i: usize) -> f32 {
    w.players[i].body.center_x()
}

fn midpoint_camera(w: &World) -> f32 {
    let max = w.level.width as f32 * 16.0 - VIEW_W;
    ((centre(w, 0) + centre(w, 1)) / 2.0 - VIEW_W / 2.0).clamp(0.0, max)
}

fn on_screen(w: &World, i: usize) -> bool {
    let b = w.players[i].body;
    b.x >= w.camera_x - 0.001 && b.right() <= w.camera_x + VIEW_W + 0.001
}

#[test]
fn one_screen_level_camera_stays_at_zero() {
    let mut w = world_from(&wide(32, 3, 5));
    assert_eq!(w.camera_x, 0.0);
    run(&mut w, 300, [right(), right()]);
    assert_eq!(w.camera_x, 0.0);
}

#[test]
fn camera_starts_between_the_players() {
    let w = world_from(&wide(96, 40, 44));
    assert_eq!(w.camera_x, midpoint_camera(&w));
    assert!(w.camera_x > 300.0, "camera at {}", w.camera_x);
}

#[test]
fn camera_follows_the_players() {
    let mut w = world_from(&wide(96, 3, 5));
    run(&mut w, 300, [right(), right()]);
    assert!(w.camera_x > 100.0, "camera at {}", w.camera_x);
    assert_eq!(w.camera_x, midpoint_camera(&w));
}

#[test]
fn camera_stops_at_the_level_ends() {
    let mut w = world_from(&wide(96, 3, 5));
    run(&mut w, 1200, [right(), right()]);
    assert_eq!(w.camera_x, 96.0 * 16.0 - VIEW_W);
    run(&mut w, 1200, [left(), left()]);
    assert_eq!(w.camera_x, 0.0);
}

#[test]
fn runner_is_stopped_at_the_screen_edge() {
    let mut w = world_from(&wide(96, 3, 5));
    settle(&mut w);
    let p1 = w.players[0].body;
    for _ in 0..600 {
        w.step([IDLE, right()]);
        assert!(on_screen(&w, 0) && on_screen(&w, 1), "left the screen: cam {}", w.camera_x);
    }
    assert_eq!(w.players[0].body, p1, "the player standing still was moved");
    let gap = centre(&w, 1) - centre(&w, 0);
    assert!((498.0..=500.001).contains(&gap), "gap {gap}");
}

#[test]
fn screen_edge_never_pulls_a_player_in() {
    let mut w = world_from(&wide(96, 3, 5));
    place(&mut w, 0, 20.0, FLOOR - PLAYER_H);
    place(&mut w, 1, 900.0, FLOOR - PLAYER_H);
    run(&mut w, 30, [IDLE, IDLE]);
    assert_eq!(w.players[0].body.x, 20.0);
    assert_eq!(w.players[1].body.x, 900.0);
    run(&mut w, 10, [left(), right()]);
    assert_eq!(w.players[0].body.x, 20.0, "moved further off screen");
    assert_eq!(w.players[1].body.x, 900.0, "moved further off screen");
    run(&mut w, 10, [right(), left()]);
    assert_eq!(w.players[0].body.x, 35.0);
    assert_eq!(w.players[1].body.x, 885.0);
}

#[test]
fn no_screen_edge_while_partner_is_dead() {
    let mut w = world_from(&wide(96, 3, 5));
    settle(&mut w);
    let x = w.players[1].body.x + 490.0;
    place(&mut w, 0, x, FLOOR - PLAYER_H);
    run(&mut w, 5, [IDLE, IDLE]);
    w.kill(1);
    let x0 = w.players[0].body.x;
    run(&mut w, 30, [right(), IDLE]);
    assert_eq!(w.players[0].body.x, x0 + 45.0);
    assert!((w.camera_x - (centre(&w, 0) - VIEW_W / 2.0)).abs() < 0.001, "camera follows the living player");
}

#[test]
fn stacked_players_cross_the_level_together() {
    let mut w = world_from(&wide(96, 3, 5));
    settle(&mut w);
    let p1 = w.players[1].body;
    place(&mut w, 0, p1.x, p1.y - PLAYER_H);
    settle(&mut w);
    run(&mut w, 1000, [IDLE, right()]);
    let (a, b) = (w.players[0].body, w.players[1].body);
    assert!((a.bottom() - b.y).abs() < 0.05 && a.overlaps_x(&b), "rider fell off");
    assert!(b.right() > 94.0 * 16.0, "carrier stopped at x={}", b.x);
}
