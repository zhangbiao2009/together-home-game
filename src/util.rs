//! Small pure helpers used by the game screens.

/// `m:ss.t`, truncating (never rounding up) to tenths.
pub fn format_time(seconds: f32) -> String {
    let tenths = (seconds.max(0.0) * 10.0 + 1e-3).floor() as u32;
    format!("{}:{:02}.{}", tenths / 600, (tenths / 10) % 60, tenths % 10)
}

/// Level file names from `levels/index.txt`: one per line, blank lines and `#` comments skipped.
pub fn level_files(index: &str) -> Vec<String> {
    index
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect()
}

/// Largest whole-number scale at which a `w`×`h` picture fits the screen (at least 1).
pub fn pixel_scale(screen_w: f32, screen_h: f32, w: f32, h: f32) -> f32 {
    (screen_w / w).min(screen_h / h).floor().max(1.0)
}
