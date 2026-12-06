#![allow(dead_code)]

use together_home::sim::level::parse_level;
use together_home::sim::physics::{Aabb, TILE};
use together_home::sim::player::PlayerInput;
use together_home::sim::world::World;

pub const IDLE: PlayerInput = PlayerInput { left: false, right: false, jump: false };

pub fn right() -> PlayerInput {
    PlayerInput { right: true, ..IDLE }
}
pub fn left() -> PlayerInput {
    PlayerInput { left: true, ..IDLE }
}
pub fn jump() -> PlayerInput {
    PlayerInput { jump: true, ..IDLE }
}
pub fn jump_right() -> PlayerInput {
    PlayerInput { jump: true, right: true, ..IDLE }
}
pub fn jump_left() -> PlayerInput {
    PlayerInput { jump: true, left: true, ..IDLE }
}

/// Inputs for player 0 only; player 1 idles.
pub fn p0(i: PlayerInput) -> [PlayerInput; 2] {
    [i, IDLE]
}
/// Inputs for player 1 only; player 0 idles.
pub fn p1(i: PlayerInput) -> [PlayerInput; 2] {
    [IDLE, i]
}

pub fn world_from(map: &str) -> World {
    World::new(parse_level(map).expect("test map must parse"))
}

pub fn run(w: &mut World, frames: u32, inputs: [PlayerInput; 2]) {
    for _ in 0..frames {
        w.step(inputs);
    }
}

/// Lets everything settle onto the ground.
pub fn settle(w: &mut World) {
    run(w, 30, [IDLE, IDLE]);
}

/// True if `b` overlaps any solid tile (wall or closed gate).
pub fn overlaps_wall(w: &World, b: Aabb) -> bool {
    let c0 = (b.x / TILE).floor() as i32;
    let c1 = ((b.right() - 0.001) / TILE).floor() as i32;
    let r0 = (b.y / TILE).floor() as i32;
    let r1 = ((b.bottom() - 0.001) / TILE).floor() as i32;
    (r0..=r1).any(|r| (c0..=c1).any(|c| w.level.tile(c, r).is_solid()))
}

/// True if two boxes overlap by more than a hair (touching is fine).
pub fn penetrate(a: Aabb, b: Aabb) -> bool {
    const E: f32 = 0.01;
    a.x < b.right() - E && b.x < a.right() - E && a.y < b.bottom() - E && b.y < a.bottom() - E
}

/// Puts player `i` with its body's top-left at (x, y), at rest.
pub fn place(w: &mut World, i: usize, x: f32, y: f32) {
    let p = &mut w.players[i];
    p.body.x = x;
    p.body.y = y;
    p.vx = 0.0;
    p.vy = 0.0;
}
