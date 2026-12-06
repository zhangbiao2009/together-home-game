//! Together Home: window, screens, keyboard and the fixed 60 Hz game clock.

mod audio;
mod render;

use audio::Audio;
use macroquad::prelude::*;
use render::{Align, Renderer, Screen, DIM, GOLD, PLAYER_COLORS, TEXT, VIEW_H, VIEW_W};
use together_home::sim::level::{parse_playable, Level};
use together_home::sim::physics::DT;
use together_home::sim::player::PlayerInput;
use together_home::sim::world::World;
use together_home::util::{format_time, level_files};

/// After a hitch, catch up at most this many steps per drawn frame.
const MAX_STEPS_PER_FRAME: u32 = 4;

fn window_conf() -> Conf {
    Conf {
        window_title: "Together Home".to_owned(),
        window_width: 1024,
        window_height: 576,
        window_resizable: true,
        high_dpi: false,
        ..Default::default()
    }
}

enum Scene {
    Title,
    Playing,
    LevelClear,
    Finished,
    Error(String),
}

struct Game {
    levels: Vec<Level>,
    current: usize,
    world: Option<World>,
    scene: Scene,
    acc: f32,
    audio: Audio,
}

async fn load_levels() -> Result<Vec<Level>, String> {
    let index = load_string("levels/index.txt")
        .await
        .map_err(|e| format!("levels/index.txt: {e}"))?;
    let files = level_files(&index);
    if files.is_empty() {
        return Err("levels/index.txt does not list any levels".to_owned());
    }
    let mut levels = Vec::new();
    for file in files {
        let path = format!("levels/{file}");
        let text = load_string(&path).await.map_err(|e| format!("{path}: {e}"))?;
        levels.push(parse_playable(&text).map_err(|e| format!("{path}: {e}"))?);
    }
    Ok(levels)
}

fn read_inputs() -> [PlayerInput; 2] {
    [
        PlayerInput {
            left: is_key_down(KeyCode::A),
            right: is_key_down(KeyCode::D),
            jump: is_key_down(KeyCode::W),
        },
        PlayerInput {
            left: is_key_down(KeyCode::Left),
            right: is_key_down(KeyCode::Right),
            jump: is_key_down(KeyCode::Up),
        },
    ]
}

impl Game {
    fn start_level(&mut self, i: usize, r: &mut Renderer) {
        self.current = i;
        self.world = Some(World::new(self.levels[i].clone()));
        self.scene = Scene::Playing;
        self.acc = 0.0;
        r.clear_effects();
    }

    fn update(&mut self, dt: f32, r: &mut Renderer) {
        let enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
        let restart = is_key_pressed(KeyCode::R);
        if is_key_pressed(KeyCode::M) {
            self.audio.toggle_mute();
        }
        self.step_scene(dt, enter, restart, r);
        self.audio.flush();
    }

    fn step_scene(&mut self, dt: f32, enter: bool, restart: bool, r: &mut Renderer) {
        match self.scene {
            Scene::Title if enter => self.start_level(0, r),
            Scene::Playing if restart => self.start_level(self.current, r),
            Scene::Playing => {
                let Some(world) = self.world.as_mut() else { return };
                self.acc += dt.min(0.25);
                let mut steps = 0;
                while self.acc >= DT && steps < MAX_STEPS_PER_FRAME {
                    world.step(read_inputs());
                    r.absorb(&world.events);
                    self.audio.queue(&world.events);
                    self.acc -= DT;
                    steps += 1;
                }
                if self.acc >= DT {
                    self.acc = 0.0;
                }
                if world.complete {
                    self.scene = Scene::LevelClear;
                }
            }
            Scene::LevelClear if restart => self.start_level(self.current, r),
            Scene::LevelClear if enter => {
                if self.current + 1 < self.levels.len() {
                    self.start_level(self.current + 1, r);
                } else {
                    self.scene = Scene::Finished;
                }
            }
            Scene::Finished if enter => {
                self.world = None;
                self.scene = Scene::Title;
            }
            _ => {}
        }
    }

    fn draw(&self, r: &mut Renderer, dt: f32) {
        let cam_x = match (&self.scene, &self.world) {
            (Scene::Playing | Scene::LevelClear, Some(w)) => w.camera_x,
            _ => 0.0,
        };
        r.begin(cam_x);
        match (&self.scene, &self.world) {
            (Scene::Playing | Scene::LevelClear, Some(w)) => r.draw_world(w, dt),
            _ => r.draw_title_scene(),
        }
        let s = r.present();
        match (&self.scene, &self.world) {
            (Scene::Title, _) => draw_title(&s, self.audio.muted),
            (Scene::Playing, Some(w)) => draw_hud(&s, w, self.audio.muted),
            (Scene::LevelClear, Some(w)) => {
                draw_hud(&s, w, self.audio.muted);
                draw_level_clear(&s, w);
            }
            (Scene::Finished, _) => draw_finished(&s),
            (Scene::Error(msg), _) => draw_error(&s, msg),
            _ => {}
        }
    }
}

fn sound_label(muted: bool) -> &'static str {
    if muted {
        "M sound off"
    } else {
        "M sound"
    }
}

fn draw_title(s: &Screen, muted: bool) {
    let cx = VIEW_W / 2.0;
    s.text("TOGETHER HOME", cx, 46.0, 36.0, GOLD, Align::Center);
    s.text("Get the key. Open the door. Both of you go in.", cx, 96.0, 11.0, TEXT, Align::Center);
    s.text("P1: A / D / W", cx - 12.0, 128.0, 11.0, PLAYER_COLORS[0], Align::Right);
    s.text("P2: LEFT / RIGHT / UP", cx + 12.0, 128.0, 11.0, PLAYER_COLORS[1], Align::Left);
    s.text("Press ENTER to start", cx, 168.0, 13.0, TEXT, Align::Center);
    s.text(sound_label(muted), VIEW_W - 6.0, VIEW_H - 11.0, 8.0, DIM, Align::Right);
}

fn draw_hud(s: &Screen, w: &World, muted: bool) {
    s.text(&w.level.name, 6.0, 3.0, 10.0, TEXT, Align::Left);
    if !w.level.hint.is_empty() {
        s.text(&w.level.hint, VIEW_W / 2.0, 3.0, 9.0, GOLD, Align::Center);
    }
    s.text(&format_time(w.elapsed_seconds()), VIEW_W - 6.0, 3.0, 10.0, TEXT, Align::Right);
    s.text(&format!("R restart   {}", sound_label(muted)), VIEW_W - 6.0, VIEW_H - 11.0, 8.0, DIM, Align::Right);
}

fn draw_level_clear(s: &Screen, w: &World) {
    s.rect(0.0, 0.0, VIEW_W, VIEW_H, Color::new(0.0, 0.0, 0.0, 0.65));
    let cx = VIEW_W / 2.0;
    let total = w.fruits.len();
    s.text("LEVEL CLEAR!", cx, 60.0, 28.0, GOLD, Align::Center);
    s.text(&format!("Time  {}", format_time(w.elapsed_seconds())), cx, 104.0, 14.0, TEXT, Align::Center);
    for i in 0..2 {
        let line = format!(
            "P{}   deaths {}   fruit {}/{}",
            i + 1,
            w.deaths[i],
            w.fruit_count[i],
            total
        );
        s.text(&line, cx, 134.0 + i as f32 * 22.0, 13.0, PLAYER_COLORS[i], Align::Center);
    }
    s.text("ENTER next level     R replay", cx, 210.0, 11.0, TEXT, Align::Center);
}

fn draw_finished(s: &Screen) {
    let cx = VIEW_W / 2.0;
    s.text("YOU MADE IT HOME!", cx, 70.0, 30.0, GOLD, Align::Center);
    s.text("ENTER back to title", cx, 150.0, 13.0, TEXT, Align::Center);
}

fn draw_error(s: &Screen, msg: &str) {
    s.rect(0.0, 0.0, VIEW_W, VIEW_H, Color::new(0.0, 0.0, 0.0, 0.75));
    s.text("Level problem", 16.0, 40.0, 20.0, GOLD, Align::Left);
    s.text(msg, 16.0, 80.0, 8.0, TEXT, Align::Left);
    s.text("Fix the file and restart the game.", 16.0, 110.0, 10.0, TEXT, Align::Left);
}

/// Desktop-only switches for checking the game without a keyboard:
/// TOGETHER_LEVEL=n starts at level n; TOGETHER_SHOT=file.png saves a
/// screenshot after 1.5 s and quits.
struct Debug {
    level: Option<usize>,
    shot: Option<String>,
}

fn debug_switches() -> Debug {
    #[cfg(not(target_arch = "wasm32"))]
    {
        Debug {
            level: std::env::var("TOGETHER_LEVEL").ok().and_then(|v| v.parse().ok()),
            shot: std::env::var("TOGETHER_SHOT").ok(),
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        Debug { level: None, shot: None }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut renderer = Renderer::new();
    let mut game = Game {
        levels: Vec::new(),
        current: 0,
        world: None,
        scene: Scene::Title,
        acc: 0.0,
        audio: Audio::start(),
    };
    match load_levels().await {
        Ok(levels) => game.levels = levels,
        Err(e) => game.scene = Scene::Error(e),
    }
    let debug = debug_switches();
    if let (Some(n), false) = (debug.level, game.levels.is_empty()) {
        let i = n.clamp(1, game.levels.len()) - 1;
        game.start_level(i, &mut renderer);
    }

    let mut frames = 0u32;
    loop {
        let dt = get_frame_time();
        game.update(dt, &mut renderer);
        game.draw(&mut renderer, dt);
        frames += 1;
        if let Some(path) = &debug.shot {
            if frames == 90 {
                get_screen_data().export_png(path);
                break;
            }
        }
        next_frame().await;
    }
}
