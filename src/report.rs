//! JSON-ready reports of a church year and of one date, with dates as `YYYY-MM-DD` text
//! and seasons and colors as lowercase keys. Serialize them with `serde_json`.

use serde::{Deserialize, Serialize};

use crate::calendar::{church_year, Color};
use crate::date::{weekday_name, BadDate, Date};
use crate::day::describe;

/// One celebration in a [`YearReport`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CelebrationReport {
    pub key: String,
    pub name: String,
    pub date: String,
    pub weekday: String,
    pub color: Option<String>,
}

/// One season in a [`YearReport`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeasonReport {
    pub season: String,
    pub name: String,
    pub start: String,
    pub end: String,
    pub color: Option<String>,
}

/// A calendar year's dates, seasons and cycles.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct YearReport {
    pub year: u32,
    pub liturgical_year: u32,
    pub liturgical_year_start: String,
    pub sunday_cycle: String,
    pub weekday_cycle: String,
    pub next_liturgical_year: u32,
    pub next_sunday_cycle: String,
    pub easter: String,
    pub orthodox_easter: String,
    pub celebrations: Vec<CelebrationReport>,
    pub seasons: Vec<SeasonReport>,
}

/// One date's season, name, week, colors and cycles.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayReport {
    pub date: String,
    pub weekday: String,
    pub season: String,
    pub season_name: String,
    pub name: String,
    pub celebration: Option<String>,
    pub week: Option<u32>,
    pub color: Option<String>,
    pub alt_color: Option<String>,
    pub liturgical_year: u32,
    pub sunday_cycle: String,
    pub weekday_cycle: String,
}

fn color_name(c: Option<Color>) -> Option<String> {
    c.map(|color| color.name().to_string())
}

/// The report for a calendar year.
pub fn year_report(year: u32) -> Result<YearReport, BadDate> {
    let cy = church_year(year)?;
    let celebrations = cy
        .celebrations
        .iter()
        .map(|c| CelebrationReport {
            key: c.key.to_string(),
            name: c.name.to_string(),
            date: c.date.iso(),
            weekday: weekday_name(c.date.weekday()).to_string(),
            color: color_name(c.color),
        })
        .collect();
    let seasons = cy
        .seasons
        .iter()
        .map(|s| SeasonReport {
            season: s.season.key().to_string(),
            name: s.season.name().to_string(),
            start: s.start.iso(),
            end: s.end.iso(),
            color: color_name(s.season.color()),
        })
        .collect();
    // The previous Advent Sunday, computed directly so 1583 still has one.
    let start = Date {
        year: year - 1,
        month: 12,
        day: 24,
    }
    .sunday_on_or_before()
    .minus(21);
    Ok(YearReport {
        year,
        liturgical_year: cy.liturgical_year,
        liturgical_year_start: start.iso(),
        sunday_cycle: cy.sunday_cycle.to_string(),
        weekday_cycle: cy.weekday_cycle.to_string(),
        next_liturgical_year: year + 1,
        next_sunday_cycle: cy.next_sunday_cycle.to_string(),
        easter: cy.easter.iso(),
        orthodox_easter: cy.orthodox_easter.iso(),
        celebrations,
        seasons,
    })
}

/// The report for one date.
pub fn day_report(d: Date) -> Result<DayReport, BadDate> {
    let day = describe(d)?;
    Ok(DayReport {
        date: d.iso(),
        weekday: weekday_name(day.weekday).to_string(),
        season: day.season.key().to_string(),
        season_name: day.season.name().to_string(),
        name: day.name,
        celebration: day.celebration.map(str::to_string),
        week: (day.week != 0).then_some(day.week),
        color: color_name(day.color),
        alt_color: color_name(day.alt_color),
        liturgical_year: day.liturgical_year,
        sunday_cycle: day.sunday_cycle.to_string(),
        weekday_cycle: day.weekday_cycle.to_string(),
    })
}
