use std::fs;
use std::path::PathBuf;
use together_home::sim::level::{parse_playable, Level, Tile};
use together_home::util::level_files;

fn levels_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("levels")
}

fn shipped() -> Vec<(String, Level)> {
    let index = fs::read_to_string(levels_dir().join("index.txt")).expect("levels/index.txt");
    let files = level_files(&index);
    assert!(files.len() >= 3, "expected at least 3 levels, got {files:?}");
    files
        .into_iter()
        .map(|f| {
            let text = fs::read_to_string(levels_dir().join(&f)).unwrap_or_else(|e| panic!("{f}: {e}"));
            let level = parse_playable(&text).unwrap_or_else(|e| panic!("{f}: {e}"));
            (f, level)
        })
        .collect()
}

#[test]
fn every_level_is_playable_and_named() {
    for (f, l) in shipped() {
        assert_ne!(l.name, "Untitled", "{f} needs a name: line");
    }
}

/// Players come back to a flag standing in its tile (P1) and the next tile (P2).
#[test]
fn every_flag_has_room_and_ground() {
    for (f, l) in shipped() {
        for &(c, r) in &l.checkpoints {
            let (c, r) = (c as i32, r as i32);
            assert_eq!(l.tile(c + 1, r), Tile::Empty, "{f}: flag ({c},{r}) needs an empty tile to its right");
            assert_eq!(l.tile(c, r + 1), Tile::Wall, "{f}: flag ({c},{r}) floats");
            assert_eq!(l.tile(c + 1, r + 1), Tile::Wall, "{f}: ground missing right of flag ({c},{r})");
        }
    }
}

#[test]
fn every_door_is_at_least_two_tiles_wide() {
    for (f, l) in shipped() {
        assert!(l.door.2 >= 2, "{f}: door is {} wide", l.door.2);
    }
}

#[test]
fn both_players_start_on_solid_ground() {
    for (f, l) in shipped() {
        for (c, r) in l.spawns {
            assert_eq!(l.tile(c as i32, r as i32 + 1), Tile::Wall, "{f}: start at ({c},{r}) floats");
        }
    }
}

#[test]
fn every_hint_fits_between_the_name_and_the_clock() {
    for (f, l) in shipped() {
        assert!(l.hint.chars().count() <= 50, "{f}: hint is {} characters", l.hint.chars().count());
    }
}
