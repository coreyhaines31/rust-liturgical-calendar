//! Easter computus: Western Easter by the Anonymous Gregorian algorithm
//! (Meeus/Jones/Butcher), and Orthodox Easter by Meeus's Julian algorithm,
//! converted to the Gregorian calendar.

use crate::date::{check_year, BadDate, Date};

/// Western (Gregorian) Easter Sunday for `year`, by the Anonymous Gregorian algorithm as
/// given by Meeus, "Astronomical Algorithms" (1991), after Jones (1876) and Butcher (1876).
pub fn easter(year: u32) -> Result<Date, BadDate> {
    check_year(year)?;
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    // (32 + 2e + 2i - h - k) mod 7, kept non-negative: h is at most 29 and k at most 3.
    let l = (32 + 2 * e + 2 * i + 7 * 5 - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let n = h + l + 114 - 7 * m;
    Ok(Date {
        year,
        month: n / 31,
        day: n % 31 + 1,
    })
}

/// The Julian-calendar date of Orthodox Easter Sunday for `year`, by Meeus's Julian
/// algorithm. The result is a Julian date: convert it with [`julian_to_gregorian`].
pub fn julian_easter(year: u32) -> Result<Date, BadDate> {
    check_year(year)?;
    let a = year % 4;
    let b = year % 7;
    let c = year % 19;
    let d = (19 * c + 15) % 30;
    // (2a + 4b - d + 34) mod 7, kept non-negative: d is at most 29.
    let e = (2 * a + 4 * b + 7 * 5 - d + 34) % 7;
    let n = d + e + 114;
    Ok(Date {
        year,
        month: n / 31,
        day: n % 31 + 1,
    })
}

/// Converts a Julian-calendar date to the Gregorian calendar through day counts.
/// `j` is read as a Julian date even though [`Date`] is otherwise Gregorian.
pub fn julian_to_gregorian(j: Date) -> Date {
    // Days since 1 March of year 0 in the Julian calendar, then shift by the gap
    // between the two calendars' day counts (2 days at that epoch).
    let y = i64::from(j.year) - i64::from(j.month <= 2);
    let mp = i64::from((j.month + 9) % 12);
    let julian_days = 365 * y + y / 4 + (153 * mp + 2) / 5 + i64::from(j.day) - 1;
    Date::from_days(julian_days - 2)
}

/// Eastern Orthodox Easter Sunday for `year`, as a Gregorian (civil) date.
pub fn orthodox_easter(year: u32) -> Result<Date, BadDate> {
    Ok(julian_to_gregorian(julian_easter(year)?))
}
