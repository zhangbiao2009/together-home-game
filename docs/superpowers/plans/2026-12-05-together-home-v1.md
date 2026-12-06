# Together Home v1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A two-player same-keyboard co-op platformer (one screen per level, solid players that stack and stomp, key/door/spikes/mushrooms/fruit, 3 levels, level-clear stats) that runs on Linux desktop and in the browser.

**Architecture:** A pure, deterministic simulation (`World::step(inputs)` at a fixed 60 Hz, inputs = held keys only, no clock, no RNG) lives in a library crate with no macroquad calls; the binary reads the keyboard, drives the fixed timestep, draws with macroquad and manages screens. Levels are plain text files loaded at runtime with `macroquad::file::load_string`, so the same files work on desktop and on the web.

**Tech Stack:** Rust 1.100 (installed at `~/.cargo`, run `source ~/.cargo/env`), macroquad 0.4.16, wasm32-unknown-unknown target, python3 http.server for the web build.

**Spec:** `docs/superpowers/specs/2026-12-05-together-home-design.md`

## Global Constraints

- All in-game text is English. macroquad's default font only (ASCII; no arrow glyphs — write "LEFT / RIGHT / UP").
- Controls: P1 = A / D / W, P2 = Left / Right / Up. R restarts the current level. Enter advances screens.
- One level = one screen: 32 columns × 18 rows of 16 px tiles = 512×288 logical pixels, scaled by the largest integer that fits, letterboxed, nearest-neighbour.
- Sim runs at exactly 60 steps/s; `PlayerInput` holds only `left`, `right`, `jump` (held state); edges are derived inside the sim.
- Death = puff, respawn at the player's level spawn after 60 frames. No lives, no health, no game over.
- `src/sim/` must not `use macroquad` (keeps it testable and network-ready).
- Pixel art is drawn in code (rectangles/triangles/circles); P1 orange `#F28C28`, P2 teal `#3BB5C4`.

## Review Focus

1. **Malformed level files** (unknown char, missing `1`/`2`/`K`/`D`, ragged lines, Windows CRLF) — expect a readable on-screen error naming the file, line and column, never a panic. Tests in Task 1.
2. **Respawning onto your partner** (partner standing on the spawn) — expect the players to pass through each other until separated, not lock together. Test in Task 3.
3. **Stack under a low ceiling** (carrier jumps with rider, ceiling one tile above rider) — expect both stop, no overlap, no tunnelling. Test in Task 3.
4. **Key lost out of reach** (holder dies over a pit or on spikes) — expect the key back at its spawn. Tests in Task 4.
5. **Frame hitches / background browser tab** — expect at most 4 sim steps per drawn frame, no spiral, no huge jumps. Implemented in Task 6 (`MAX_STEPS_PER_FRAME`), checked manually.

---

## File Structure

```
Cargo.toml                 crate "together-home": lib + bin
src/lib.rs                 pub mod sim;
src/sim/mod.rs             re-exports; pub mod level, physics, player, mushroom, world
src/sim/level.rs           Tile, Level, LevelError, parse_level
src/sim/physics.rs         constants, Aabb, tile-collision moves
src/sim/player.rs          Player, PlayerInput, player movement incl. player-vs-player
src/sim/mushroom.rs        Mushroom and its walking
src/sim/world.rs           World, Key, Fruit, Event, step(): items, hazards, death, door, stats
src/main.rs                window, scenes, fixed timestep, keyboard -> PlayerInput
src/render.rs              drawing world, HUD, screens, puff particles
levels/index.txt           ordered level file names, one per line
levels/01-first-steps.txt  levels/02-too-high.txt  levels/03-mushrooms.txt
tests/common/mod.rs        world_from(map), run(), input helpers
tests/level_parse.rs  tests/movement.rs  tests/stacking.rs  tests/items.rs  tests/mushrooms.rs  tests/shipped_levels.rs
web/index.html             canvas + mq_js_bundle.js loader
build-web.sh               builds wasm, assembles dist/ (wasm, index.html, js, levels/)
README.md                  how to run, play, and draw levels
```

Coordinates: pixels, y grows downward, entity `x,y` = top-left of its hitbox. Tile (col,row) covers `x = col*16 .. +16`, `y = row*16 .. +16`.

---

### Task 1: Project scaffold and level parser

**Files:**
- Create: `Cargo.toml`, `.gitignore` (`/target`, `/dist`), `src/lib.rs`, `src/sim/mod.rs`, `src/sim/level.rs`, `src/main.rs` (stub `fn main() {}` for now), `tests/level_parse.rs`

**Interfaces:**
- Produces:
  - `pub enum Tile { Empty, Wall, Spike }` (`Copy, PartialEq, Debug`)
  - `pub struct Level { pub name: String, pub width: usize, pub height: usize, pub tiles: Vec<Tile>, pub spawns: [(usize, usize); 2], pub key: (usize, usize), pub door: (usize, usize, usize, usize) /* col,row,w,h in tiles */, pub mushrooms: Vec<(usize, usize)>, pub fruits: Vec<(usize, usize)> }` — all positions are (col,row); `Clone, Debug`
  - `impl Level { pub fn tile(&self, col: i32, row: i32) -> Tile }` — out of bounds: left/right/above = `Wall`, below = `Empty`
  - `pub struct LevelError { pub line: usize, pub col: usize, pub message: String }` with `Display` = `"line {line}, column {col}: {message}"` (1-based; when not tied to a spot, `Display` is just the message)
  - `pub fn parse_level(text: &str) -> Result<Level, LevelError>`

- [ ] **Step 1: Cargo.toml** — `[package] name = "together-home"`, edition 2021; `[dependencies] macroquad = "0.4.16"`; `[profile.release] opt-level = 3, lto = true`; `[profile.dev] opt-level = 1` (macroquad is sluggish at 0). Lib path `src/lib.rs`, bin `together-home` at `src/main.rs`.

- [ ] **Step 2: Write the failing tests** in `tests/level_parse.rs`:

```rust
use together_home::sim::level::*;

const MAP: &str = "name: Test\n\
#######\n\
#K..DD#\n\
#1fmDD#\n\
#2^...#\n\
#######";

#[test] fn parses_name_size_and_objects() {
    let l = parse_level(MAP).unwrap();
    assert_eq!(l.name, "Test");
    assert_eq!((l.width, l.height), (7, 5));
    assert_eq!(l.spawns, [(1, 2), (1, 3)]);
    assert_eq!(l.key, (1, 1));
    assert_eq!(l.door, (4, 1, 2, 2));
    assert_eq!(l.mushrooms, vec![(3, 2)]);
    assert_eq!(l.fruits, vec![(2, 2)]);
    assert_eq!(l.tile(2, 3), Tile::Spike);
    assert_eq!(l.tile(0, 0), Tile::Wall);
    assert_eq!(l.tile(3, 2), Tile::Empty); // object cells are empty tiles
}
#[test] fn out_of_bounds_sides_are_walls_and_below_is_empty() { /* tile(-1,2)==Wall, tile(7,2)==Wall, tile(3,-1)==Wall, tile(3,5)==Empty */ }
#[test] fn name_line_is_optional_and_defaults_to_untitled() { /* MAP without first line -> name "Untitled" */ }
#[test] fn ragged_lines_are_padded_with_empty() { /* a short row parses; tile past its end == Empty; width = longest row */ }
#[test] fn crlf_line_endings_parse() { /* MAP.replace('\n', "\r\n") parses identically */ }
#[test] fn spaces_are_empty() { /* ' ' parses as Empty */ }
#[test] fn unknown_char_reports_line_and_column() {
    let e = parse_level("#1#\n#2X\n#KD").unwrap_err();
    assert_eq!((e.line, e.col), (2, 3));
    assert!(e.to_string().contains("'X'"));
}
#[test] fn missing_or_duplicate_spawn_key_door_are_errors() {
    // messages, exact: "no player 1 start (1)", "no player 2 start (2)", "no key (K)", "no door (D)",
    // "more than one '1'", "more than one '2'", "more than one key (K)"
}
```

- [ ] **Step 3: Run** `source ~/.cargo/env && cargo test --test level_parse` — Expected: compile FAIL (module missing).

- [ ] **Step 4: Implement `parse_level`** in `src/sim/level.rs`. Line numbers in errors count the `name:` line, so they match what the author sees in their editor. Strip `\r`. A `name:` line is only recognised as the first line. Trailing blank lines are ignored.

- [ ] **Step 5: Run** `cargo test --test level_parse` — Expected: all PASS. Also `cargo build` succeeds (first build downloads macroquad).

- [ ] **Step 6: Commit** `git add -A && git commit -m "feat: project scaffold and level parser"`

---

### Task 2: Single-player movement (physics against tiles)

**Files:**
- Create: `src/sim/physics.rs`, `src/sim/player.rs`, `src/sim/world.rs` (minimal: players only), `tests/common/mod.rs`, `tests/movement.rs`

**Interfaces:**
- Consumes: `Level`, `Tile`, `parse_level` (Task 1)
- Produces:
  - `physics.rs` constants (exact values):
    `TILE = 16.0`, `DT = 1.0/60.0`, `PLAYER_W = 12.0`, `PLAYER_H = 14.0`, `RUN_SPEED = 90.0`, `GRAVITY = 700.0`, `JUMP_VELOCITY = 240.0`, `JUMP_CUT = 0.5`, `MAX_FALL = 360.0`, `COYOTE_FRAMES = 6`, `JUMP_BUFFER_FRAMES = 6`
  - `#[derive(Clone, Copy, Debug, PartialEq)] pub struct Aabb { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }` with `right()`, `bottom()`, `center_x()`, `overlaps(&Aabb) -> bool` (strict: touching edges do not overlap)
  - `pub fn move_x(level: &Level, b: &mut Aabb, dx: f32) -> bool` / `pub fn move_y(level: &Level, b: &mut Aabb, dy: f32) -> bool` — move and clamp against `Wall` tiles, return true if blocked
  - `#[derive(Clone, Copy, Default, Debug, PartialEq)] pub struct PlayerInput { pub left: bool, pub right: bool, pub jump: bool }`
  - `pub struct Player { pub body: Aabb, pub vx: f32, pub vy: f32, pub on_ground: bool, pub facing: i8, pub prev_jump: bool, pub coyote: u32, pub jump_buffer: u32, pub dead_timer: u32 /* 0 = alive */, pub squash: u32, pub spawn: (f32, f32) }` (`Clone, Debug, PartialEq`)
  - `pub struct World { pub level: Level, pub players: [Player; 2], pub frame: u32, ... }` with `pub fn new(level: Level) -> World` and `pub fn step(&mut self, inputs: [PlayerInput; 2])`
  - Players spawn bottom-centred in their spawn tile: `x = col*16 + 2`, `y = row*16 + 2`.
  - `tests/common/mod.rs`: `pub fn world_from(map: &str) -> World`, `pub fn run(w: &mut World, frames: u32, inputs: [PlayerInput; 2])`, `pub const IDLE: PlayerInput`, `pub fn right() / left() / jump() / jump_right() -> PlayerInput`

Step order inside `step` for one player: derive `jump_pressed = jump && !prev_jump`; set `vx = RUN_SPEED * (right - left)`; update coyote (reset to `COYOTE_FRAMES` when on ground, else count down) and buffer (set to `JUMP_BUFFER_FRAMES` on press, else count down); jump if `jump_buffer > 0 && coyote > 0` → `vy = -JUMP_VELOCITY`, both counters zeroed; if `!jump && vy < 0` and the jump was player-initiated, `vy *= JUMP_CUT` once; `vy = min(vy + GRAVITY*DT, MAX_FALL)`; `move_x(vx*DT)`; `move_y(vy*DT)` (blocked → `vy = 0`, landing sets `on_ground`).

- [ ] **Step 1: Write the failing tests** in `tests/movement.rs` (maps are small; each map still needs `1`,`2`,`K`,`D` somewhere — park P2/K/D in a walled-off corner):

```rust
#[test] fn falls_and_lands_on_floor()           // after 120 frames: p0.on_ground, p0.body.bottom() == floor_row*16.0
#[test] fn walks_right_at_run_speed()           // 60 frames of right(): x advanced by 90.0 ± 0.01
#[test] fn wall_stops_walking()                 // body.right() == wall_col*16.0, never overlaps a Wall tile
#[test] fn jump_height_is_between_two_and_three_tiles() // rise (start_y - min_y) > 32.0 && < 48.0
#[test] fn short_tap_jumps_lower_than_held_jump()       // 3-frame tap rise < held rise - 10.0
#[test] fn holding_jump_does_not_rejump_on_landing()    // jump held 120 frames -> exactly one takeoff
#[test] fn coyote_jump_works_just_after_walking_off_ledge() // press jump 4 frames after leaving ledge -> rises
#[test] fn jump_buffer_works_just_before_landing()      // press jump 4 frames before touching floor -> jumps on landing
#[test] fn can_reach_two_tile_ledge_alone()             // jump_right next to a 2-high step -> ends standing on it
#[test] fn cannot_reach_three_tile_ledge_alone()        // same with 3-high wall -> still on floor after 120 frames
#[test] fn head_bonk_on_ceiling_stops_rise()            // ceiling 1 tile above head: vy becomes >= 0, no overlap
#[test] fn simulation_is_deterministic()                // two worlds, same scripted inputs for 600 frames -> identical players
```

- [ ] **Step 2: Run** `cargo test --test movement` — Expected: FAIL (missing items).
- [ ] **Step 3: Implement** `physics.rs`, `player.rs` (`impl Player { pub fn new(spawn: (f32,f32)) -> Player; pub fn alive(&self) -> bool }` plus a movement fn used by `World::step`), minimal `world.rs`, test helpers.
- [ ] **Step 4: Run** `cargo test` — Expected: all PASS.
- [ ] **Step 5: Commit** `"feat: player run/jump physics against tiles"` (add new files first).

---

### Task 3: Solid players — standing, carrying, launching, squashing

**Files:**
- Modify: `src/sim/player.rs`, `src/sim/world.rs`
- Create: `tests/stacking.rs`

**Interfaces:**
- Consumes: Task 2 `World`, `Player`, `move_x/move_y`
- Produces: constants `SQUASH_MIN_VY = 100.0`, `SQUASH_FRAMES = 12`; `World::step` now treats each living player as a solid box for the other.

Rules (the algorithm, since tests alone don't pin it):
1. At step start: `ghost = bodies overlap` (true after a respawn onto the partner). While `ghost`, players ignore each other entirely.
2. At step start: `j` rides `i` if `|j.bottom() - i.body.y| < 0.01`, horizontal overlap > 0, `j.vy >= 0`. A rider counts as `on_ground`.
3. Update order: if someone rides, the carrier goes first; otherwise P1 first.
4. Horizontal: after the carrier's `move_x`, move the rider by the carrier's actual dx (tile collision only). Then each player's own `move_x` also stops at the other player's side.
5. Vertical, moving down into the other's top: land on it (`on_ground`, `vy = 0`); if the impact `vy > SQUASH_MIN_VY`, set the other's `squash = SQUASH_FRAMES` and emit a squash event (Task 4 defines `Event`; until then just set the counter). The lander does **not** bounce.
6. Vertical, moving up into the other's bottom: push the other up by the overlap using `move_y` (tile-limited); if it could not move all the way, clamp the mover just below it and zero the mover's `vy`. If the other moved, `other.vy = min(other.vy, mover.vy)` — this is the "launch".
7. Dead players are not solid. `squash` counts down by 1 per frame.

- [ ] **Step 1: Write the failing tests** in `tests/stacking.rs`:

```rust
#[test] fn player_dropped_on_partner_stands_on_head()   // p0.body.bottom() == p1.body.y, p0.on_ground after settling
#[test] fn landing_on_head_squashes_partner_without_bounce() // drop from 40px above: p1.squash > 0 on impact frame; p0 never moves up afterwards
#[test] fn gentle_step_onto_head_does_not_squash()       // p0 already resting on p1: p1.squash stays 0
#[test] fn rider_moves_with_carrier()                    // p1 walks right 30 frames with p0 on head: p0 dx == p1 dx, still on head
#[test] fn rider_is_scraped_off_by_low_wall()            // wall at rider height only: rider stops, carrier keeps going, rider then falls
#[test] fn walking_into_partner_is_blocked()             // p0 right() into standing p1: p0.right() == p1.body.x, p1 does not move
#[test] fn carrier_jump_launches_rider()                 // carrier jump(): rider's min y is at least 30px above its start, no overlap any frame
#[test] fn stacked_rider_reaches_three_tile_ledge()      // carrier idle at the wall, rider jump_right -> rider ends standing on the 3-high ledge
#[test] fn stack_jump_under_low_ceiling_does_not_overlap() // ceiling 1 tile above rider: no player/tile or player/player overlap on any frame
#[test] fn respawn_overlap_ghosts_until_separated()      // place p0 overlapping p1, p0 walks right(): separates without either being ejected; afterwards collisions resume
```

- [ ] **Step 2: Run** `cargo test --test stacking` — Expected: FAIL.
- [ ] **Step 3: Implement** the rules above in `player.rs` / `world.rs`.
- [ ] **Step 4: Run** `cargo test` — Expected: all PASS (Task 2 tests still green).
- [ ] **Step 5: Commit** `"feat: solid players: stacking, carrying, launching, squash"`

---

### Task 4: Spikes, death, key, door, fruit, level complete

**Files:**
- Modify: `src/sim/world.rs`
- Create: `tests/items.rs`

**Interfaces:**
- Consumes: Tasks 2–3
- Produces:
  - constants `RESPAWN_FRAMES = 60`, `ITEM_SIZE = 10.0`, spike hitbox inside its tile = `x+2, y+8, w 12, h 8`
  - `pub struct Key { pub body: Aabb, pub spawn: Aabb, pub holder: Option<usize>, pub falling: bool, pub vy: f32, pub used: bool }`
  - `pub struct Fruit { pub body: Aabb, pub taken_by: Option<usize> }`
  - `#[derive(Clone, Debug, PartialEq)] pub enum Event { Died { player: usize, x: f32, y: f32 }, FruitTaken { player: usize, x: f32, y: f32 }, KeyTaken { player: usize }, DoorOpened, Squashed { player: usize }, MushroomStomped { x: f32, y: f32 } }`
  - `World` fields: `pub key: Key, pub door: Aabb, pub door_open: bool, pub fruits: Vec<Fruit>, pub deaths: [u32; 2], pub fruit_count: [u32; 2], pub complete: bool, pub events: Vec<Event>` (events cleared at the start of each step)
  - `pub fn kill(&mut self, player: usize)` on `World` (used by mushrooms in Task 5)
  - `pub fn elapsed_seconds(&self) -> f32` = `frame as f32 / 60.0`; `frame` stops advancing once `complete`

Rules: items are `ITEM_SIZE` squares centred in their tile. Only living players interact. Death (spike overlap, or `body.y > level.height*16`): `deaths[p] += 1`, `Died` event, `dead_timer = RESPAWN_FRAMES`, drop key if held. When `dead_timer` reaches 0: back at spawn, `vx = vy = 0`. Dropped key: placed centred on the dead player, `falling = true`, falls with `GRAVITY` onto `Wall` tiles; if it overlaps a spike hitbox or falls below the level → reset to `spawn`, `falling = false` (a key at spawn floats). Held key: sim keeps `key.body` centred 4 px above the holder's head each frame. Holder overlaps door while `!door_open` → `door_open = true`, `key.used = true`, `DoorOpened`. `complete` when `door_open` and both players alive and, for both, `center_x()` inside the door horizontally and `body.y >= door.y && body.bottom() <= door.bottom()`. Once `complete`, `step` does nothing.

- [ ] **Step 1: Write the failing tests** in `tests/items.rs`:

```rust
#[test] fn spike_kills_counts_death_and_respawns_after_60_frames() // deaths[0]==1, Died event; 59 frames later still dead; 60 later alive at spawn
#[test] fn falling_below_level_kills()                             // floor gap -> deaths[0]==1
#[test] fn dead_player_is_not_solid_and_cannot_take_items()
#[test] fn key_follows_holder()                                    // holder walks: key center_x == holder center_x ± 0.01, key above head
#[test] fn key_drops_and_falls_where_holder_died()                 // holder killed mid-air: key falls, lands on floor near death x
#[test] fn key_dropped_onto_spikes_returns_to_spawn()
#[test] fn key_dropped_below_level_returns_to_spawn()
#[test] fn partner_can_grab_dropped_key()
#[test] fn door_opens_when_holder_touches_it()                     // door_open, key.used, DoorOpened event
#[test] fn door_without_key_stays_closed()
#[test] fn one_player_in_open_door_is_not_complete()
#[test] fn both_players_in_open_door_completes_and_freezes_timer() // complete == true; further steps leave frame unchanged
#[test] fn player_can_walk_back_out_of_open_door()
#[test] fn fruit_counts_for_whoever_touches_it_once()              // fruit_count == [1, 0], second touch by p1 changes nothing
```

- [ ] **Step 2: Run** `cargo test --test items` — Expected: FAIL.
- [ ] **Step 3: Implement** in `world.rs`.
- [ ] **Step 4: Run** `cargo test` — Expected: all PASS.
- [ ] **Step 5: Commit** `"feat: spikes, respawn, key, door, fruit, level complete"`

---

### Task 5: Mushrooms

**Files:**
- Create: `src/sim/mushroom.rs`, `tests/mushrooms.rs`
- Modify: `src/sim/world.rs`, `src/sim/mod.rs`

**Interfaces:**
- Consumes: `Aabb`, `move_x/move_y`, `World::kill`, `Event::MushroomStomped`
- Produces: constants `MUSHROOM_W = 14.0`, `MUSHROOM_H = 10.0`, `MUSHROOM_SPEED = 24.0`, `STOMP_BOUNCE = 200.0`, `MUSHROOM_SQUASH_FRAMES = 20`; `pub struct Mushroom { pub body: Aabb, pub dir: f32 /* -1 or 1 */, pub vy: f32, pub squashed: u32 /* 0 = alive, else frames left before removal */ }`; `World.mushrooms: Vec<Mushroom>`

Rules: spawns bottom-centred in its tile, starts walking left. Gravity like players. Turns around when `move_x` is blocked or when the tile diagonally ahead-below its leading foot is not `Wall` (only while on ground). Ignores players physically. Contact with a living player after both moved: stomp if the player's `vy > 0` and the player's bottom at the start of this step was `<= mushroom.body.y + 2.0` → mushroom `squashed = MUSHROOM_SQUASH_FRAMES`, player `vy = -STOMP_BOUNCE`, `MushroomStomped` event; otherwise `kill(player)`. Squashed mushrooms are harmless and removed when the counter hits 0.

- [ ] **Step 1: Write the failing tests** in `tests/mushrooms.rs`:

```rust
#[test] fn mushroom_walks_slowly_left_first()       // after 60 frames: x moved by -24.0 ± 0.5
#[test] fn mushroom_turns_at_wall()
#[test] fn mushroom_turns_at_ledge_instead_of_falling()
#[test] fn side_touch_kills_player()                 // deaths[0] == 1
#[test] fn stomp_kills_mushroom_and_bounces_player() // squashed > 0, player vy < 0 that frame, removed after 20 frames
#[test] fn squashed_mushroom_is_harmless()
#[test] fn key_holder_touching_mushroom_drops_key()
```

- [ ] **Step 2: Run** `cargo test --test mushrooms` — Expected: FAIL.
- [ ] **Step 3: Implement** `mushroom.rs` and wire into `World::new` / `step` (mushrooms update after players).
- [ ] **Step 4: Run** `cargo test` — Expected: all PASS.
- [ ] **Step 5: Commit** `"feat: mushroom enemies"`

---

### Task 6: Game loop, screens and rendering

**Files:**
- Modify: `src/main.rs`
- Create: `src/render.rs`

**Interfaces:**
- Consumes: everything in `together_home::sim`
- Produces: the playable desktop game.

Decisions:
- `window_conf()`: title `"Together Home"`, 1024×576, resizable, `high_dpi: false`.
- Startup: `load_string("levels/index.txt")`, then each listed file (skip blank lines and lines starting with `#`); parse all up front. Any load/parse failure → `Scene::Error(format!("levels/{file}: {err}"))`.
- `enum Scene { Title, Playing, LevelClear, Finished, Error(String) }`.
- Fixed timestep: accumulate `get_frame_time()`, step while `acc >= DT`, `MAX_STEPS_PER_FRAME = 4` (drop leftover time beyond that).
- Input each step: P1 `{left: A, right: D, jump: W}`, P2 `{left: Left, right: Right, jump: Up}` via `is_key_down`.
- R in `Playing`/`LevelClear` → rebuild `World::new(level.clone())` (stats reset). Enter on Title → level 0; on LevelClear → next level or `Finished`; on Finished → Title. `complete` flips Playing → LevelClear.
- Rendering into a 512×288 `render_target` with `FilterMode::Nearest`, then drawn at the largest integer scale (min 1), centred, black bars. (macroquad render targets can come out upside-down — check visually and flip `zoom.y` if so.)
- Look (placeholder pixel art): background `#1D2B3A`; walls `#5B6B7A` with a 2 px lighter top edge `#8A9BAA` when the tile above is open; spikes = 3 small light-grey triangles; door = brown block with a yellow keyhole when closed, black opening when open; key = yellow ring + shaft; fruit = red circle with a green leaf; mushroom = red cap with white dots on a beige stem, eyes facing `dir`, flattened when squashed; players = body-coloured rectangle with two white eyes facing `facing`, drawn shorter and wider while `squash > 0`, not drawn while dead; `Died` events spawn ~8 grey puff particles (render-side only, fading over 0.4 s).
- Copy (exact):
  - Title: `TOGETHER HOME` / `Get the key. Open the door. Both of you go in.` / `P1: A / D / W        P2: LEFT / RIGHT / UP` / `Press ENTER to start`
  - HUD: level name top-left, `m:ss.t` time top-right, `R restart` bottom-right in small dim text
  - LevelClear: `LEVEL CLEAR!` / `Time  {m:ss.t}` / `P1   deaths {n}   fruit {n}/{total}` / `P2   deaths {n}   fruit {n}/{total}` / `ENTER next level     R replay`
  - Finished: `YOU MADE IT HOME!` / `ENTER back to title`
  - Error: `Level problem` / the message / `Fix the file and restart the game.`

- [ ] **Step 1: Implement** `main.rs` and `render.rs` as above (a temporary `levels/index.txt` + one test level is fine until Task 7).
- [ ] **Step 2: Run** `cargo build && cargo clippy -- -D warnings` — Expected: no errors, no warnings.
- [ ] **Step 3: Verify by playing:** `cargo run` — check title, walking/jumping both players, stacking, death puff + respawn, key pickup, door, level clear screen, R restart, window resize keeps pixels crisp, Error screen by temporarily breaking a level file. Take a screenshot of gameplay.
- [ ] **Step 4: Commit** `"feat: game loop, screens and pixel rendering"`

---

### Task 7: The three levels

**Files:**
- Create: `levels/index.txt`, `levels/01-first-steps.txt`, `levels/02-too-high.txt`, `levels/03-mushrooms.txt`, `tests/shipped_levels.rs`

Level goals (from the spec; aim for a few attempts each for 12/15-year-olds, 1–2 minutes):
1. **First Steps** — only jumping: a few 1–2-tile steps, a short spike gap, key on a platform, 2×2 door; 4–6 fruit.
2. **Too High** — the key (or the route to the door) sits behind a 3-tile wall that needs stacking; a fruit reachable only by launching the rider; spikes under the obvious wrong path.
3. **Mushrooms** — key behind 2–3 mushrooms on a corridor: one player lures/stomps while the other grabs the key; spikes punish greedy jumps.

- [ ] **Step 1: Write the failing test** `tests/shipped_levels.rs`: reads `levels/index.txt` with `std::fs`, and for each listed file asserts `parse_level` is `Ok`, `width == 32`, `height == 18`, the door is at least 2 tiles wide, and both spawns stand on a `Wall` tile directly below.
- [ ] **Step 2: Run** `cargo test --test shipped_levels` — Expected: FAIL (files missing).
- [ ] **Step 3: Draw the three levels.**
- [ ] **Step 4: Run** `cargo test` — Expected: all PASS.
- [ ] **Step 5: Verify by playing** each level to completion with `cargo run` (both key sets on one keyboard), or with scripted inputs in a test where hand-play isn't possible; confirm level 2 cannot be done without stacking.
- [ ] **Step 6: Commit** `"feat: first three levels"`

---

### Task 8: Web build and README

**Files:**
- Create: `web/index.html`, `web/mq_js_bundle.js` (downloaded), `build-web.sh`, `README.md`

- [ ] **Step 1:** `web/index.html` — full-window black page with `<canvas id="glcanvas" tabindex="1">`, loads `mq_js_bundle.js` then `load("together-home.wasm")`; canvas gets focus on load.
- [ ] **Step 2:** download `https://not-fl3.github.io/miniquad-samples/mq_js_bundle.js` into `web/` (committed). `build-web.sh` (bash, `set -euo pipefail`): `cargo build --release --target wasm32-unknown-unknown`; recreate `dist/`; copy the wasm, `web/index.html`, `web/mq_js_bundle.js`, `levels/`; print `Serve with: python3 -m http.server 8000 -d dist`.
- [ ] **Step 3: Verify:** run `./build-web.sh`, serve `dist/`, open `http://localhost:8000` in a browser, press Enter, move both players, confirm the level loads (no Error screen) and a screenshot looks like the desktop version.
- [ ] **Step 4:** `README.md` (Chinese, for the parent; short): how to run on desktop (`source ~/.cargo/env && cargo run --release`), how to build/serve the web version and open it from the Mac (`http://<this-machine-ip>:8000`), controls, and the level-file legend (`# K D ^ m f 1 2`, 32×18, `name:` line, add the file name to `levels/index.txt`).
- [ ] **Step 5: Commit** `"feat: web build and README"`
