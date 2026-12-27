//! Proleptic Gregorian calendar dates: validation, ISO 8601 parsing and printing,
//! day arithmetic and weekdays. Every computation here is plain integer arithmetic.

use std::fmt;
use std::str::FromStr;

/// The first year the library accepts: the Gregorian calendar began in October 1582,
/// so 1583 is the first full year its computus applies to.
pub const MIN_YEAR: u32 = 1583;

/// The last year the library accepts, so every date prints as four digits.
pub const MAX_YEAR: u32 = 9999;

/// A date in the Gregorian calendar. Build one with [`Date::new`] or [`parse_date`] so it
/// is valid. Dates order chronologically.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: u32,
    pub month: u32,
    pub day: u32,
}

/// A date, year, or argument the library cannot use, with a message that says why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadDate {
    pub message: String,
}

impl BadDate {
    fn new(message: impl Into<String>) -> Self {
        BadDate {
            message: message.into(),
        }
    }
}

impl fmt::Display for BadDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for BadDate {}

/// True for Gregorian leap years: every fourth year, except centuries not divisible by 400.
pub fn is_leap_year(year: u32) -> bool {
    year % 4 == 0 && year % 100 != 0 || year % 400 == 0
}

/// The number of days in `month` (1 to 12) of `year`, or 0 for a month out of range.
pub fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Fails unless `year` is between [`MIN_YEAR`] and [`MAX_YEAR`].
pub fn check_year(year: u32) -> Result<(), BadDate> {
    if (MIN_YEAR..=MAX_YEAR).contains(&year) {
        Ok(())
    } else {
        Err(BadDate::new(format!(
            "year {year} is outside {MIN_YEAR} to {MAX_YEAR}"
        )))
    }
}

/// True when every byte of `text` is an ASCII digit (and there is at least one).
fn all_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

fn not_iso_date(input: &str) -> BadDate {
    BadDate::new(format!("\"{input}\" is not a YYYY-MM-DD date"))
}

fn parse_digits(text: &str, what: &str, input: &str) -> Result<u32, BadDate> {
    if !all_digits(text) {
        return Err(BadDate::new(format!("\"{input}\" has a non-digit {what}")));
    }
    // At most four digits, so this cannot overflow.
    Ok(text.parse().unwrap_or(0))
}

/// Parses an ISO 8601 calendar date written `YYYY-MM-DD`, such as `2026-12-25`.
pub fn parse_date(input: &str) -> Result<Date, BadDate> {
    let parts: Vec<&str> = input.split('-').collect();
    let [year, month, day] = parts[..] else {
        return Err(not_iso_date(input));
    };
    if year.len() != 4 || month.len() != 2 || day.len() != 2 {
        return Err(not_iso_date(input));
    }
    let year = parse_digits(year, "year", input)?;
    let month = parse_digits(month, "month", input)?;
    let day = parse_digits(day, "day", input)?;
    Date::new(year, month, day)
}

/// Parses a four-digit year such as `2026` and checks it is in range.
pub fn parse_year(input: &str) -> Result<u32, BadDate> {
    if input.len() != 4 || !all_digits(input) {
        return Err(BadDate::new(format!(
            "\"{input}\" is not a four-digit year"
        )));
    }
    let year = input.parse().unwrap_or(0);
    check_year(year)?;
    Ok(year)
}

/// The English name of a weekday from [`Date::weekday`]: 0 is Sunday, 6 is Saturday.
pub fn weekday_name(weekday: u32) -> &'static str {
    match weekday {
        0 => "Sunday",
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        _ => "Saturday",
    }
}

/// The English name of a month from 1 to 12.
pub fn month_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        _ => "December",
    }
}

/// Days from `a` to `b`; negative when `b` is earlier.
pub fn days_between(a: Date, b: Date) -> i64 {
    b.to_days() - a.to_days()
}

impl Date {
    /// Builds a date, failing when the year is out of range or the month or day does not exist.
    pub fn new(year: u32, month: u32, day: u32) -> Result<Date, BadDate> {
        check_year(year)?;
        if !(1..=12).contains(&month) {
            return Err(BadDate::new(format!("month {month} is not 1 to 12")));
        }
        let last = days_in_month(year, month);
        if !(1..=last).contains(&day) {
            return Err(BadDate::new(format!(
                "day {day} is not in {} {year}, which has {last} days",
                month_name(month)
            )));
        }
        Ok(Date { year, month, day })
    }

    /// The date as `YYYY-MM-DD`.
    pub fn iso(self) -> String {
        self.to_string()
    }

    /// Days since 1 March of year 0 in the proleptic Gregorian calendar
    /// (the civil-from-days method: years start in March so the leap day falls last).
    pub fn to_days(self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let mp = i64::from((self.month + 9) % 12);
        365 * y + y / 4 - y / 100 + y / 400 + (153 * mp + 2) / 5 + i64::from(self.day) - 1
    }

    /// The date `n` days after 1 March of year 0; the inverse of [`Date::to_days`].
    /// `n` must not be negative.
    pub fn from_days(n: i64) -> Date {
        let era = n / 146_097;
        let doe = n - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        // The ranges above keep every part small and non-negative.
        Date {
            year: year as u32,
            month: month as u32,
            day: day as u32,
        }
    }

    /// The date `n` days later (earlier when `n` is negative).
    pub fn plus(self, n: i64) -> Date {
        Date::from_days(self.to_days() + n)
    }

    /// The date `n` days earlier.
    pub fn minus(self, n: i64) -> Date {
        Date::from_days(self.to_days() - n)
    }

    /// The day of the week: 0 for Sunday through 6 for Saturday.
    pub fn weekday(self) -> u32 {
        ((self.to_days() + 3) % 7) as u32
    }

    /// The last Sunday on or before this date.
    pub fn sunday_on_or_before(self) -> Date {
        self.minus(i64::from(self.weekday()))
    }

    /// The first Sunday strictly after this date.
    pub fn sunday_after(self) -> Date {
        self.plus(7 - i64::from(self.weekday()))
    }
}

impl fmt::Display for Date {
    /// Writes the date as `YYYY-MM-DD`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for Date {
    type Err = BadDate;

    /// Parses `YYYY-MM-DD` as [`parse_date`] does.
    fn from_str(s: &str) -> Result<Date, BadDate> {
        parse_date(s)
    }
}
