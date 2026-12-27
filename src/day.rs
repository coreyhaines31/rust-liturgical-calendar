//! Describes one date of the church year: its season, the name of the Sunday or weekday,
//! the week of the season, the liturgical color and the lectionary cycles.

use crate::calendar::{
    advent_sunday, baptism_of_the_lord, celebrations, christ_the_king, liturgical_year, season_of,
    sunday_cycle, weekday_cycle, Color, Season,
};
use crate::date::{days_between, weekday_name, BadDate, Date};
use crate::easter::easter;

/// What the church year says about one date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Day {
    pub date: Date,
    /// 0 for Sunday through 6 for Saturday.
    pub weekday: u32,
    pub season: Season,
    /// The name of the day, such as `"Third Sunday of Advent"`, `"Tuesday of the Second
    /// Week of Lent"` or `"Pentecost"`.
    pub name: String,
    /// The key of the principal celebration on this date, such as `"easter"`.
    pub celebration: Option<&'static str>,
    /// The week of the season, counted the Roman way (Ordinary Time runs 1 to 34);
    /// 0 in Christmastide, the Triduum, on Pentecost, and the days from Ash Wednesday to
    /// the following Saturday.
    pub week: u32,
    /// The liturgical color, or `None` where no single color applies (Holy Saturday).
    pub color: Option<Color>,
    /// A permitted alternative color: rose on the Third Sunday of Advent and the Fourth
    /// Sunday of Lent.
    pub alt_color: Option<Color>,
    /// The liturgical year the date belongs to, named for the calendar year it ends in.
    pub liturgical_year: u32,
    pub sunday_cycle: &'static str,
    pub weekday_cycle: &'static str,
}

/// An English ordinal word from 1 to 39, such as `"Thirty-fourth"`.
pub fn ordinal(n: u32) -> String {
    const UNITS: [&str; 10] = [
        "", "First", "Second", "Third", "Fourth", "Fifth", "Sixth", "Seventh", "Eighth", "Ninth",
    ];
    const LOWER: [&str; 10] = [
        "", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
    ];
    const TEENS: [&str; 10] = [
        "Tenth",
        "Eleventh",
        "Twelfth",
        "Thirteenth",
        "Fourteenth",
        "Fifteenth",
        "Sixteenth",
        "Seventeenth",
        "Eighteenth",
        "Nineteenth",
    ];
    let n = n as usize;
    match n {
        0..=9 => UNITS[n].to_string(),
        10..=19 => TEENS[n - 10].to_string(),
        20 => "Twentieth".to_string(),
        30 => "Thirtieth".to_string(),
        _ => {
            let tens = if n < 30 { "Twenty" } else { "Thirty" };
            format!("{tens}-{}", LOWER[n % 10])
        }
    }
}

/// Whole weeks from `from` to `to`, which must not be earlier.
fn weeks_since(from: Date, to: Date) -> u32 {
    (days_between(from, to) / 7) as u32
}

/// Describes a date: season, day name, week, colors and cycles.
pub fn describe(d: Date) -> Result<Day, BadDate> {
    let year = d.year;
    let season = season_of(d)?;
    let wd = d.weekday();
    let wd_name = weekday_name(wd);
    let sunday = d.sunday_on_or_before();
    let e = easter(year)?;
    let ly = liturgical_year(d)?;

    let mut week = 0;
    let mut alt_color = None;
    let name = match season {
        Season::Advent => {
            week = weeks_since(advent_sunday(year)?, sunday) + 1;
            if wd == 0 {
                if week == 3 {
                    alt_color = Some(Color::Rose);
                }
                format!("{} Sunday of Advent", ordinal(week))
            } else {
                format!("{wd_name} of the {} Week of Advent", ordinal(week))
            }
        }
        Season::Christmas => {
            if d.month == 12 && d.day > 25 {
                format!("{} Day in the Octave of Christmas", ordinal(d.day - 24))
            } else if d.month == 1 && d.day < 6 {
                if wd == 0 {
                    "Second Sunday after Christmas".to_string()
                } else {
                    format!("{wd_name} of Christmastide")
                }
            } else if d.month == 1 {
                format!("{wd_name} after Epiphany")
            } else {
                // Christmas Day, named by its celebration below.
                String::new()
            }
        }
        Season::OrdinaryTime => {
            week = if d < e {
                weeks_since(baptism_of_the_lord(year)?, sunday) + 1
            } else {
                34 - weeks_since(sunday, christ_the_king(year)?)
            };
            if wd == 0 {
                format!("{} Sunday in Ordinary Time", ordinal(week))
            } else {
                format!("{wd_name} of the {} Week in Ordinary Time", ordinal(week))
            }
        }
        Season::Lent => {
            let first_sunday = e.minus(42);
            if d < first_sunday {
                format!("{wd_name} after Ash Wednesday")
            } else {
                week = weeks_since(first_sunday, sunday) + 1;
                if week == 6 {
                    format!("{wd_name} of Holy Week")
                } else if wd == 0 {
                    if week == 4 {
                        alt_color = Some(Color::Rose);
                    }
                    format!("{} Sunday of Lent", ordinal(week))
                } else {
                    format!("{wd_name} of the {} Week of Lent", ordinal(week))
                }
            }
        }
        // Each day of the Triduum is a celebration, named below.
        Season::Triduum => String::new(),
        Season::Easter => {
            // Pentecost closes Eastertide on its fiftieth day and starts no week of its own.
            week = if d == e.plus(49) {
                0
            } else {
                weeks_since(e, sunday) + 1
            };
            if week == 1 {
                format!("{wd_name} in the Octave of Easter")
            } else if wd == 0 {
                format!("{} Sunday of Easter", ordinal(week))
            } else {
                format!("{wd_name} of the {} Week of Easter", ordinal(week))
            }
        }
    };

    let mut day = Day {
        date: d,
        weekday: wd,
        season,
        name,
        celebration: None,
        week,
        color: season.color(),
        alt_color,
        liturgical_year: ly,
        sunday_cycle: sunday_cycle(ly),
        weekday_cycle: weekday_cycle(ly),
    };
    // A principal celebration on this date names the day and sets its color.
    if let Some(c) = celebrations(year)?.into_iter().find(|c| c.date == d) {
        day.name = c.name.to_string();
        day.celebration = Some(c.key);
        day.color = c.color;
    }
    Ok(day)
}
