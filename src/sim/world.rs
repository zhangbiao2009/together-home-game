//! The whole game state for one level, advanced one fixed step at a time.

use super::level::{Level, Tile, SCREEN_COLS};
use super::mushroom::*;
use super::physics::*;
use super::player::{Player, PlayerInput};

#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub body: Aabb,
    pub spawn: Aabb,
    pub holder: Option<usize>,
    /// Dropped and falling to the ground.
    pub falling: bool,
    pub vy: f32,
    /// Used to open the door; gone.
    pub used: bool,
}

/// A checkpoint. Once both players have touched it, it lights and becomes the
/// respawn point: where both come back after a death in a level wider than
/// one screen. Touching an older flag together again makes it the respawn
/// point again (on the way back home with the key).
#[derive(Clone, Debug, PartialEq)]
pub struct Flag {
    pub tile: (usize, usize),
    /// Which players have touched it since another flag became the respawn point.
    pub touched: [bool; 2],
    pub lit: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fruit {
    pub body: Aabb,
    pub taken_by: Option<usize>,
}

/// Things that happened during the last step, for effects and sounds.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Died { player: usize, x: f32, y: f32 },
    FruitTaken { player: usize, x: f32, y: f32 },
    KeyTaken { player: usize },
    DoorOpened,
    Squashed { player: usize },
    MushroomStomped { x: f32, y: f32 },
    Jumped { player: usize },
    /// At least one gate cell opened this step.
    GateOpened,
    /// At least one gate cell closed this step.
    GateClosed,
    /// Both players have now touched a flag; `x, y` is its middle.
    CheckpointLit { x: f32, y: f32 },
    LevelComplete,
}

#[derive(Clone, Debug)]
pub struct World {
    pub level: Level,
    pub players: [Player; 2],
    /// Steps taken since the level started; stops when the level is complete.
    pub frame: u32,
    pub key: Key,
    pub door: Aabb,
    pub door_open: bool,
    pub fruits: Vec<Fruit>,
    pub mushrooms: Vec<Mushroom>,
    pub deaths: [u32; 2],
    pub fruit_count: [u32; 2],
    pub complete: bool,
    /// Trigger boxes, one per plate, in `level.plates` order.
    pub plates: Vec<Aabb>,
    pub plates_pressed: Vec<bool>,
    /// True while any plate is pressed: every gate cell wants to be open.
    pub gates_open: bool,
    /// (col, row) of every gate cell.
    pub gate_cells: Vec<(usize, usize)>,
    /// Flags, in `level.checkpoints` order.
    pub flags: Vec<Flag>,
    /// The flag both players touched most recently: the respawn point in a wide level.
    pub respawn_flag: Option<usize>,
    /// Left edge of the visible screen, in level pixels. Follows the players;
    /// always 0 in a one-screen level.
    pub camera_x: f32,
    /// Cleared at the start of every step.
    pub events: Vec<Event>,
}

/// Top-left of a body of size (w, h) standing bottom-centred in tile (col, row).
pub fn spawn_in_tile((col, row): (usize, usize), w: f32, h: f32) -> (f32, f32) {
    (col as f32 * TILE + (TILE - w) / 2.0, row as f32 * TILE + (TILE - h))
}

/// The part of a plate's tile that counts as standing on it: the bottom 3 px.
pub fn plate_box((col, row): (usize, usize)) -> Aabb {
    Aabb::new(col as f32 * TILE + 1.0, row as f32 * TILE + 13.0, 14.0, 3.0)
}

fn item_in_tile((col, row): (usize, usize)) -> Aabb {
    let inset = (TILE - ITEM_SIZE) / 2.0;
    Aabb::new(col as f32 * TILE + inset, row as f32 * TILE + inset, ITEM_SIZE, ITEM_SIZE)
}

impl World {
    pub fn new(level: Level) -> World {
        let players = [
            Player::new(spawn_in_tile(level.spawns[0], PLAYER_W, PLAYER_H)),
            Player::new(spawn_in_tile(level.spawns[1], PLAYER_W, PLAYER_H)),
        ];
        let key_box = item_in_tile(level.key);
        let (dc, dr, dw, dh) = level.door;
        let door = Aabb::new(
            dc as f32 * TILE,
            dr as f32 * TILE,
            dw as f32 * TILE,
            dh as f32 * TILE,
        );
        let fruits = level
            .fruits
            .iter()
            .map(|&at| Fruit { body: item_in_tile(at), taken_by: None })
            .collect();
        let mushrooms = level
            .mushrooms
            .iter()
            .map(|&at| Mushroom::new(spawn_in_tile(at, MUSHROOM_W, MUSHROOM_H)))
            .collect();
        let plates: Vec<Aabb> = level.plates.iter().map(|&at| plate_box(at)).collect();
        let gate_cells = (0..level.height)
            .flat_map(|r| (0..level.width).map(move |c| (c, r)))
            .filter(|&(c, r)| level.tile(c as i32, r as i32) == Tile::Gate)
            .collect();
        let flags = level.checkpoints.iter().map(|&tile| Flag { tile, touched: [false; 2], lit: false }).collect();
        let mut world = World {
            level,
            players,
            frame: 0,
            key: Key {
                body: key_box,
                spawn: key_box,
                holder: None,
                falling: false,
                vy: 0.0,
                used: false,
            },
            door,
            door_open: false,
            fruits,
            mushrooms,
            deaths: [0, 0],
            fruit_count: [0, 0],
            complete: false,
            plates_pressed: vec![false; plates.len()],
            plates,
            gates_open: false,
            gate_cells,
            flags,
            respawn_flag: None,
            camera_x: 0.0,
            events: Vec::new(),
        };
        world.update_camera();
        world
    }

    pub fn elapsed_seconds(&self) -> f32 {
        self.frame as f32 / 60.0
    }

    pub fn step(&mut self, inputs: [PlayerInput; 2]) {
        self.events.clear();
        if self.complete {
            return;
        }
        self.frame += 1;
        for p in &mut self.players {
            p.squash = p.squash.saturating_sub(1);
        }
        self.respawn_tick();
        let prev_bottoms = self.players.each_ref().map(|p| p.body.bottom());
        self.move_players(inputs);
        self.move_mushrooms();
        self.mushroom_contacts(prev_bottoms);
        self.check_hazards();
        self.update_key();
        self.collect_fruit();
        self.touch_flags();
        self.update_gates();
        self.check_door();
        self.update_camera();
    }

    /// Points the camera at the middle of the living players, kept inside the level.
    fn update_camera(&mut self) {
        let alive: Vec<f32> = self.players.iter().filter(|p| p.alive()).map(|p| p.body.center_x()).collect();
        if alive.is_empty() {
            return;
        }
        let mid = alive.iter().sum::<f32>() / alive.len() as f32;
        let max = (self.level.width as f32 * TILE - VIEW_W).max(0.0);
        self.camera_x = (mid - VIEW_W / 2.0).clamp(0.0, max);
    }

    /// Puff! After `RESPAWN_FRAMES` the player respawns at their start; in a
    /// level wider than one screen both players go back to the last lit flag
    /// instead (see `respawn_tick`). A key they were holding drops where they died.
    pub fn kill(&mut self, i: usize) {
        let p = &mut self.players[i];
        if !p.alive() {
            return;
        }
        self.deaths[i] += 1;
        self.events.push(Event::Died { player: i, x: p.body.center_x(), y: p.body.center_y() });
        p.dead_timer = RESPAWN_FRAMES;
        p.vx = 0.0;
        p.vy = 0.0;
        let center = (p.body.center_x(), p.body.center_y());
        if self.key.holder == Some(i) {
            let k = &mut self.key;
            k.holder = None;
            k.falling = true;
            k.vy = 0.0;
            k.body.x = center.0 - k.body.w / 2.0;
            k.body.y = center.1 - k.body.h / 2.0;
        }
    }

    fn respawn_tick(&mut self) {
        // In a wide level the players must stay on one screen, so both come
        // back together: a dead player alone at a far flag could not be shown.
        let together = self.level.width > SCREEN_COLS;
        let mut bring_both = false;
        for p in &mut self.players {
            if p.dead_timer == 0 {
                continue;
            }
            p.dead_timer -= 1;
            if p.dead_timer == 0 {
                if together {
                    bring_both = true;
                } else {
                    let at = p.spawn;
                    place_fresh(p, at);
                }
            }
        }
        if bring_both {
            let spots = match self.respawn_flag {
                Some(f) => {
                    let (c, r) = self.flags[f].tile;
                    [spawn_in_tile((c, r), PLAYER_W, PLAYER_H), spawn_in_tile((c + 1, r), PLAYER_W, PLAYER_H)]
                }
                None => [self.players[0].spawn, self.players[1].spawn],
            };
            for (p, at) in self.players.iter_mut().zip(spots) {
                p.dead_timer = 0;
                place_fresh(p, at);
            }
        }
    }

    /// Notes who touches each flag. Once both players have touched a flag
    /// that is not the respawn point, it lights and becomes the respawn point,
    /// and the other flags forget who touched them.
    fn touch_flags(&mut self) {
        // Compared with the respawn point as it was before this step, so the
        // old one (still touched by both) cannot take over again right away.
        let before = self.respawn_flag;
        let mut newest = None;
        for (f, flag) in self.flags.iter_mut().enumerate() {
            let (c, r) = flag.tile;
            let area = Aabb::new(c as f32 * TILE, r as f32 * TILE, TILE, TILE);
            for (i, p) in self.players.iter().enumerate() {
                if p.alive() && p.body.overlaps(&area) {
                    flag.touched[i] = true;
                }
            }
            if flag.touched == [true, true] && before != Some(f) && newest.is_none() {
                flag.lit = true;
                self.respawn_flag = Some(f);
                newest = Some(f);
                self.events.push(Event::CheckpointLit { x: area.center_x(), y: area.center_y() });
            }
        }
        if let Some(f) = newest {
            for (g, flag) in self.flags.iter_mut().enumerate() {
                if g != f {
                    flag.touched = [false; 2];
                }
            }
        }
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

        // Both alive: neither may walk off the screen (taken as it was at the start of this step).
        let edge = solid.then_some((self.camera_x, self.camera_x + VIEW_W));
        let level = &self.level;
        let events = &mut self.events;
        for i in order {
            let (me, other) = pair_mut(&mut self.players, i);
            if !me.alive() {
                continue;
            }
            if me.apply_input(inputs[i]) {
                events.push(Event::Jumped { player: i });
                if riding == Some((1 - i, i)) {
                    // Carrying someone: always a full jump, even from a quick tap.
                    me.jumping = false;
                }
            }

            // Horizontal: walls, then the partner's side; carry my rider along.
            let x0 = me.body.x;
            let dx = me.vx * DT;
            move_x(level, &mut me.body, dx);
            keep_on_screen(&mut me.body, x0, edge);
            if solid && penetrates(&me.body, &other.body) {
                me.body.x = if dx > 0.0 { other.body.x - me.body.w } else { other.body.right() };
            }
            let moved_x = me.body.x - x0;
            if riding == Some((1 - i, i)) && moved_x != 0.0 {
                let rider_x0 = other.body.x;
                move_x(level, &mut other.body, moved_x);
                keep_on_screen(&mut other.body, rider_x0, edge);
            }

            // Vertical: walls, then land on the partner's head or push them up.
            let vy = me.vy;
            let dy = vy * DT;
            let blocked = move_y(level, &mut me.body, dy);
            let mut landed = blocked && dy > 0.0;
            if blocked {
                me.vy = 0.0;
            }
            if landed {
                me.lifted = false;
            }
            if solid && penetrates(&me.body, &other.body) {
                if dy > 0.0 {
                    me.body.y = other.body.y - me.body.h;
                    me.vy = 0.0;
                    landed = true;
                    if vy > SQUASH_MIN_VY {
                        other.squash = SQUASH_FRAMES;
                        events.push(Event::Squashed { player: 1 - i });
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
                        other.lifted = true;
                    }
                }
            }
            me.on_ground = landed;
        }
    }

    fn move_mushrooms(&mut self) {
        let level = &self.level;
        self.mushrooms.retain_mut(|m| {
            if m.alive() {
                m.walk(level);
                true
            } else {
                m.squashed -= 1;
                m.squashed > 0
            }
        });
    }

    /// Falling onto a mushroom from above stomps it and bounces you up;
    /// any other touch is a puff.
    fn mushroom_contacts(&mut self, prev_bottoms: [f32; 2]) {
        // Judge stomps by how each player was moving before any bounce this
        // step, so landing on two mushrooms at once squashes both.
        let falling = self.players.each_ref().map(|p| p.vy > 0.0);
        let mut to_kill = Vec::new();
        for m in self.mushrooms.iter_mut().filter(|m| m.alive()) {
            for (i, p) in self.players.iter_mut().enumerate() {
                if !p.alive() || !p.body.overlaps(&m.body) {
                    continue;
                }
                if falling[i] && prev_bottoms[i] <= m.body.y + 2.0 {
                    m.squashed = MUSHROOM_SQUASH_FRAMES;
                    p.vy = -STOMP_BOUNCE;
                    p.on_ground = false;
                    p.jumping = false;
                    self.events.push(Event::MushroomStomped {
                        x: m.body.center_x(),
                        y: m.body.center_y(),
                    });
                    break;
                }
                to_kill.push(i);
            }
        }
        for i in to_kill {
            self.kill(i);
        }
    }

    fn check_hazards(&mut self) {
        let bottom = self.level.height as f32 * TILE;
        for i in 0..2 {
            let p = &self.players[i];
            if p.alive() && (p.body.y > bottom || touches_spikes(&self.level, &p.body)) {
                self.kill(i);
            }
        }
    }

    fn update_key(&mut self) {
        if self.key.used {
            return;
        }
        if self.key.holder.is_none() {
            let k = &mut self.key;
            if !k.falling && k.body != k.spawn {
                // A dropped key that landed starts falling again if the floor
                // under it goes away (a trapdoor opening).
                let mut probe = k.body;
                if !move_y(&self.level, &mut probe, 1.0) {
                    k.falling = true;
                }
            }
            if k.falling {
                k.vy = (k.vy + GRAVITY * DT).min(MAX_FALL);
                if move_y(&self.level, &mut k.body, k.vy * DT) {
                    k.falling = false;
                    k.vy = 0.0;
                }
            }
            let lost = k.body.y > self.level.height as f32 * TILE
                || touches_spikes(&self.level, &k.body);
            if lost {
                k.body = k.spawn;
                k.falling = false;
                k.vy = 0.0;
            }
            if let Some(i) = (0..2).find(|&i| {
                let p = &self.players[i];
                p.alive() && p.body.overlaps(&self.key.body)
            }) {
                self.key.holder = Some(i);
                self.key.falling = false;
                self.events.push(Event::KeyTaken { player: i });
            }
        }
        if let Some(h) = self.key.holder {
            let p = self.players[h].body;
            let k = &mut self.key;
            k.body.x = p.center_x() - k.body.w / 2.0;
            k.body.y = p.y - 4.0 - k.body.h;
        }
    }

    fn collect_fruit(&mut self) {
        for fruit in self.fruits.iter_mut().filter(|f| f.taken_by.is_none()) {
            if let Some(i) = (0..2).find(|&i| {
                let p = &self.players[i];
                p.alive() && p.body.overlaps(&fruit.body)
            }) {
                fruit.taken_by = Some(i);
                self.fruit_count[i] += 1;
                self.events.push(Event::FruitTaken {
                    player: i,
                    x: fruit.body.center_x(),
                    y: fruit.body.center_y(),
                });
            }
        }
    }

    fn check_door(&mut self) {
        if !self.door_open {
            if let Some(h) = self.key.holder {
                if self.players[h].body.overlaps(&self.door) {
                    self.door_open = true;
                    self.key.used = true;
                    self.key.holder = None;
                    self.events.push(Event::DoorOpened);
                }
            }
        }
        let door = self.door;
        let inside = |p: &Player| {
            let c = p.body.center_x();
            p.alive()
                && c >= door.x
                && c <= door.right()
                && p.body.y >= door.y - 0.01
                && p.body.bottom() <= door.bottom() + 0.01
        };
        if self.door_open && self.players.iter().all(inside) {
            self.complete = true;
            self.events.push(Event::LevelComplete);
        }
    }

    /// Plates are pressed by living players and mushrooms. Any pressed plate
    /// opens every gate cell; a cell closes again only once nothing (player,
    /// mushroom or dropped key) is inside it.
    fn update_gates(&mut self) {
        if self.gate_cells.is_empty() && self.plates.is_empty() {
            return;
        }
        let mut bodies: Vec<Aabb> = self.players.iter().filter(|p| p.alive()).map(|p| p.body).collect();
        bodies.extend(self.mushrooms.iter().filter(|m| m.alive()).map(|m| m.body));
        for (pressed, plate) in self.plates_pressed.iter_mut().zip(&self.plates) {
            *pressed = bodies.iter().any(|b| b.overlaps(plate));
        }
        self.gates_open = self.plates_pressed.iter().any(|&p| p);
        if !self.key.used && self.key.holder.is_none() {
            bodies.push(self.key.body);
        }
        let (mut opened, mut closed) = (false, false);
        let width = self.level.width;
        for &(c, r) in &self.gate_cells {
            let tile = &mut self.level.tiles[r * width + c];
            if self.gates_open && *tile == Tile::Gate {
                *tile = Tile::GateOpen;
                opened = true;
            } else if !self.gates_open && *tile == Tile::GateOpen {
                let cell = Aabb::new(c as f32 * TILE, r as f32 * TILE, TILE, TILE);
                if !bodies.iter().any(|b| b.overlaps(&cell)) {
                    *tile = Tile::Gate;
                    closed = true;
                }
            }
        }
        if opened {
            self.events.push(Event::GateOpened);
        }
        if closed {
            self.events.push(Event::GateClosed);
        }
    }
}

/// Puts a player at `at` (top-left), alive, standing still, with a fresh jump state.
fn place_fresh(p: &mut Player, at: (f32, f32)) {
    p.body.x = at.0;
    p.body.y = at.1;
    p.vx = 0.0;
    p.vy = 0.0;
    p.on_ground = false;
    p.jumping = false;
    p.lifted = false;
    p.coyote = 0;
    p.jump_buffer = 0;
    p.squash = 0;
}

/// Stops a body that moved from `x0` at the screen edges `(left, right)`.
/// Only movement outward is stopped: a body already off the screen is never
/// pulled in (that could put it inside a wall), it just cannot go further out.
fn keep_on_screen(b: &mut Aabb, x0: f32, edge: Option<(f32, f32)>) {
    if let Some((left, right)) = edge {
        b.x = b.x.clamp(left.min(x0), (right - b.w).max(x0));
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
