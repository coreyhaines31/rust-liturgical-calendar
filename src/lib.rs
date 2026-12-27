//! Western church-year dates and seasons, computed for any year from 1583 to 9999.
//!
//! Everything is computed with integer arithmetic: the library bundles no data, makes no
//! network calls, and works only with dates. It contains no Bible text and no readings.

mod date;
mod easter;

pub use date::{
    check_year, days_between, days_in_month, is_leap_year, month_name, parse_date, parse_year,
    weekday_name, BadDate, Date, MAX_YEAR, MIN_YEAR,
};
pub use easter::{easter, julian_easter, julian_to_gregorian, orthodox_easter};
