//! A player: input handling, run and jump. Collision lives in `world.rs`.

use super::physics::*;

/// Held keys for one player for one step. Edges (just pressed) are derived inside the sim.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct PlayerInput {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub body: Aabb,
    pub vx: f32,
    pub vy: f32,
    pub on_ground: bool,
    /// 1 = facing right, -1 = facing left.
    pub facing: i8,
    pub prev_jump: bool,
    pub coyote: u32,
    pub jump_buffer: u32,
    /// True while rising from a jump the player started (so releasing jump cuts it short).
    pub jumping: bool,
    /// Pushed up by a jumping partner, and not yet jumped or back on the ground.
    /// Jump presses are remembered longer and the next jump cannot be cut short.
    pub lifted: bool,
    /// 0 = alive; otherwise frames until respawn.
    pub dead_timer: u32,
    /// Frames left of the "squashed" look after someone landed on this player's head.
    pub squash: u32,
    /// Top-left of the body at the level start.
    pub spawn: (f32, f32),
}

impl Player {
    pub fn new(spawn: (f32, f32)) -> Player {
        Player {
            body: Aabb::new(spawn.0, spawn.1, PLAYER_W, PLAYER_H),
            vx: 0.0,
            vy: 0.0,
            on_ground: false,
            facing: 1,
            prev_jump: false,
            coyote: 0,
            jump_buffer: 0,
            jumping: false,
            lifted: false,
            dead_timer: 0,
            squash: 0,
            spawn,
        }
    }

    pub fn alive(&self) -> bool {
        self.dead_timer == 0
    }

    /// Turns this step's input into velocities: run, coyote time, jump buffer,
    /// jump, short-hop cut, gravity. Uses `on_ground` from the previous step.
    /// Returns true when a jump starts this step.
    pub fn apply_input(&mut self, input: PlayerInput) -> bool {
        let pressed = input.jump && !self.prev_jump;
        self.prev_jump = input.jump;

        let dir = input.right as i8 - input.left as i8;
        self.vx = RUN_SPEED * dir as f32;
        if dir != 0 {
            self.facing = dir;
        }

        self.coyote = if self.on_ground { COYOTE_FRAMES } else { self.coyote.saturating_sub(1) };
        let buffer = if self.lifted { LAUNCH_BUFFER_FRAMES } else { JUMP_BUFFER_FRAMES };
        self.jump_buffer = if pressed { buffer } else { self.jump_buffer.saturating_sub(1) };

        let jumped = self.jump_buffer > 0 && self.coyote > 0;
        if jumped {
            self.vy = -JUMP_VELOCITY;
            self.jump_buffer = 0;
            self.coyote = 0;
            // A launch always goes full height, even from a quick tap.
            self.jumping = !self.lifted;
            self.lifted = false;
            self.on_ground = false;
        }
        if self.jumping && !input.jump && self.vy < 0.0 {
            self.vy *= JUMP_CUT;
            self.jumping = false;
        }
        if self.vy >= 0.0 {
            self.jumping = false;
        }
        self.vy = (self.vy + GRAVITY * DT).min(MAX_FALL);
        jumped
    }
}
