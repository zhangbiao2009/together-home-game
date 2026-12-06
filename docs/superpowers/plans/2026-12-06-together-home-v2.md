# Together Home v2 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add pressure plates and gates (one group per level), six new levels (4–9), and synthesized sound effects with a mute key, on desktop and web.

**Architecture:**
- **Simulation:** gates are tile states inside `World.level`, so the existing collision code sees them through one `Tile::is_solid()` check. Plates are trigger boxes, and the world opens or closes the gates once per step.
- **Sound:** the simulation reports what happened as events. The binary turns events into sounds; the sounds are synthesized in a macroquad-free module, `src/sfx.rs`, as WAV bytes.

**Tech Stack:**
- Rust 1.100: run `source ~/.cargo/env` in every new shell.
- macroquad 0.4.16 with the `audio` feature, which brings in quad-snd.
- On the web, quad-snd's own `audio.js` is loaded next to miniquad's `gl.js`.

**Spec:** `docs/superpowers/specs/2026-12-06-together-home-v2-design.md`, which builds on the v1 spec `docs/superpowers/specs/2026-12-05-together-home-design.md`.

## Global Constraints

Everything in the v1 plan's Global Constraints still holds, plus:
- **Level characters:** `P` is a plate, `G` is a gate cell. Error messages list them: `(use # K D ^ m f P G 1 2 . or space)`.
- **One group per level:** any plate pressed means every gate cell wants to be open.
- **Who presses plates:** a living player or a living mushroom whose body strictly overlaps the plate's trigger box. The trigger box is `(col*16+1, row*16+13, 14, 3)`.
- **Gates never close on anything:** a gate cell closes only if no living player, no living mushroom and no free (not held, not used) key overlaps that cell.
- **Events:** existing events stay. New ones:
  - `Jumped { player }`
  - `GateOpened`: some cell went from closed to open this step
  - `GateClosed`: some cell went from open to closed this step
  - `LevelComplete`
- **Mute:** M toggles all sound. The HUD shows `M sound` beside `R restart`.
- **Sounds:** each 0.05–0.8 s long, peak amplitude between 0.2 and 0.6, 22050 Hz mono 16-bit WAV.
- **Levels:** 32×18 like before; levels 4–9 are listed after the current three in `levels/index.txt`.

## Review Focus

1. **Gate closing on a body:** a player, a mushroom or a dropped key standing in a gate cell when the plate is released. Expect that cell to stay open until it is empty, with nobody ever inside a wall.
2. **Soft-locks in the new levels:** a stomped mushroom, both players on the wrong side of a gate, or the key dropped behind a gate. Expect a human-only way through, or at worst R, and no layout where the level silently becomes unwinnable without the players being able to tell.
3. **Trapdoor gates (horizontal `G`) opening under a player or a riding pair.** Expect them to fall normally: no tunnelling, no being stuck.
4. **Audio failing to start:** no sound device, or a browser that blocks audio until a gesture. Expect the game to still run silently, with no panic and no hang on the title screen.
5. **Level files with `G` but no `P`:** expect a readable error. Plates with no gate are allowed.

---

### Task 1: Plates and gates in the simulation, plus sound events

**Files:** `src/sim/level.rs`, `src/sim/physics.rs`, `src/sim/mushroom.rs`, `src/sim/player.rs`, `src/sim/world.rs`, `tests/common/mod.rs`, new `tests/plates.rs`, `tests/level_parse.rs`

**Interfaces:**
- `Tile::{Gate, GateOpen}`; `Tile::is_solid(self) -> bool`, true for `Wall` and `Gate`.
- `Level.plates: Vec<(usize, usize)>`.
- `World.plates: Vec<Aabb>` (trigger boxes), `World.plates_pressed: Vec<bool>`, `World.gates_open: bool` (the state the gates want this step).
- `Player::apply_input(&mut self, input) -> bool`: true when a jump started.
- The new `Event` variants listed in Global Constraints.

- [ ] Write failing tests:
  - **Parser:**
    - `P` and `G` parse.
    - `G` with no `P` gives the error "gate (G) but no plate (P) to open it".
    - The unknown-character message includes `P G`.
  - **Plates (`tests/plates.rs`):**
    - A closed gate blocks walking.
    - Standing on a plate opens the gate, and walking through works.
    - Stepping off closes the gate again.
    - A gate stays open while a player stands in it, then closes once they leave.
    - A mushroom on a plate opens the gate.
    - A dropped key lying in a gate cell keeps that cell open.
    - A horizontal trapdoor opens under a standing pair, and both fall without overlapping.
    - Events: `GateOpened` and `GateClosed` fire once each; `Jumped` fires once per jump; `LevelComplete` fires once.
- [ ] Implement, run `cargo test`, then commit `feat: pressure plates and gates`.

### Task 2: Drawing plates and gates; HUD mute hint

**Files:** `src/render.rs`, `src/main.rs`

- [ ] Draw:
  - **Plate:** a raised pad 14×3 that sinks to 14×1 and lights up while pressed.
  - **Closed gate cell:** iron bars.
  - **Open gate cell:** a faint frame, so players can see where the gate is.
- [ ] Add `M sound` to the HUD, and `M sound on/off` to the title screen hint.
- [ ] Check by screenshot with `TOGETHER_LEVEL` pointing at a level that has plates. Commit `feat: draw plates and gates`.

### Task 3: Sound effects

**Files:** `Cargo.toml` (`macroquad = { version = "0.4.16", features = ["audio"] }`), new `src/sfx.rs`, `src/lib.rs`, new `tests/sfx.rs`, new `src/audio.rs` (binary side), `src/main.rs`, `web/index.html`, new `web/audio.js` (copied from the quad-snd crate), `build-web.sh`

**Interfaces:**
- `pub enum Sfx { Jump, Stomp, Squash, Death, Fruit, Key, DoorOpen, GateOpen, GateClose, Clear }` with `Sfx::ALL`.
- `pub fn synth(s: Sfx) -> Vec<f32>` returns mono samples at `SAMPLE_RATE = 22050`.
- `pub fn wav_bytes(samples: &[f32]) -> Vec<u8>`.
- `pub fn sfx_for(event: &Event) -> Option<Sfx>`.

- [ ] Write failing tests (`tests/sfx.rs`):
  - Every sound's length and peak are within the bounds in Global Constraints.
  - The WAV header is correct: RIFF/WAVE, the `fmt ` chunk says PCM, mono, 22050 Hz and 16-bit, and the data length is 2× the sample count.
  - Synthesis is deterministic: the same input gives the same bytes.
  - Event → sound mapping, one assertion per event.
- [ ] Implement:
  - Load all sounds at startup.
  - On each frame, play the sounds for the steps that ran. Play the same sound at most once per frame.
  - M toggles mute.
  - If audio fails, the game runs silently.
- [ ] Web: load `audio.js` after `gl.js`. Check in headless Chrome that the game starts with no console errors and the level loads.
- [ ] Commit `feat: sound effects`.

### Task 4: Levels 4–6

**Files:** `levels/04-*.txt`, `levels/05-*.txt`, `levels/06-*.txt`, `levels/index.txt`, `tests/level_solutions.rs`

- [ ] **Level 4 (teaches plates):** one player holds a plate while the other gets through the gate. Getting both players to the door needs teamwork. A brute-force test shows one player alone can't get the key.
- [ ] **Level 5 (mushroom presses a plate):** a mushroom paces over a plate, so the gate opens on a clock. If the mushroom gets stomped, the plate can still be reached by a player.
- [ ] **Level 6 (trapdoor):** a horizontal `G` floor is part of the puzzle.
- [ ] Each level has a scripted playthrough test that finishes it. Run `cargo test` and commit `feat: levels 4-6`.

### Task 5: Levels 7–9

**Files:** `levels/07-*.txt`, `levels/08-*.txt`, `levels/09-*.txt`, `levels/index.txt`, `tests/level_solutions.rs`

- [ ] **Level 7:** stacking plus plates.
- [ ] **Level 8:** mushrooms plus plates.
- [ ] **Level 9 (finale):** stacking, plates and mushrooms together.
- [ ] Same verification as Task 4. Each level that needs two players gets the brute-force solo test. Commit `feat: levels 7-9`.

### Task 6: README, web build, final check

**Files:** `README.md`

- [ ] README:
  - Add `P` and `G` to the legend, with the one-group rule.
  - Document M for mute, and that the browser makes sound only after the first key press.
  - Describe the new levels in one line each.
- [ ] Run `./build-web.sh`, then a browser smoke test. Commit `docs: v2 README`.
