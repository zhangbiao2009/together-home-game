//! Drawing: the world is drawn into a small 512x288 picture that is scaled up
//! by whole numbers (crisp pixels). Text is drawn afterwards at screen
//! resolution so it stays readable.

use macroquad::prelude::*;
use together_home::sim::level::Tile;
use together_home::sim::mushroom::Mushroom;
use together_home::sim::physics::{self, Aabb, TILE};
use together_home::sim::world::{Event, Flag, World};
use together_home::util::pixel_scale;

pub const VIEW_W: f32 = physics::VIEW_W;
pub const VIEW_H: f32 = 288.0;

pub const PLAYER_COLORS: [Color; 2] = [Color::from_hex(0xF28C28), Color::from_hex(0x3BB5C4)];
pub const TEXT: Color = Color::from_hex(0xF4F1E8);
pub const DIM: Color = Color::from_hex(0x8899AA);
pub const GOLD: Color = Color::from_hex(0xFFD34D);

const BG: Color = Color::from_hex(0x1D2B3A);
const BG_DEEP: Color = Color::from_hex(0x16222F);
const WALL: Color = Color::from_hex(0x5B6B7A);
const WALL_TOP: Color = Color::from_hex(0x8A9BAA);
const WALL_DARK: Color = Color::from_hex(0x46525E);
const SPIKE: Color = Color::from_hex(0xD0D6DC);
const DOOR: Color = Color::from_hex(0x8B5A2B);
const DOOR_DARK: Color = Color::from_hex(0x5E3A1A);
const DOORWAY: Color = Color::from_hex(0x0B0F14);
const FRUIT: Color = Color::from_hex(0xE2443B);
const LEAF: Color = Color::from_hex(0x4CAF50);
const CAP: Color = Color::from_hex(0xD94141);
const STEM: Color = Color::from_hex(0xF2DEB8);
const EYE: Color = Color::from_hex(0xFFFFFF);
const PUPIL: Color = Color::from_hex(0x1A1A1A);
const BARS: Color = Color::from_hex(0xAEB8C2);
const BARS_DARK: Color = Color::from_hex(0x6E7A86);
const PLATE_BASE: Color = Color::from_hex(0x3A4652);
const PLATE_UP: Color = Color::from_hex(0xD9534F);
const PLATE_UP_TOP: Color = Color::from_hex(0xF08A80);
const PLATE_DOWN: Color = Color::from_hex(0x6CD47E);

pub enum Align {
    Left,
    Center,
    Right,
}

/// Where the scaled picture landed on the real screen.
pub struct Screen {
    pub scale: f32,
    pub ox: f32,
    pub oy: f32,
}

impl Screen {
    /// Text at logical position (x, y) = its top edge, `size` in logical pixels.
    pub fn text(&self, s: &str, x: f32, y: f32, size: f32, color: Color, align: Align) {
        let fs = (size * self.scale).round().max(1.0) as u16;
        let dims = measure_text(s, None, fs, 1.0);
        let shift = match align {
            Align::Left => 0.0,
            Align::Center => dims.width / 2.0,
            Align::Right => dims.width,
        };
        let left = self.ox + x * self.scale - shift;
        let baseline = self.oy + y * self.scale + dims.offset_y;
        draw_text(s, left.round(), baseline.round(), fs as f32, color);
    }

    /// A rectangle in logical coordinates, drawn at screen resolution (for overlays).
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        draw_rectangle(
            self.ox + x * self.scale,
            self.oy + y * self.scale,
            w * self.scale,
            h * self.scale,
            color,
        );
    }
}

/// How a burst of particles looks.
struct Burst {
    count: usize,
    speed: f32,
    size: f32,
    life: f32,
    color: Color,
}

const PUFF: Burst = Burst { count: 10, speed: 45.0, size: 3.0, life: 0.45, color: SPIKE };
const SPARKLE: Burst = Burst { count: 6, speed: 35.0, size: 1.5, life: 0.35, color: GOLD };
const SPLAT: Burst = Burst { count: 6, speed: 30.0, size: 2.0, life: 0.3, color: STEM };

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    size: f32,
    color: Color,
}

pub struct Renderer {
    target: RenderTarget,
    camera: Camera2D,
    particles: Vec<Particle>,
}

impl Renderer {
    pub fn new() -> Renderer {
        let target = render_target(VIEW_W as u32, VIEW_H as u32);
        target.texture.set_filter(FilterMode::Nearest);
        let camera = Camera2D {
            target: vec2(VIEW_W / 2.0, VIEW_H / 2.0),
            zoom: vec2(2.0 / VIEW_W, 2.0 / VIEW_H),
            render_target: Some(target.clone()),
            ..Default::default()
        };
        Renderer { target, camera, particles: Vec::new() }
    }

    pub fn clear_effects(&mut self) {
        self.particles.clear();
    }

    /// Turns sim events into puffs and sparkles.
    pub fn absorb(&mut self, events: &[Event]) {
        for e in events {
            match *e {
                Event::Died { x, y, .. } => self.burst(x, y, &PUFF),
                Event::FruitTaken { x, y, .. } | Event::CheckpointLit { x, y } => self.burst(x, y, &SPARKLE),
                Event::MushroomStomped { x, y } => self.burst(x, y, &SPLAT),
                Event::DoorOpened
                | Event::KeyTaken { .. }
                | Event::Squashed { .. }
                | Event::Jumped { .. }
                | Event::GateOpened
                | Event::GateClosed
                | Event::LevelComplete => {}
            }
        }
    }

    fn burst(&mut self, x: f32, y: f32, b: &Burst) {
        for k in 0..b.count {
            let a = k as f32 / b.count as f32 * std::f32::consts::TAU + rand::gen_range(-0.3, 0.3);
            let s = b.speed * rand::gen_range(0.6, 1.2);
            self.particles.push(Particle {
                x,
                y,
                vx: a.cos() * s,
                vy: a.sin() * s,
                age: 0.0,
                life: b.life,
                size: b.size,
                color: b.color,
            });
        }
    }

    /// Starts drawing into the small picture, showing the level from `cam_x`
    /// (whole pixels, so the picture never shimmers while scrolling).
    pub fn begin(&mut self, cam_x: f32) {
        self.camera.target = vec2(VIEW_W / 2.0 + cam_x.round(), VIEW_H / 2.0);
        set_camera(&self.camera);
        clear_background(BG);
    }

    pub fn draw_world(&mut self, w: &World, dt: f32) {
        let t = get_time() as f32;
        let lvl = &w.level;
        let first = (w.camera_x / TILE).floor() as i32;
        let cols = first.max(0)..(first + VIEW_W as i32 / TILE as i32 + 2).min(lvl.width as i32);
        for row in 0..lvl.height as i32 {
            for col in cols.clone() {
                let (x, y) = (col as f32 * TILE, row as f32 * TILE);
                match lvl.tile(col, row) {
                    Tile::Wall => {
                        let open_above = lvl.tile(col, row - 1) != Tile::Wall;
                        draw_wall(x, y, open_above);
                    }
                    Tile::Spike => draw_spikes(x, y),
                    Tile::Gate => draw_gate(x, y),
                    Tile::GateOpen => draw_gate_open(x, y),
                    Tile::Empty => {}
                }
            }
        }
        for (plate, &pressed) in w.plates.iter().zip(&w.plates_pressed) {
            draw_plate(plate.x - 1.0, plate.y - 13.0, pressed);
        }
        for f in &w.flags {
            draw_flag(f);
        }
        draw_door(w.door, w.door_open);
        for f in w.fruits.iter().filter(|f| f.taken_by.is_none()) {
            let bob = (t * 3.0 + f.body.x * 0.1).sin().round();
            draw_fruit(f.body.x, f.body.y + bob);
        }
        for m in &w.mushrooms {
            draw_mushroom(m);
        }
        for (i, p) in w.players.iter().enumerate() {
            if p.alive() {
                let (bw, bh) = if p.squash > 0 { (p.body.w + 4.0, p.body.h - 5.0) } else { (p.body.w, p.body.h) };
                let x = p.body.center_x() - bw / 2.0;
                let y = p.body.bottom() - bh;
                draw_character(i, x, y, bw, bh, p.facing);
            }
        }
        if !w.key.used {
            let k = w.key.body;
            let resting = w.key.holder.is_none() && !w.key.falling;
            let bob = if resting { (t * 3.0).sin().round() } else { 0.0 };
            draw_key(k.x, k.y + bob);
        }
        self.draw_particles(dt);
    }

    fn draw_particles(&mut self, dt: f32) {
        for p in &mut self.particles {
            p.age += dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vx *= 0.92;
            p.vy *= 0.92;
        }
        self.particles.retain(|p| p.age < p.life);
        for p in &self.particles {
            let k = 1.0 - p.age / p.life;
            let mut c = p.color;
            c.a = k;
            let s = (p.size * (0.5 + k * 0.5)).max(1.0);
            draw_rectangle((p.x - s / 2.0).round(), (p.y - s / 2.0).round(), s, s, c);
        }
    }

    /// A little scene behind the title and end screens.
    pub fn draw_title_scene(&self) {
        let t = get_time() as f32;
        draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H / 2.0, BG_DEEP);
        for i in 0..VIEW_W as i32 / 16 {
            draw_wall(i as f32 * 16.0, VIEW_H - 32.0, true);
            draw_wall(i as f32 * 16.0, VIEW_H - 16.0, false);
        }
        draw_door(Aabb::new(400.0, VIEW_H - 64.0, 32.0, 32.0), true);
        let hop = ((t * 4.0).sin().max(0.0) * 6.0).round();
        draw_character(0, 96.0, VIEW_H - 46.0 - hop, 12.0, 14.0, 1);
        draw_character(1, 116.0, VIEW_H - 46.0, 12.0, 14.0, -1);
        draw_key(160.0, VIEW_H - 50.0 + (t * 3.0).sin().round());
    }

    /// Shows the small picture scaled up; returns where it landed, for text.
    pub fn present(&self) -> Screen {
        set_default_camera();
        clear_background(BLACK);
        let scale = pixel_scale(screen_width(), screen_height(), VIEW_W, VIEW_H);
        let (w, h) = (VIEW_W * scale, VIEW_H * scale);
        let ox = ((screen_width() - w) / 2.0).floor();
        let oy = ((screen_height() - h) / 2.0).floor();
        draw_texture_ex(
            &self.target.texture,
            ox,
            oy,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() },
        );
        Screen { scale, ox, oy }
    }
}

fn draw_wall(x: f32, y: f32, open_above: bool) {
    draw_rectangle(x, y, TILE, TILE, WALL);
    draw_rectangle(x, y + TILE - 1.0, TILE, 1.0, WALL_DARK);
    draw_rectangle(x + TILE - 1.0, y, 1.0, TILE, WALL_DARK);
    if open_above {
        draw_rectangle(x, y, TILE, 2.0, WALL_TOP);
    }
}

/// A closed gate cell: steel bars with crossbars.
fn draw_gate(x: f32, y: f32) {
    draw_rectangle(x, y + 2.0, TILE, 2.0, BARS_DARK);
    draw_rectangle(x, y + 11.0, TILE, 2.0, BARS_DARK);
    for k in 0..3 {
        let bx = x + 2.0 + k as f32 * 5.0;
        draw_rectangle(bx, y, 2.0, TILE, BARS);
        draw_rectangle(bx + 1.0, y, 1.0, TILE, BARS_DARK);
    }
}

/// An open gate cell: just a faint outline so players can see where it is.
fn draw_gate_open(x: f32, y: f32) {
    let c = Color::new(BARS.r, BARS.g, BARS.b, 0.22);
    draw_rectangle(x, y, TILE, 1.0, c);
    draw_rectangle(x, y + TILE - 1.0, TILE, 1.0, c);
    draw_rectangle(x, y + 1.0, 1.0, TILE - 2.0, c);
    draw_rectangle(x + TILE - 1.0, y + 1.0, 1.0, TILE - 2.0, c);
}

/// A plate in the tile at (x, y): a red button that sinks and turns green
/// while something stands on it.
fn draw_plate(x: f32, y: f32, pressed: bool) {
    draw_rectangle(x, y + TILE - 1.0, TILE, 1.0, PLATE_BASE);
    if pressed {
        draw_rectangle(x + 1.0, y + TILE - 3.0, TILE - 2.0, 2.0, PLATE_DOWN);
    } else {
        draw_rectangle(x + 2.0, y + TILE - 4.0, TILE - 4.0, 3.0, PLATE_UP);
        draw_rectangle(x + 3.0, y + TILE - 4.0, TILE - 6.0, 1.0, PLATE_UP_TOP);
    }
}

fn draw_spikes(x: f32, y: f32) {
    for k in 0..3 {
        let l = x + 2.0 + k as f32 * 4.0;
        draw_triangle(
            vec2(l, y + TILE),
            vec2(l + 4.0, y + TILE),
            vec2(l + 2.0, y + 8.0),
            SPIKE,
        );
    }
}

fn draw_door(d: Aabb, open: bool) {
    draw_rectangle(d.x, d.y, d.w, d.h, DOOR_DARK);
    if open {
        draw_rectangle(d.x + 3.0, d.y + 3.0, d.w - 6.0, d.h - 3.0, DOORWAY);
        return;
    }
    draw_rectangle(d.x + 2.0, d.y + 2.0, d.w - 4.0, d.h - 2.0, DOOR);
    let mut px = d.x + 8.0;
    while px < d.right() - 4.0 {
        draw_rectangle(px, d.y + 2.0, 1.0, d.h - 2.0, DOOR_DARK);
        px += 8.0;
    }
    let (cx, cy) = (d.center_x(), d.center_y());
    draw_circle(cx, cy - 2.0, 3.0, GOLD);
    draw_rectangle(cx - 1.0, cy - 2.0, 2.0, 5.0, DOORWAY);
}

/// A flag on a pole: grey until lit, gold once lit. The two dots at its foot
/// show who has touched it, in each player's colour.
fn draw_flag(f: &Flag) {
    let (x, y) = (f.tile.0 as f32 * TILE, f.tile.1 as f32 * TILE);
    draw_rectangle(x + 3.0, y + 1.0, 1.0, 15.0, WALL_TOP);
    let cloth = if f.lit { GOLD } else { DIM };
    draw_rectangle(x + 4.0, y + 2.0, 8.0, 5.0, cloth);
    draw_rectangle(x + 4.0, y + 7.0, 5.0, 1.0, cloth);
    for (i, &touched) in f.touched.iter().enumerate() {
        let c = if touched { PLAYER_COLORS[i] } else { WALL_DARK };
        draw_rectangle(x + 7.0 + i as f32 * 4.0, y + 13.0, 2.0, 2.0, c);
    }
}

fn draw_key(x: f32, y: f32) {
    let (x, y) = (x.round(), y.round());
    draw_rectangle(x, y + 2.0, 5.0, 5.0, GOLD);
    draw_rectangle(x + 2.0, y + 4.0, 1.0, 1.0, BG);
    draw_rectangle(x + 5.0, y + 4.0, 5.0, 2.0, GOLD);
    draw_rectangle(x + 7.0, y + 6.0, 1.0, 2.0, GOLD);
    draw_rectangle(x + 9.0, y + 6.0, 1.0, 2.0, GOLD);
}

fn draw_fruit(x: f32, y: f32) {
    draw_circle(x + 5.0, y + 6.0, 4.0, FRUIT);
    draw_rectangle(x + 4.0, y + 1.0, 1.0, 2.0, DOOR_DARK);
    draw_rectangle(x + 5.0, y, 2.0, 2.0, LEAF);
}

fn draw_mushroom(m: &Mushroom) {
    let (x, y) = (m.body.x.round(), m.body.y.round());
    if !m.alive() {
        draw_rectangle(x - 1.0, y + 6.0, 16.0, 3.0, CAP);
        draw_rectangle(x + 2.0, y + 9.0, 10.0, 1.0, STEM);
        return;
    }
    draw_rectangle(x + 3.0, y, 8.0, 1.0, CAP);
    draw_rectangle(x + 1.0, y + 1.0, 12.0, 1.0, CAP);
    draw_rectangle(x, y + 2.0, 14.0, 4.0, CAP);
    draw_rectangle(x + 3.0, y + 2.0, 2.0, 2.0, EYE);
    draw_rectangle(x + 9.0, y + 3.0, 2.0, 2.0, EYE);
    draw_rectangle(x + 3.0, y + 6.0, 8.0, 4.0, STEM);
    let look = if m.dir > 0.0 { 1.0 } else { 0.0 };
    draw_rectangle(x + 5.0 + look, y + 7.0, 1.0, 2.0, PUPIL);
    draw_rectangle(x + 8.0 + look, y + 7.0, 1.0, 2.0, PUPIL);
}

/// Player 0 has pointy fox ears, player 1 long bunny ears.
fn draw_character(i: usize, x: f32, y: f32, w: f32, h: f32, facing: i8) {
    let (x, y) = (x.round(), y.round());
    let color = PLAYER_COLORS[i];
    if i == 0 {
        draw_triangle(vec2(x, y), vec2(x + 4.0, y), vec2(x + 1.0, y - 3.0), color);
        draw_triangle(vec2(x + w - 4.0, y), vec2(x + w, y), vec2(x + w - 1.0, y - 3.0), color);
    } else {
        draw_rectangle(x + 2.0, y - 4.0, 2.0, 4.0, color);
        draw_rectangle(x + w - 4.0, y - 4.0, 2.0, 4.0, color);
    }
    draw_rectangle(x, y, w, h, color);
    let f = facing as f32;
    let ey = y + if h < 12.0 { 2.0 } else { 4.0 };
    let ex = (x + w / 2.0 + f * 1.5).round();
    for eye_x in [ex - 3.0, ex + 1.0] {
        draw_rectangle(eye_x, ey, 2.0, 3.0, EYE);
        draw_rectangle(eye_x + if f > 0.0 { 1.0 } else { 0.0 }, ey + 1.0, 1.0, 2.0, PUPIL);
    }
}
