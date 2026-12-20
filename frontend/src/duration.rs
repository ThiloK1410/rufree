//! Free-text duration input ("2h", "1h 30m", "1:30", "3d") parsed into a
//! [`chrono::Duration`], with the limits the event form accepts.

use chrono::Duration;

/// Shortest duration accepted, in minutes.
pub const MIN_MINUTES: i64 = 15;
/// Longest duration accepted, in days.
pub const MAX_DAYS: i64 = 14;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DurationError {
    Empty,
    Invalid,
    TooShort,
    TooLong,
}

impl DurationError {
    pub fn message(self) -> String {
        match self {
            Self::Empty => "How long will it take?".into(),
            Self::Invalid => "Try something like 2h, 1h 30m, 1:30 or 2d".into(),
            Self::TooShort => format!("At least {MIN_MINUTES} minutes"),
            Self::TooLong => format!("At most {MAX_DAYS} days"),
        }
    }
}

/// Parses a duration. A bare number counts as hours. Units: d, h, m (and their
/// long forms), combinable as "1d 4h 30m". Decimals are rounded to the minute.
pub fn parse(input: &str) -> Result<Duration, DurationError> {
    let s = input.trim().to_lowercase();
    if s.is_empty() {
        return Err(DurationError::Empty);
    }

    let minutes = if let Some((h, m)) = s.split_once(':') {
        let h: i64 = h.trim().parse().map_err(|_| DurationError::Invalid)?;
        let m: i64 = m.trim().parse().map_err(|_| DurationError::Invalid)?;
        if !(0..60).contains(&m) || h < 0 {
            return Err(DurationError::Invalid);
        }
        h * 60 + m
    } else {
        parse_units(&s)?
    };

    if minutes < MIN_MINUTES {
        Err(DurationError::TooShort)
    } else if minutes > MAX_DAYS * 24 * 60 {
        Err(DurationError::TooLong)
    } else {
        Ok(Duration::minutes(minutes))
    }
}

/// Sums "<number><unit>" pairs into minutes.
fn parse_units(s: &str) -> Result<i64, DurationError> {
    let mut rest = s;
    let mut total = 0.0;
    let mut pairs = 0;

    while !rest.is_empty() {
        let num_len = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(rest.len());
        let number: f64 = rest[..num_len]
            .parse()
            .map_err(|_| DurationError::Invalid)?;
        rest = rest[num_len..].trim_start();

        let unit_len = rest
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(rest.len());
        let per_unit = match &rest[..unit_len] {
            "" | "h" | "hr" | "hrs" | "hour" | "hours" => 60.0,
            "m" | "min" | "mins" | "minute" | "minutes" => 1.0,
            "d" | "day" | "days" => 24.0 * 60.0,
            _ => return Err(DurationError::Invalid),
        };
        // A unit-less number only works on its own: "2" is fine, "1h 30" is not.
        if unit_len == 0 && !(pairs == 0 && rest.is_empty()) {
            return Err(DurationError::Invalid);
        }
        total += number * per_unit;
        pairs += 1;
        rest = rest[unit_len..].trim_start_matches([' ', ',']);
    }

    Ok(total.round() as i64)
}

/// Human-readable form, e.g. "1 d 4 h 30 min".
pub fn format(d: Duration) -> String {
    let days = d.num_days();
    let hours = d.num_hours() % 24;
    let minutes = d.num_minutes() % 60;
    [(days, "d"), (hours, "h"), (minutes, "min")]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, unit)| format!("{n} {unit}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mins(input: &str) -> Result<i64, DurationError> {
        parse(input).map(|d| d.num_minutes())
    }

    #[test]
    fn accepts_common_formats() {
        assert_eq!(mins("2"), Ok(120));
        assert_eq!(mins("1.5"), Ok(90));
        assert_eq!(mins("90m"), Ok(90));
        assert_eq!(mins("1h 30m"), Ok(90));
        assert_eq!(mins("1H30MIN"), Ok(90));
        assert_eq!(mins("1:30"), Ok(90));
        assert_eq!(mins("2 days"), Ok(2 * 24 * 60));
        assert_eq!(mins("1d, 4h"), Ok(28 * 60));
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(mins(""), Err(DurationError::Empty));
        assert_eq!(mins("soon"), Err(DurationError::Invalid));
        assert_eq!(mins("1h 30"), Err(DurationError::Invalid));
        assert_eq!(mins("1:75"), Err(DurationError::Invalid));
        assert_eq!(mins("2x"), Err(DurationError::Invalid));
        assert_eq!(mins("10m"), Err(DurationError::TooShort));
        assert_eq!(mins("15d"), Err(DurationError::TooLong));
    }

    #[test]
    fn formats_readably() {
        assert_eq!(format(Duration::minutes(28 * 60 + 30)), "1 d 4 h 30 min");
        assert_eq!(format(Duration::hours(2)), "2 h");
    }
}
