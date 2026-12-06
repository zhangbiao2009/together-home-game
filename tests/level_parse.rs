use together_home::sim::level::*;

const MAP: &str = "name: Test\n\
#######\n\
#K..DD#\n\
#1fmDD#\n\
#2^...#\n\
#######";

const NO_NAME: &str = "#######\n\
#K..DD#\n\
#1fmDD#\n\
#2^...#\n\
#######";

#[test]
fn parses_name_size_and_objects() {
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

#[test]
fn out_of_bounds_sides_are_walls_and_below_is_empty() {
    let l = parse_level(MAP).unwrap();
    assert_eq!(l.tile(-1, 2), Tile::Wall);
    assert_eq!(l.tile(7, 2), Tile::Wall);
    assert_eq!(l.tile(3, -1), Tile::Wall);
    assert_eq!(l.tile(3, 5), Tile::Empty);
}

#[test]
fn name_line_is_optional_and_defaults_to_untitled() {
    let l = parse_level(NO_NAME).unwrap();
    assert_eq!(l.name, "Untitled");
    assert_eq!((l.width, l.height), (7, 5));
    assert_eq!(l.key, (1, 1));
}

#[test]
fn ragged_lines_are_padded_with_empty() {
    let l = parse_level("#K..DD#\n#1..DD\n#2#\n#######").unwrap();
    assert_eq!(l.width, 7);
    assert_eq!(l.height, 4);
    assert_eq!(l.tile(6, 1), Tile::Empty);
    assert_eq!(l.tile(4, 2), Tile::Empty);
    assert_eq!(l.tile(2, 2), Tile::Wall);
}

#[test]
fn crlf_line_endings_parse() {
    let crlf = MAP.replace('\n', "\r\n");
    let a = parse_level(MAP).unwrap();
    let b = parse_level(&crlf).unwrap();
    assert_eq!(a.name, b.name);
    assert_eq!((a.width, a.height), (b.width, b.height));
    assert_eq!(a.tiles, b.tiles);
    assert_eq!(a.door, b.door);
}

#[test]
fn spaces_are_empty() {
    let l = parse_level("#K  DD#\n#1  DD#\n#2    #\n#######").unwrap();
    assert_eq!(l.tile(2, 0), Tile::Empty);
    assert_eq!(l.tile(3, 2), Tile::Empty);
}

#[test]
fn trailing_blank_lines_are_ignored() {
    let l = parse_level(&format!("{MAP}\n\n\n")).unwrap();
    assert_eq!(l.height, 5);
}

#[test]
fn unknown_char_reports_line_and_column() {
    let e = parse_level("#1#\n#2X\n#KD").unwrap_err();
    assert_eq!((e.line, e.col), (2, 3));
    assert!(e.to_string().contains("'X'"), "{e}");
    assert!(e.to_string().starts_with("line 2, column 3: "), "{e}");
    assert!(e.to_string().contains("(use # K D ^ m f P G C 1 2 . or space)"), "{e}");
}

#[test]
fn error_line_numbers_count_the_name_line() {
    let e = parse_level("name: X\n#1#\n#2X\n#KD").unwrap_err();
    assert_eq!((e.line, e.col), (3, 3));
}

#[test]
fn hint_line_after_name_is_read() {
    let text = MAP.replacen("name: Test\n", "name: Test\nhint:  Jump at the top! \n", 1);
    let l = parse_level(&text).unwrap();
    assert_eq!(l.name, "Test");
    assert_eq!(l.hint, "Jump at the top!");
    assert_eq!((l.width, l.height), (7, 5));
    assert_eq!(l.key, (1, 1));
}

#[test]
fn hint_line_is_optional_and_defaults_to_empty() {
    assert_eq!(parse_level(MAP).unwrap().hint, "");
    assert_eq!(parse_level(NO_NAME).unwrap().hint, "");
}

#[test]
fn error_line_numbers_count_the_hint_line() {
    let e = parse_level("name: X\nhint: Y\n#1#\n#2X\n#KD").unwrap_err();
    assert_eq!((e.line, e.col), (4, 3));
}

fn err(text: &str) -> String {
    parse_level(text).unwrap_err().to_string()
}

#[test]
fn missing_or_duplicate_spawn_key_door_are_errors() {
    assert!(err("#2KD#").contains("no player 1 start (1)"));
    assert!(err("#1KD#").contains("no player 2 start (2)"));
    assert!(err("#12D#").contains("no key (K)"));
    assert!(err("#12K#").contains("no door (D)"));
    assert!(err("#112KD#").contains("more than one '1'"));
    assert!(err("#122KD#").contains("more than one '2'"));
    assert!(err("#12KKD#").contains("more than one key (K)"));
}

#[test]
fn duplicate_error_points_at_second_occurrence() {
    let e = parse_level("#1KD#\n#21.#").unwrap_err();
    assert_eq!((e.line, e.col), (2, 3));
}

/// A valid level `width` columns wide: border walls, both starts, key and door on the floor.
fn rows_of_width(width: usize) -> Vec<String> {
    let mut rows = vec!["#".repeat(width)];
    for r in 1..17 {
        let mut row: Vec<char> = format!("#{}#", ".".repeat(width - 2)).chars().collect();
        if r == 16 {
            row[2] = '1';
            row[4] = '2';
            row[6] = 'K';
            row[10] = 'D';
            row[11] = 'D';
        }
        rows.push(row.into_iter().collect());
    }
    rows.push("#".repeat(width));
    rows
}

fn screen_rows() -> Vec<String> {
    rows_of_width(SCREEN_COLS)
}

#[test]
fn playable_level_accepts_32_to_128_wide() {
    for width in [SCREEN_COLS, 96, MAX_COLS] {
        let text = format!("name: Fine\n{}\n", rows_of_width(width).join("\n"));
        let l = parse_playable(&text).unwrap();
        assert_eq!((l.width, l.height), (width, SCREEN_ROWS));
    }
}

#[test]
fn playable_level_rejects_129_wide() {
    let e = parse_playable(&rows_of_width(129).join("\n")).unwrap_err();
    assert_eq!(e.to_string(), "level is 129 x 18: width must be 32 to 128, height 18");
}

#[test]
fn playable_level_rejects_blank_line_after_name() {
    let text = format!("name: Gap\n\n{}\n", screen_rows().join("\n"));
    let e = parse_playable(&text).unwrap_err();
    assert_eq!(e.to_string(), "line 2, column 1: this line is 0 wide but the others are 32 (spaces at line end? blank line?)");
}

#[test]
fn playable_level_rejects_spaces_at_line_end() {
    let mut rows = screen_rows();
    rows[3].push_str("   ");
    let e = parse_playable(&rows.join("\n")).unwrap_err();
    assert_eq!(e.to_string(), "line 4, column 33: this line is 35 wide but the others are 32 (spaces at line end? blank line?)");
}

#[test]
fn playable_level_rejects_too_narrow() {
    let rows: Vec<String> = screen_rows().into_iter().map(|r| r[..31].to_string()).collect();
    let e = parse_playable(&rows.join("\n")).unwrap_err();
    assert_eq!(e.to_string(), "level is 31 x 18: width must be 32 to 128, height 18");
}

#[test]
fn playable_level_rejects_wrong_height() {
    let mut rows = screen_rows();
    rows.insert(1, rows[1].clone());
    let e = parse_playable(&rows.join("\n")).unwrap_err();
    assert_eq!(e.to_string(), "level is 32 x 19: width must be 32 to 128, height 18");
}

fn put(rows: &mut [String], row: usize, col: usize, ch: char) {
    rows[row].replace_range(col..col + 1, &ch.to_string());
}

/// Players come back to a flag standing in its tile (P1) and the tile to its
/// right (P2), so a flag needs that tile empty and ground under both.
#[test]
fn playable_level_accepts_a_flag_with_room_and_ground() {
    let mut rows = rows_of_width(64);
    put(&mut rows, 16, 30, 'C');
    put(&mut rows, 14, 40, 'C');
    put(&mut rows, 15, 40, '#');
    put(&mut rows, 15, 41, '#');
    let l = parse_playable(&rows.join("\n")).unwrap();
    assert_eq!(l.checkpoints, vec![(40, 14), (30, 16)]);
}

#[test]
fn playable_level_rejects_a_flag_against_a_wall() {
    let mut rows = rows_of_width(64);
    put(&mut rows, 16, 62, 'C');
    let e = parse_playable(&format!("name: Corner\n{}", rows.join("\n"))).unwrap_err();
    assert_eq!(e.to_string(), "line 18, column 63: a flag needs an empty tile to its right (player 2 comes back there)");
}

#[test]
fn playable_level_rejects_a_flag_without_ground() {
    let mut rows = rows_of_width(64);
    put(&mut rows, 10, 30, 'C');
    let e = parse_playable(&rows.join("\n")).unwrap_err();
    assert_eq!(e.to_string(), "line 11, column 31: a flag needs ground (#) under it and under the tile to its right");

    let mut rows = rows_of_width(64);
    put(&mut rows, 15, 30, '#');
    put(&mut rows, 14, 30, 'C');
    let e = parse_playable(&rows.join("\n")).unwrap_err();
    assert_eq!(e.to_string(), "line 15, column 31: a flag needs ground (#) under it and under the tile to its right");
}

#[test]
fn parses_checkpoints() {
    let l = parse_level("#C....#\n#1.C2DD\n#K..CDD\n#######").unwrap();
    assert_eq!(l.checkpoints, vec![(1, 0), (3, 1), (4, 2)]);
    assert_eq!(l.tile(3, 1), Tile::Empty);
    assert!(parse_level(MAP).unwrap().checkpoints.is_empty());
}

#[test]
fn parses_plates_and_gates() {
    let l = parse_level("#######\n#K.G.DD\n#1PG2DD\n#######").unwrap();
    assert_eq!(l.plates, vec![(2, 2)]);
    assert_eq!(l.tile(3, 1), Tile::Gate);
    assert_eq!(l.tile(3, 2), Tile::Gate);
    assert!(Tile::Gate.is_solid());
    assert!(Tile::Wall.is_solid());
    assert!(!Tile::GateOpen.is_solid());
    assert!(!Tile::Spike.is_solid());
    assert!(!Tile::Empty.is_solid());
}

#[test]
fn gate_without_plate_is_an_error() {
    let e = parse_level("#######\n#K.G.DD\n#1.G2DD\n#######").unwrap_err();
    assert_eq!(e.to_string(), "gate (G) but no plate (P) to open it");
}

#[test]
fn plate_without_gate_is_fine() {
    let l = parse_level("#######\n#K...DD\n#1P.2DD\n#######").unwrap();
    assert_eq!(l.plates.len(), 1);
}
