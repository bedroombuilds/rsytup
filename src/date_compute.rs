//! Collection of helper functions to do necessary date computation
// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: © 2021 Michael Kefeder
use jiff::civil::{Date, DateTime, Weekday};
use jiff::fmt::strtime::BrokenDownTime;
use jiff::ToSpan;

/// `Date` from ISO 8601 string
pub fn parse_iso_date(d: &str) -> Result<Date, jiff::Error> {
    d.parse::<Date>()
}

/// `DateTime` from ISO 8601 string, time optional, `T` or space date-time separator
pub fn parse_iso_datetime(d: &str) -> Result<DateTime, jiff::Error> {
    d.parse::<DateTime>()
}

/// `Weekday` from its name, either the short (`fri`) or the long (`friday`)
/// form, case-insensitive. Mirrors the previous `chrono::Weekday: FromStr`
/// behaviour, which `jiff::civil::Weekday` does not provide.
pub fn parse_weekday(s: &str) -> Result<Weekday, jiff::Error> {
    for format in ["%A", "%a"] {
        if let Ok(time) = BrokenDownTime::parse(format, s)
            && let Some(weekday) = time.weekday()
        {
            return Ok(weekday);
        }
    }
    Err(jiff::Error::from_args(format_args!(
        "not a weekday name, expected e.g. `monday` or `mon`"
    )))
}

/// computes the next upcoming requested weekday from start-date
pub fn coming_weekday(start: Date, weekday: Weekday) -> Date {
    // `nth_weekday(1, ..)` is the first occurrence strictly after `start`, so a
    // `start` that already falls on `weekday` yields `start + 1 week`. It only
    // fails on overflow near `Date::MAX`; fall back to `start` there, matching
    // the previous implementation's unreachable fallback.
    start.nth_weekday(1, weekday).unwrap_or(start)
}

/// Weeks after start-date
pub fn add_weeks(start: Date, weeks: u8) -> Date {
    start + (weeks as i64).weeks()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coming_weekdays() {
        let thu = parse_iso_date("2021-09-02").unwrap();
        let fri = coming_weekday(thu, Weekday::Friday);
        assert_eq!(fri, parse_iso_date("2021-09-03").unwrap());
        let already_fri = parse_iso_date("2021-09-03").unwrap();
        let fri = coming_weekday(already_fri, Weekday::Friday);
        assert_eq!(fri, parse_iso_date("2021-09-10").unwrap());
    }

    #[test]
    fn test_add_weeks() {
        let thu = parse_iso_date("2021-09-02").unwrap();
        let thu_p1w = add_weeks(thu, 1);
        assert_eq!(thu_p1w, parse_iso_date("2021-09-09").unwrap());
    }

    #[test]
    fn test_parse_wo_time() {
        let thu1 = parse_iso_datetime("2021-09-02").unwrap();
        let thu2 = parse_iso_datetime("2021-09-02 00:00:00").unwrap();
        assert_eq!(thu1, thu2);
    }

    #[test]
    fn test_parse_with_t_separator() {
        let thu1 = parse_iso_datetime("2021-09-02T08:00:00").unwrap();
        let thu2 = parse_iso_datetime("2021-09-02 08:00:00").unwrap();
        assert_eq!(thu1, thu2);
    }

    #[test]
    fn test_parse_weekday_short_and_long() {
        assert_eq!(parse_weekday("friday").unwrap(), Weekday::Friday);
        assert_eq!(parse_weekday("fri").unwrap(), Weekday::Friday);
        assert_eq!(parse_weekday("FRIDAY").unwrap(), Weekday::Friday);
        assert!(parse_weekday("frid").is_err());
        assert!(parse_weekday("nonsense").is_err());
    }
}
