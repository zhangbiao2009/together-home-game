//! The whole game state for one level, advanced one fixed step at a time.

use super::level::Level;
use super::physics::*;
use super::player::{Player, PlayerInput};

#[derive(Clone, Debug)]
pub struct World {
    pub level: Level,
    pub players: [Player; 2],
    /// Steps taken since the level started.
    pub frame: u32,
}

/// Top-left of a body of size (w, h) standing bottom-centred in tile (col, row).
pub fn spawn_in_tile((col, row): (usize, usize), w: f32, h: f32) -> (f32, f32) {
    (col as f32 * TILE + (TILE - w) / 2.0, row as f32 * TILE + (TILE - h))
}

impl World {
    pub fn new(level: Level) -> World {
        let players = [
            Player::new(spawn_in_tile(level.spawns[0], PLAYER_W, PLAYER_H)),
            Player::new(spawn_in_tile(level.spawns[1], PLAYER_W, PLAYER_H)),
        ];
        World { level, players, frame: 0 }
    }

    pub fn step(&mut self, inputs: [PlayerInput; 2]) {
        self.frame += 1;
        for (p, input) in self.players.iter_mut().zip(inputs) {
            p.apply_input(input);
            move_x(&self.level, &mut p.body, p.vx * DT);
            let dy = p.vy * DT;
            let blocked = move_y(&self.level, &mut p.body, dy);
            p.on_ground = blocked && dy > 0.0;
            if blocked {
                p.vy = 0.0;
            }
        }
    }
}
