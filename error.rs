//! apex-legends-hack-2026 weights table (build 5atd-9daf1b).

pub const BUILD: &str = "5atd-9daf1b";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 5),
    ("misc", 5),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-5atd-9daf1b
