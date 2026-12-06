# Together Home v5 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Levels up to 4 screens wide with a following camera, a "stay on one screen" rule, checkpoint flags with team respawn, and two very hard wide levels (15, 16).

**Architecture:** The camera lives in the sim (`World::camera_x`), so the screen-edge rule is deterministic and testable; the renderer only reads it. Flags are a new level tile object; team respawn replaces the per-player respawn only in levels wider than one screen.

**Tech Stack:** Rust, macroquad 0.4, cargo test (integration tests in `tests/`).

**Spec:** `docs/superpowers/specs/2026-12-06-together-home-v5-design.md`

## Global Constraints

- Levels 1-14 and every existing test keep passing unchanged, except tests whose expected error text changes with the new level-size rule (Task 1).
- Height exactly 18 rows; width 32-128 columns; all lines the same length.
- View is 512 px wide (`SCREEN_COLS * TILE`); max centre separation with both inside is 500 px.
- In-game text is English; README and guide page are Chinese.
- Commits end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. A rider carried by the carrier to the screen edge: the edge must not knock the rider off or into a wall.
2. Both players dying on the same frame in a wide level: one team respawn, both alive, both deaths counted.
3. Team respawn while a gate is open because the partner stood on a plate: nobody may end up inside a closed gate (flags are placed away from gates; the gate-closing rule already refuses to close on a body).
4. A level exactly 32 wide must behave exactly like before (camera 0, per-player respawn).
5. Dying cannot move a player past an obstacle: a flag touched by only one player never becomes the respawn point.

---

### Task 1: Level format: flags and wide levels

**Files:** Modify `src/sim/level.rs`, `src/main.rs`; Test `tests/level_parse.rs`, `tests/shipped_levels.rs`

**Interfaces:**
- Produces: `Level::checkpoints: Vec<(usize, usize)>`; `pub const MAX_COLS: usize = 128`; `pub fn parse_playable(text: &str) -> Result<Level, LevelError>` (replaces `parse_one_screen`).

- [ ] Tests first (`tests/level_parse.rs`): `parses_checkpoints` (`C` cells listed in reading order, tile is Empty); `playable_level_accepts_32_to_128_wide` (32, 96, 128); `playable_level_rejects_129_wide` and `..._too_narrow` (31) with message `level is W x 18: width must be 32 to 128, height 18`; `..._rejects_blank_line_after_name` (height 19, same message shape); `..._rejects_spaces_at_line_end` → error with the line number of the longer line and text `line is 35 wide, the first line is 32 (spaces at line end?)`; unknown-char message lists `C`. `tests/shipped_levels.rs`: `every_level_is_playable` (via `parse_playable`), `every_flag_has_room_and_ground` (tile right of each flag Empty, Wall under both).
- [ ] Run `cargo test --test level_parse --test shipped_levels`: fails to compile (no `parse_playable`).
- [ ] Implement; `main.rs` loads with `parse_playable`.
- [ ] `cargo test` all green; commit `feat: level files may be up to 4 screens wide and have flags`.

### Task 2: Camera and the screen edge

**Files:** Modify `src/sim/world.rs`; Test `tests/camera.rs` (new)

**Interfaces:**
- Consumes: `SCREEN_COLS`, `TILE`.
- Produces: `World::camera_x: f32` (set in `new` and at the end of every `step`); `pub const VIEW_W: f32` in `physics.rs` (512).

- [ ] Tests first, on an inline 64x18 map: `one_screen_level_camera_stays_at_zero`; `camera_starts_between_the_players`; `camera_follows_the_players`; `camera_stops_at_the_level_ends`; `runner_is_stopped_at_the_screen_edge` (P2 runs right 600 frames, P1 idle: P1 never moves, centre gap ends at 500 ± 1.5, both inside the view); `screen_edge_never_pulls_a_player_in` (P1 placed 700 px from P2, idle 30 frames: x unchanged); `no_screen_edge_while_partner_is_dead`; `rider_stays_on_head_at_the_screen_edge`.
- [ ] Watch them fail (no `camera_x`).
- [ ] Implement: camera from living players' midpoint, clamped; edge rule applied right after each horizontal move (own move and carried move), outward only.
- [ ] `cargo test` green; commit `feat: camera follows the players; nobody leaves the screen`.

### Task 3: Flags and team respawn

**Files:** Modify `src/sim/world.rs`, `src/sfx.rs`, `src/render.rs` (event match only); Test `tests/checkpoints.rs` (new)

**Interfaces:**
- Produces: `pub struct Flag { pub tile: (usize, usize), pub touched: [bool; 2], pub lit: bool }`; `World::flags: Vec<Flag>`; `World::respawn_flag: Option<usize>`; `Event::CheckpointLit { x: f32, y: f32 }` (sound: `Sfx::Key`).

- [ ] Tests first: `flag_lights_only_when_both_players_touched_it`; `one_death_in_a_wide_level_brings_both_back_to_the_flag` (after `RESPAWN_FRAMES` both alive, P1 in flag tile, P2 one tile right, zero speed); `without_a_lit_flag_both_go_back_to_their_starts`; `partner_keeps_the_key_when_brought_back`; `both_dying_together_respawn_once`; `dying_cannot_skip_ahead` (flag touched only by P1 stays unlit; respawn at starts); `one_screen_levels_respawn_only_the_dead_player`.
- [ ] Watch them fail; implement; `cargo test` green; commit `feat: flags; in wide levels both players go back to the last lit flag`.

### Task 4: Drawing

**Files:** Modify `src/render.rs`, `src/main.rs`

- [ ] `Renderer::begin(cam_x: f32)` points the camera at `cam_x.round()`; title scene passes 0. Draw only visible columns. Flags: pole plus cloth, grey until lit, gold when lit; two small dots at the foot light up in each player's colour once touched. Particles go into the sparkle burst on `CheckpointLit`.
- [ ] Check with a screenshot of a wide test level (`TOGETHER_LEVEL`, `TOGETHER_SHOT`); `cargo test`; commit `feat: draw the scrolling view and flags`.

### Task 5: Level 15 (3 screens)

**Files:** Create `levels/15-*.txt`; modify `levels/index.txt`; Test `tests/level_solutions.rs`

- [ ] Robot solution `level_15_can_be_finished` with no deaths; `level_15_*_needs_two_players` for each two-player obstacle; flags reachable. Iterate the layout until green. Commit.

### Task 6: Level 16 (4 screens, last level)

Same shape as Task 5. Commit.

### Task 7: Docs

**Files:** `README.md`, `docs/index.html`, `docs/img/level-15.png`, `docs/img/level-16.png`

- [ ] README: wide levels, `C`, screen edge, team respawn, level list 15-16, size rule.
- [ ] Guide page: a section on the camera, the screen edge and flags; level gallery and explorer handle wide levels and `C`; counts, charts, timeline. Check it in headless Chrome. Commit.

### Task 8: Final review

- [ ] Fresh reviewer over the whole branch; fix Critical/Important with a failing test first; full suite green; rebuild `dist/`.
