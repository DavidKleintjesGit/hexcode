//! Labels the user reads, shared by every entity's view.

use laravel::time::Timestamp;

/// How long ago a moment was, in Dutch: "zojuist", "12 min", "3 uur", "gisteren", "4 dagen", "2 weken".
pub fn age_label(moment: Timestamp, now: Timestamp) -> String {
    let minutes = (now.as_second() - moment.as_second()).max(0) / 60;
    let hours = minutes / 60;
    let days = hours / 24;
    match (minutes, hours, days) {
        (0, _, _) => "zojuist".to_owned(),
        (_, 0, _) => format!("{minutes} min"),
        (_, _, 0) => format!("{hours} uur"),
        (_, _, 1) => "gisteren".to_owned(),
        (_, _, 2..=13) => format!("{days} dagen"),
        _ => format!("{} weken", days / 7),
    }
}
