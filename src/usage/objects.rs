use laravel::time::civil::{DateTime, Time};

/// The two percentages and reset moments the user copies from Claude's usage screen.
#[laravel::input]
#[validate(anyone)]
pub struct UsageMeasurementInput {
    #[validate(required, between(0.0, 100.0))]
    week_percent: f64,
    /// When the week resets, as a local date and time (`2026-12-24T17:00`).
    #[validate(required)]
    week_resets_at: String,
    #[validate(required, between(0.0, 100.0))]
    five_hour_percent: f64,
    /// When the five-hour window resets, as a local time of day (`18:20`).
    #[validate(required)]
    five_hour_resets_at: String,
}

/// One reading of Claude's usage screen.
pub struct UsageMeasurementObject {
    pub week_percent: f64,
    pub week_resets_at: Option<DateTime>,
    pub five_hour_percent: f64,
    pub five_hour_resets_at: Option<Time>,
}

impl From<UsageMeasurementInput> for UsageMeasurementObject {
    fn from(input: UsageMeasurementInput) -> Self {
        Self {
            week_percent: input.week_percent,
            week_resets_at: input.week_resets_at.parse().ok(),
            five_hour_percent: input.five_hour_percent,
            five_hour_resets_at: input.five_hour_resets_at.parse().ok(),
        }
    }
}
