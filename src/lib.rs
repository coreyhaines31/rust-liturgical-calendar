//! Western church-year dates and seasons, computed for any year from 1583 to 9999.
//!
//! Everything is computed with integer arithmetic: the library bundles no data, makes no
//! network calls, and works only with dates. It contains no Bible text and no readings.

mod calendar;
mod date;
mod day;
mod easter;
mod report;

pub use calendar::{
    advent_sunday, ascension, ash_wednesday, baptism_of_the_lord, celebrations, christ_the_king,
    christmas, church_year, epiphany, good_friday, holy_family, holy_saturday, liturgical_year,
    maundy_thursday, palm_sunday, pentecost, season_of, seasons, sunday_cycle, trinity_sunday,
    weekday_cycle, Celebration, ChurchYear, Color, Season, SeasonSpan,
};
pub use date::{
    check_year, days_between, days_in_month, is_leap_year, month_name, parse_date, parse_year,
    weekday_name, BadDate, Date, MAX_YEAR, MIN_YEAR,
};
pub use day::{describe, ordinal, Day};
pub use easter::{easter, julian_easter, julian_to_gregorian, orthodox_easter};
pub use report::{day_report, year_report, CelebrationReport, DayReport, SeasonReport, YearReport};

// Compiles and runs the README's Rust example as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
