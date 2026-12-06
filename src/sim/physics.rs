//! Shared constants, boxes, and moving boxes against wall tiles.
//! Units: pixels and pixels per second; one step is `DT` seconds.

use super::level::{Level, Tile, SCREEN_COLS};

pub const TILE: f32 = 16.0;
pub const DT: f32 = 1.0 / 60.0;
/// Width of the visible part of a level, in pixels (one screen).
pub const VIEW_W: f32 = SCREEN_COLS as f32 * TILE;

pub const PLAYER_W: f32 = 12.0;
pub const PLAYER_H: f32 = 14.0;
pub const RUN_SPEED: f32 = 90.0;
pub const GRAVITY: f32 = 700.0;
pub const JUMP_VELOCITY: f32 = 240.0;
pub const JUMP_CUT: f32 = 0.5;
pub const MAX_FALL: f32 = 360.0;
pub const COYOTE_FRAMES: u32 = 6;
pub const JUMP_BUFFER_FRAMES: u32 = 6;
/// While a jumping partner lifts you, a jump press is remembered this long, so
/// the rider may press a little before the top (about 0.13-0.45 s after the carrier).
pub const LAUNCH_BUFFER_FRAMES: u32 = 14;

const EPS: f32 = 0.001;
/// Larger moves are split so nothing can tunnel through a tile.
const MAX_SUBSTEP: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Aabb {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Aabb {
        Aabb { x, y, w, h }
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn center_x(&self) -> f32 {
        self.x + self.w / 2.0
    }
    pub fn center_y(&self) -> f32 {
        self.y + self.h / 2.0
    }
    /// Strict: boxes that only touch edges do not overlap.
    pub fn overlaps(&self, o: &Aabb) -> bool {
        self.x < o.right() && o.x < self.right() && self.y < o.bottom() && o.y < self.bottom()
    }
    /// Horizontal spans overlap (strictly).
    pub fn overlaps_x(&self, o: &Aabb) -> bool {
        self.x < o.right() && o.x < self.right()
    }
}

fn tile_index(v: f32) -> i32 {
    (v / TILE).floor() as i32
}

fn is_wall(level: &Level, col: i32, row: i32) -> bool {
    level.tile(col, row).is_solid()
}

/// Moves `b` horizontally by `dx`, stopping flush against a wall. Returns true if blocked.
pub fn move_x(level: &Level, b: &mut Aabb, dx: f32) -> bool {
    let mut remaining = dx;
    while remaining != 0.0 {
        let step = remaining.clamp(-MAX_SUBSTEP, MAX_SUBSTEP);
        remaining -= step;
        b.x += step;
        let rows = tile_index(b.y)..=tile_index(b.bottom() - EPS);
        if step > 0.0 {
            let col = tile_index(b.right() - EPS);
            if rows.clone().any(|r| is_wall(level, col, r)) {
                b.x = col as f32 * TILE - b.w;
                return true;
            }
        } else {
            let col = tile_index(b.x);
            if rows.clone().any(|r| is_wall(level, col, r)) {
                b.x = (col + 1) as f32 * TILE;
                return true;
            }
        }
    }
    false
}

/// Moves `b` vertically by `dy`, stopping flush against a wall. Returns true if blocked.
pub fn move_y(level: &Level, b: &mut Aabb, dy: f32) -> bool {
    let mut remaining = dy;
    while remaining != 0.0 {
        let step = remaining.clamp(-MAX_SUBSTEP, MAX_SUBSTEP);
        remaining -= step;
        b.y += step;
        let cols = tile_index(b.x)..=tile_index(b.right() - EPS);
        if step > 0.0 {
            let row = tile_index(b.bottom() - EPS);
            if cols.clone().any(|c| is_wall(level, c, row)) {
                b.y = row as f32 * TILE - b.h;
                return true;
            }
        } else {
            let row = tile_index(b.y);
            if cols.clone().any(|c| is_wall(level, c, row)) {
                b.y = (row + 1) as f32 * TILE;
                return true;
            }
        }
    }
    false
}

/// Landing on a partner faster than this squashes them (just a look; nobody gets hurt).
pub const SQUASH_MIN_VY: f32 = 100.0;
pub const SQUASH_FRAMES: u32 = 12;

/// Like `overlaps`, but ignores overlaps thinner than a hair, so bodies that
/// rest exactly on each other never count as overlapping because of rounding.
pub fn penetrates(a: &Aabb, b: &Aabb) -> bool {
    const E: f32 = 0.01;
    a.x < b.right() - E && b.x < a.right() - E && a.y < b.bottom() - E && b.y < a.bottom() - E
}

pub const RESPAWN_FRAMES: u32 = 60;
/// Keys and fruit are squares of this size, centred in their tile.
pub const ITEM_SIZE: f32 = 10.0;

/// The deadly part of a spike tile: its lower half, slightly narrower than the tile.
pub fn spike_hitbox(col: i32, row: i32) -> Aabb {
    Aabb::new(col as f32 * TILE + 2.0, row as f32 * TILE + 8.0, 12.0, 8.0)
}

/// True if `b` touches the deadly part of any spike tile.
pub fn touches_spikes(level: &Level, b: &Aabb) -> bool {
    let cols = tile_index(b.x)..=tile_index(b.right() - EPS);
    (tile_index(b.y)..=tile_index(b.bottom() - EPS)).any(|row| {
        cols.clone()
            .any(|col| level.tile(col, row) == Tile::Spike && spike_hitbox(col, row).overlaps(b))
    })
}
