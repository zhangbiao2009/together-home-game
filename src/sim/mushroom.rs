//! Slow walking mushrooms: stomp them from above, don't touch them from the side.

use super::level::{Level, Tile};
use super::physics::*;

pub const MUSHROOM_W: f32 = 14.0;
pub const MUSHROOM_H: f32 = 10.0;
pub const MUSHROOM_SPEED: f32 = 24.0;
pub const STOMP_BOUNCE: f32 = 200.0;
pub const MUSHROOM_SQUASH_FRAMES: u32 = 20;

#[derive(Clone, Debug, PartialEq)]
pub struct Mushroom {
    pub body: Aabb,
    /// -1 = walking left, 1 = walking right.
    pub dir: f32,
    pub vy: f32,
    /// 0 = alive; otherwise frames left before the flattened mushroom disappears.
    pub squashed: u32,
}

impl Mushroom {
    pub fn new(top_left: (f32, f32)) -> Mushroom {
        Mushroom {
            body: Aabb::new(top_left.0, top_left.1, MUSHROOM_W, MUSHROOM_H),
            dir: -1.0,
            vy: 0.0,
            squashed: 0,
        }
    }

    pub fn alive(&self) -> bool {
        self.squashed == 0
    }

    /// Falls, walks, and turns around at walls and at the edge of the ground.
    pub fn walk(&mut self, level: &Level) {
        self.vy = (self.vy + GRAVITY * DT).min(MAX_FALL);
        let dy = self.vy * DT;
        let blocked_y = move_y(level, &mut self.body, dy);
        let on_ground = blocked_y && dy > 0.0;
        if blocked_y {
            self.vy = 0.0;
        }
        if move_x(level, &mut self.body, self.dir * MUSHROOM_SPEED * DT) {
            self.dir = -self.dir;
        } else if on_ground {
            let probe_x = if self.dir > 0.0 { self.body.right() + 1.0 } else { self.body.x - 1.0 };
            let col = (probe_x / TILE).floor() as i32;
            let row = ((self.body.bottom() + 1.0) / TILE).floor() as i32;
            if level.tile(col, row) != Tile::Wall {
                self.dir = -self.dir;
            }
        }
    }
}
