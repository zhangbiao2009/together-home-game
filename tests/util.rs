use together_home::util::*;

#[test]
fn format_time_is_minutes_seconds_tenths() {
    assert_eq!(format_time(0.0), "0:00.0");
    assert_eq!(format_time(7.25), "0:07.2");
    assert_eq!(format_time(83.49), "1:23.4");
    assert_eq!(format_time(600.0), "10:00.0");
}

#[test]
fn format_time_never_rounds_up_into_the_next_second() {
    assert_eq!(format_time(59.99), "0:59.9");
}

#[test]
fn level_files_skips_blank_lines_and_comments() {
    let index = "# my levels\n01-a.txt\n\n  02-b.txt  \r\n# 03-off.txt\n";
    assert_eq!(level_files(index), vec!["01-a.txt", "02-b.txt"]);
}

#[test]
fn pixel_scale_is_largest_whole_number_that_fits() {
    assert_eq!(pixel_scale(1024.0, 576.0, 512.0, 288.0), 2.0);
    assert_eq!(pixel_scale(1920.0, 1080.0, 512.0, 288.0), 3.0);
    assert_eq!(pixel_scale(1600.0, 600.0, 512.0, 288.0), 2.0);
}

#[test]
fn pixel_scale_is_at_least_one_in_tiny_windows() {
    assert_eq!(pixel_scale(300.0, 200.0, 512.0, 288.0), 1.0);
}
