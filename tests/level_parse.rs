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
}

#[test]
fn error_line_numbers_count_the_name_line() {
    let e = parse_level("name: X\n#1#\n#2X\n#KD").unwrap_err();
    assert_eq!((e.line, e.col), (3, 3));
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
