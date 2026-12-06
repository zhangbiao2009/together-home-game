# Together Home v5: wide levels, camera, checkpoints, levels 15-16

Approved in chat on 2026-12-06 ("按这个方案做，直接开始").

## Intent

The kids finished levels 1-14. They want two more levels that are very hard,
on a bigger map, with more mushrooms and spikes. "Bigger" means a level wider
than one screen, with a camera that follows the players.

## Goals

- Levels can be 32 to 128 columns wide (1-4 screens). Height stays 18 rows.
- The camera follows the two players and scrolls left and right only.
- The two players can never be more than one screen apart. A player who runs
  to the edge of the screen is stopped there, as if by a wall, until the
  partner catches up.
- Checkpoint flags (`C` in level files). A flag lights up once both players
  have touched it.
- In a level wider than one screen, when one player dies, both players go
  back to the most recently lit flag after the usual 1 s (or to their starts
  if no flag is lit yet).
- Level 15 (3 screens) and level 16 (4 screens, the new last level): very
  hard, lots of mushrooms and spikes, several launches, plates and gates,
  key far from the door. 3-4 flags each.

## Non-goals

- No vertical scrolling. If the camera scrolled up and down, one player
  falling down a deep shaft could end up more than a screen below the
  other, and no simple rule keeps both on screen.
- No zoom, no split screen.
- No change to levels 1-14 or to how one-screen levels play.

## Anti-goals

- Dying on purpose must never move a player past an obstacle. (That is why
  the dead player does not respawn next to the partner, and why a flag needs
  both players to touch it.)
- A player must never be pushed into a wall by the screen edge.
- A level must never become stuck: a key lost in spikes or off the map
  already returns to its start (existing rule).

## Approaches considered

- **Bigger map, camera follows (picked by the user).** Room for more
  mushrooms and spikes; needs a camera and a "stay on one screen" rule.
- More tiles on one screen (48x27), everything drawn smaller. Simple, but
  small on a laptop.
- Same levels, bigger window or full screen. Does not add any level space.

For respawning in wide levels:

- **Both back to the last lit flag (picked).** Keeps both players on one
  screen; no shortcut by dying.
- Dead player respawns next to the partner: forgiving, but dying becomes a
  free teleport past two-player obstacles.
- Dead player alone goes back to the flag: can leave them several screens
  from the partner, which the camera cannot show.

## Rules in detail

- Camera: `camera_x` is the left edge of the 512 px view in level pixels.
  It is the midpoint of the living players' centres minus 256, clamped to
  `0..=level_width_px - 512`. With nobody alive it stays where it is. In a
  one-screen level it is always 0.
- Screen edge: during a step, a living player whose partner is also alive
  may not move left of `camera_x` or right of `camera_x + 512` (camera
  taken at the start of the step). It only stops movement outward: it never
  pulls a player in, so a player placed outside (tests, respawn) is never
  pushed into a wall. With both players inside, the centres can be at most
  500 px apart.
- Flags: a flag is the tile `C`. Touching means the player's body overlaps
  the flag's tile. Each flag remembers which players touched it; when both
  have, it lights (event `CheckpointLit`, sound) and becomes the respawn
  point. P1 respawns standing in the flag's tile, P2 in the tile to its
  right. When a flag becomes the respawn point, the other flags forget who
  touched them, so walking past an older flag together on the way back
  (carrying the key home) makes it the respawn point again. (Refined while
  building: with "most recently lit" only, a death near the door on the
  way back would send both players to the far end of the level.)
- Team respawn: only in levels wider than 32 columns. When a dead player's
  timer runs out, both players are placed at the respawn point with no
  speed, and both are alive. A key held by the partner who did not die
  stays held. A key held by the player who died drops where they died
  (existing rule).
- Level files: height exactly 18; width 32-128; every line the same length
  (so stray spaces at a line end are caught with the line number).
  Shipped levels additionally: each flag has an empty tile to its right and
  solid ground under both tiles.

## Left to the builder

Exact level layouts; how flags and the screen edge are drawn; which
existing sound the flag uses (no new sound file is needed).
