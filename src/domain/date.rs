//! Scenario calendar dates (no timezone — GEN-010 uses established effective dates).

use std::fmt;

/// Gregorian calendar date used for charge ages and scenario clocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DateError {
    InvalidMonth(u8),
    InvalidDay { year: i32, month: u8, day: u8 },
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DateError::InvalidMonth(m) => write!(f, "invalid month {m}"),
            DateError::InvalidDay { year, month, day } => {
                write!(f, "invalid date {year:04}-{month:02}-{day:02}")
            }
        }
    }
}

impl std::error::Error for DateError {}

impl CalendarDate {
    pub fn try_new(year: i32, month: u8, day: u8) -> Result<Self, DateError> {
        if !(1..=12).contains(&month) {
            return Err(DateError::InvalidMonth(month));
        }
        let max_day = days_in_month(year, month);
        if day == 0 || day > max_day {
            return Err(DateError::InvalidDay { year, month, day });
        }
        Ok(Self { year, month, day })
    }

    /// Inclusive calendar-day difference: `self - earlier` in days.
    /// Negative when `self` is before `earlier` (invalid charge age for BIL-003).
    pub fn days_since(self, earlier: Self) -> i32 {
        julian_day(self) - julian_day(earlier)
    }
}

impl fmt::Display for CalendarDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Proleptic Gregorian → Julian day number (integer).
fn julian_day(d: CalendarDate) -> i32 {
    let y = d.year;
    let m = i32::from(d.month);
    let day = i32::from(d.day);
    let a = (14 - m) / 12;
    let y = y + 4800 - a;
    let m = m + 12 * a - 3;
    day + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_dates() {
        assert!(CalendarDate::try_new(2024, 2, 30).is_err());
        assert!(CalendarDate::try_new(2024, 13, 1).is_err());
        assert!(CalendarDate::try_new(2024, 2, 29).is_ok());
    }

    #[test]
    fn inclusive_window_boundary() {
        let charge = CalendarDate::try_new(2024, 1, 1).unwrap();
        let day_30 = CalendarDate::try_new(2024, 1, 31).unwrap();
        let day_31 = CalendarDate::try_new(2024, 2, 1).unwrap();
        assert_eq!(day_30.days_since(charge), 30);
        assert_eq!(day_31.days_since(charge), 31);
    }
}
