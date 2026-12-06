#![allow(dead_code)]

use together_home::sim::level::parse_level;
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
