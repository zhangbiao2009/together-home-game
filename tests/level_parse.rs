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
    assert!(e.to_string().contains("(use # K D ^ m f P G 1 2 . or space)"), "{e}");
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

/// A valid one-screen level: border walls, both starts, key and door on the floor.
fn screen_rows() -> Vec<String> {
    let mut rows = vec!["#".repeat(32)];
    for r in 1..17 {
        let mut row: Vec<char> = "#..............................#".chars().collect();
        if r == 16 {
            row[2] = '1';
            row[4] = '2';
            row[6] = 'K';
            row[10] = 'D';
            row[11] = 'D';
        }
        rows.push(row.into_iter().collect());
    }
    rows.push("#".repeat(32));
    rows
}

#[test]
fn one_screen_level_accepts_32_by_18() {
    let text = format!("name: Fine\n{}\n", screen_rows().join("\n"));
    let l = parse_one_screen(&text).unwrap();
    assert_eq!((l.width, l.height), (SCREEN_COLS, SCREEN_ROWS));
}

#[test]
fn one_screen_level_rejects_blank_line_after_name() {
    let text = format!("name: Gap\n\n{}\n", screen_rows().join("\n"));
    let e = parse_one_screen(&text).unwrap_err();
    assert_eq!(e.to_string(), "level is 32 x 19, must be 32 x 18 (extra blank line? spaces at line ends?)");
}

#[test]
fn one_screen_level_rejects_spaces_at_line_end() {
    let mut rows = screen_rows();
    rows[3].push_str("   ");
    let e = parse_one_screen(&rows.join("\n")).unwrap_err();
    assert_eq!(e.to_string(), "level is 35 x 18, must be 32 x 18 (extra blank line? spaces at line ends?)");
}

#[test]
fn one_screen_level_rejects_too_narrow() {
    let rows: Vec<String> = screen_rows().into_iter().map(|r| r[..31].to_string()).collect();
    let e = parse_one_screen(&rows.join("\n")).unwrap_err();
    assert_eq!(e.to_string(), "level is 31 x 18, must be 32 x 18 (extra blank line? spaces at line ends?)");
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
