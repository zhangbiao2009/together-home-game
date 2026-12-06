//! Level text format.
//!
//! ```text
//! name: First Steps        <- optional first line
//! hint: Stand on my head!  <- optional, after the name; shown in the game
//! ################
//! #K.....f...DD..#         # wall   K key   D door (draw a block, e.g. 2x2)
//! #1.2..^^..m.DD.#         ^ spike  m mushroom  f fruit
//! ################         1 / 2 player starts   . or space = empty
//!                          P plate  G gate (open while any plate is pressed)
//!                          C flag (checkpoint)
//! ```

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Empty,
    Wall,
    Spike,
    /// A closed gate cell: solid.
    Gate,
    /// An open gate cell: passable.
    GateOpen,
}

impl Tile {
    /// Blocks players, mushrooms and the key.
    pub fn is_solid(self) -> bool {
        matches!(self, Tile::Wall | Tile::Gate)
    }
}

/// Positions are (col, row) in tiles.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub name: String,
    /// One line of advice shown in the game; empty if the level has none.
    pub hint: String,
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<Tile>,
    pub spawns: [(usize, usize); 2],
    pub key: (usize, usize),
    /// (col, row, w, h) in tiles: bounding box of all `D` cells.
    pub door: (usize, usize, usize, usize),
    pub mushrooms: Vec<(usize, usize)>,
    pub fruits: Vec<(usize, usize)>,
    pub plates: Vec<(usize, usize)>,
    /// Flags (checkpoints), in reading order.
    pub checkpoints: Vec<(usize, usize)>,
}

impl Level {
    /// Outside the map, left/right/above count as wall and below as empty
    /// (so falling off the bottom is possible).
    pub fn tile(&self, col: i32, row: i32) -> Tile {
        if row >= self.height as i32 {
            return Tile::Empty;
        }
        if col < 0 || row < 0 || col >= self.width as i32 {
            return Tile::Wall;
        }
        self.tiles[row as usize * self.width + col as usize]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LevelError {
    /// 1-based; 0 when the problem is not tied to one spot.
    pub line: usize,
    pub col: usize,
    pub message: String,
}

impl fmt::Display for LevelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(f, "{}", self.message)
        } else {
            write!(f, "line {}, column {}: {}", self.line, self.col, self.message)
        }
    }
}

impl std::error::Error for LevelError {}

fn error(line: usize, col: usize, message: impl Into<String>) -> LevelError {
    LevelError { line, col, message: message.into() }
}

/// The level's name, hint, and map lines (with 1-based line numbers):
/// the optional `name:` and `hint:` lines and trailing blank lines removed.
fn split_header(text: &str) -> (String, String, Vec<(usize, &str)>) {
    let mut lines: Vec<(usize, &str)> = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .enumerate()
        .map(|(i, l)| (i + 1, l))
        .collect();

    let mut name = String::from("Untitled");
    if let Some((_, first)) = lines.first() {
        if let Some(rest) = first.strip_prefix("name:") {
            name = rest.trim().to_string();
            lines.remove(0);
        }
    }
    let mut hint = String::new();
    if let Some((_, first)) = lines.first() {
        if let Some(rest) = first.strip_prefix("hint:") {
            hint = rest.trim().to_string();
            lines.remove(0);
        }
    }
    while lines.last().is_some_and(|(_, l)| l.trim().is_empty()) {
        lines.pop();
    }
    (name, hint, lines)
}

pub fn parse_level(text: &str) -> Result<Level, LevelError> {
    let (name, hint, lines) = split_header(text);

    let height = lines.len();
    let width = lines.iter().map(|(_, l)| l.chars().count()).max().unwrap_or(0);
    let mut tiles = vec![Tile::Empty; width * height];
    let mut spawn1 = None;
    let mut spawn2 = None;
    let mut key = None;
    let mut door_cells: Vec<(usize, usize)> = Vec::new();
    let mut mushrooms = Vec::new();
    let mut fruits = Vec::new();
    let mut plates = Vec::new();
    let mut checkpoints = Vec::new();
    let mut has_gate = false;

    for (row, (line_no, line)) in lines.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let at = (col, row);
            let here = |msg: String| error(*line_no, col + 1, msg);
            match ch {
                '.' | ' ' => {}
                '#' => tiles[row * width + col] = Tile::Wall,
                '^' => tiles[row * width + col] = Tile::Spike,
                'K' => {
                    if key.replace(at).is_some() {
                        return Err(here("more than one key (K)".into()));
                    }
                }
                '1' => {
                    if spawn1.replace(at).is_some() {
                        return Err(here("more than one '1'".into()));
                    }
                }
                '2' => {
                    if spawn2.replace(at).is_some() {
                        return Err(here("more than one '2'".into()));
                    }
                }
                'D' => door_cells.push(at),
                'm' => mushrooms.push(at),
                'f' => fruits.push(at),
                'P' => plates.push(at),
                'C' => checkpoints.push(at),
                'G' => {
                    tiles[row * width + col] = Tile::Gate;
                    has_gate = true;
                }
                other => {
                    return Err(here(format!(
                        "unknown character '{other}' (use # K D ^ m f P G C 1 2 . or space)"
                    )))
                }
            }
        }
    }

    let spawn1 = spawn1.ok_or_else(|| error(0, 0, "no player 1 start (1)"))?;
    let spawn2 = spawn2.ok_or_else(|| error(0, 0, "no player 2 start (2)"))?;
    let key = key.ok_or_else(|| error(0, 0, "no key (K)"))?;
    if door_cells.is_empty() {
        return Err(error(0, 0, "no door (D)"));
    }
    if has_gate && plates.is_empty() {
        return Err(error(0, 0, "gate (G) but no plate (P) to open it"));
    }
    let min_c = door_cells.iter().map(|c| c.0).min().unwrap();
    let max_c = door_cells.iter().map(|c| c.0).max().unwrap();
    let min_r = door_cells.iter().map(|c| c.1).min().unwrap();
    let max_r = door_cells.iter().map(|c| c.1).max().unwrap();

    Ok(Level {
        name,
        hint,
        width,
        height,
        tiles,
        spawns: [spawn1, spawn2],
        key,
        door: (min_c, min_r, max_c - min_c + 1, max_r - min_r + 1),
        mushrooms,
        fruits,
        plates,
        checkpoints,
    })
}

/// One screen of tiles. A playable level is one screen high and one to
/// four screens wide; the camera scrolls left and right.
pub const SCREEN_COLS: usize = 32;
pub const SCREEN_ROWS: usize = 18;
pub const MAX_COLS: usize = 4 * SCREEN_COLS;

/// `parse_level`, plus the rules for a level the game can play: every line
/// the same width (a stray space or blank line is reported where it is),
/// exactly `SCREEN_ROWS` high and `SCREEN_COLS..=MAX_COLS` wide, and room to
/// come back at every flag.
pub fn parse_playable(text: &str) -> Result<Level, LevelError> {
    let level = parse_level(text)?;
    let (_, _, lines) = split_header(text);
    let widths: Vec<usize> = lines.iter().map(|(_, l)| l.chars().count()).collect();
    let usual = widths
        .iter()
        .max_by_key(|&&w| (widths.iter().filter(|&&v| v == w).count(), w))
        .copied()
        .unwrap_or(0);
    if let Some((&(line_no, _), &w)) = lines.iter().zip(&widths).find(|(_, &w)| w != usual) {
        return Err(error(
            line_no,
            w.min(usual) + 1,
            format!("this line is {w} wide but the others are {usual} (spaces at line end? blank line?)"),
        ));
    }
    let wide_ok = (SCREEN_COLS..=MAX_COLS).contains(&level.width);
    if !wide_ok || level.height != SCREEN_ROWS {
        return Err(error(
            0,
            0,
            format!(
                "level is {} x {}: width must be {SCREEN_COLS} to {MAX_COLS}, height {SCREEN_ROWS}",
                level.width, level.height
            ),
        ));
    }
    // After a death, P1 comes back standing in the flag's tile and P2 in the
    // tile to its right: that tile must be free and both must have ground.
    for &(c, r) in &level.checkpoints {
        let (ci, ri) = (c as i32, r as i32);
        let at = |message: &str| error(lines[r].0, c + 1, message);
        if level.tile(ci + 1, ri) != Tile::Empty {
            return Err(at("a flag needs an empty tile to its right (player 2 comes back there)"));
        }
        if level.tile(ci, ri + 1) != Tile::Wall || level.tile(ci + 1, ri + 1) != Tile::Wall {
            return Err(at("a flag needs ground (#) under it and under the tile to its right"));
        }
    }
    Ok(level)
}
