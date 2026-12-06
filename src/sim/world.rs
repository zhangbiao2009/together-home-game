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
        for p in &mut self.players {
            p.squash = p.squash.saturating_sub(1);
        }
        self.move_players(inputs);
    }

    /// Players are solid to each other: they block, stand on heads, carry and
    /// launch riders. Players that overlap (after a respawn) ignore each other
    /// until they separate.
    fn move_players(&mut self, inputs: [PlayerInput; 2]) {
        let [a, b] = &self.players;
        let solid = a.alive() && b.alive() && !penetrates(&a.body, &b.body);
        // (rider, carrier)
        let riding = if !solid {
            None
        } else if rides(a, b) {
            Some((0, 1))
        } else if rides(b, a) {
            Some((1, 0))
        } else {
            None
        };
        let order = match riding {
            Some((rider, carrier)) => [carrier, rider],
            None => [0, 1],
        };

        let level = &self.level;
        for i in order {
            let (me, other) = pair_mut(&mut self.players, i);
            if !me.alive() {
                continue;
            }
            me.apply_input(inputs[i]);

            // Horizontal: walls, then the partner's side; carry my rider along.
            let x0 = me.body.x;
            let dx = me.vx * DT;
            move_x(level, &mut me.body, dx);
            if solid && penetrates(&me.body, &other.body) {
                me.body.x = if dx > 0.0 { other.body.x - me.body.w } else { other.body.right() };
            }
            let moved_x = me.body.x - x0;
            if riding == Some((1 - i, i)) && moved_x != 0.0 {
                move_x(level, &mut other.body, moved_x);
            }

            // Vertical: walls, then land on the partner's head or push them up.
            let vy = me.vy;
            let dy = vy * DT;
            let blocked = move_y(level, &mut me.body, dy);
            let mut landed = blocked && dy > 0.0;
            if blocked {
                me.vy = 0.0;
            }
            if solid && penetrates(&me.body, &other.body) {
                if dy > 0.0 {
                    me.body.y = other.body.y - me.body.h;
                    me.vy = 0.0;
                    landed = true;
                    if vy > SQUASH_MIN_VY {
                        other.squash = SQUASH_FRAMES;
                    }
                } else if dy < 0.0 {
                    let need = other.body.bottom() - me.body.y;
                    let before = other.body.y;
                    move_y(level, &mut other.body, -need);
                    let pushed = before - other.body.y;
                    if pushed < need - 0.001 {
                        // Partner hit the ceiling: I stop right under them.
                        me.body.y = other.body.bottom();
                        me.vy = 0.0;
                        other.vy = other.vy.max(0.0);
                    } else {
                        // Launch: the partner keeps my upward speed.
                        other.vy = other.vy.min(vy);
                        other.on_ground = false;
                    }
                }
            }
            me.on_ground = landed;
        }
    }
}

/// `j` stands on `i`'s head.
fn rides(j: &Player, i: &Player) -> bool {
    (j.body.bottom() - i.body.y).abs() < 0.05 && j.body.overlaps_x(&i.body) && j.vy >= 0.0
}

fn pair_mut(players: &mut [Player; 2], i: usize) -> (&mut Player, &mut Player) {
    let (a, b) = players.split_at_mut(1);
    if i == 0 {
        (&mut a[0], &mut b[0])
    } else {
        (&mut b[0], &mut a[0])
    }
}
