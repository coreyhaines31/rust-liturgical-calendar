//! The Western church year: its seasons, liturgical colors, principal movable and fixed
//! celebrations, and the Sunday (A, B, C) and weekday (I, II) cycles.
//!
//! Conventions follow the post-1969 Roman Rite General Roman Calendar, which the
//! Revised Common Lectionary used by many Anglican and Lutheran churches shares for these
//! dates: Epiphany is kept on January 6, the Baptism of the Lord on the Sunday after it,
//! and the Ascension on the Thursday 39 days after Easter (none of them moved to a Sunday).

use crate::date::{BadDate, Date};
use crate::easter::{easter, orthodox_easter};

/// A season of the church year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Season {
    Advent,
    Christmas,
    OrdinaryTime,
    Lent,
    Triduum,
    Easter,
}

/// A liturgical color, as named in the Roman Missal's General Instruction (no. 346).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    White,
    Red,
    Green,
    Violet,
    Rose,
}

impl Season {
    /// The season's display name, such as `"Ordinary Time"`.
    pub fn name(self) -> &'static str {
        match self {
            Season::Advent => "Advent",
            Season::Christmas => "Christmastide",
            Season::OrdinaryTime => "Ordinary Time",
            Season::Lent => "Lent",
            Season::Triduum => "Paschal Triduum",
            Season::Easter => "Eastertide",
        }
    }

    /// A stable lowercase key for the season, such as `"ordinary_time"`.
    pub fn key(self) -> &'static str {
        match self {
            Season::Advent => "advent",
            Season::Christmas => "christmas",
            Season::OrdinaryTime => "ordinary_time",
            Season::Lent => "lent",
            Season::Triduum => "triduum",
            Season::Easter => "easter",
        }
    }

    /// The season's color, or `None` for the Triduum, whose three days each have their own.
    pub fn color(self) -> Option<Color> {
        match self {
            Season::Advent | Season::Lent => Some(Color::Violet),
            Season::Christmas | Season::Easter => Some(Color::White),
            Season::OrdinaryTime => Some(Color::Green),
            Season::Triduum => None,
        }
    }
}

impl Color {
    /// The color's lowercase name, such as `"violet"`.
    pub fn name(self) -> &'static str {
        match self {
            Color::White => "white",
            Color::Red => "red",
            Color::Green => "green",
            Color::Violet => "violet",
            Color::Rose => "rose",
        }
    }
}

/// One dated celebration of the church year. `color` is `None` when no single color
/// applies (Holy Saturday has no Mass by day).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Celebration {
    /// A stable lowercase key, such as `"ash_wednesday"`.
    pub key: &'static str,
    /// The English name, such as `"Ash Wednesday"`.
    pub name: &'static str,
    pub date: Date,
    pub color: Option<Color>,
}

/// One season's run of days, both ends included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeasonSpan {
    pub season: Season,
    pub start: Date,
    pub end: Date,
}

/// Everything the library computes for one calendar year.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChurchYear {
    /// The calendar year, January 1 to December 31.
    pub year: u32,
    /// Western (Gregorian) Easter Sunday.
    pub easter: Date,
    /// Eastern Orthodox Easter Sunday, as a Gregorian date.
    pub orthodox_easter: Date,
    /// The principal celebrations falling in the calendar year, in date order.
    pub celebrations: Vec<Celebration>,
    /// The seasons covering January 1 to December 31, in order. The first and last are
    /// clipped to the calendar year; Christmastide carries over into the next year.
    pub seasons: Vec<SeasonSpan>,
    /// The liturgical year in progress on January 1 (it began the previous Advent).
    pub liturgical_year: u32,
    /// Its Sunday lectionary cycle: `"A"`, `"B"` or `"C"`.
    pub sunday_cycle: &'static str,
    /// Its weekday lectionary cycle: `"I"` or `"II"`.
    pub weekday_cycle: &'static str,
    /// The Sunday cycle that begins on this year's Advent Sunday.
    pub next_sunday_cycle: &'static str,
}

/// Christmas Day, December 25.
pub fn christmas(year: u32) -> Result<Date, BadDate> {
    Date::new(year, 12, 25)
}

/// The Epiphany of the Lord, kept on January 6.
pub fn epiphany(year: u32) -> Result<Date, BadDate> {
    Date::new(year, 1, 6)
}

/// The Baptism of the Lord: the first Sunday after January 6 (January 7 to 13).
pub fn baptism_of_the_lord(year: u32) -> Result<Date, BadDate> {
    Ok(epiphany(year)?.sunday_after())
}

/// Ash Wednesday, 46 days before Easter.
pub fn ash_wednesday(year: u32) -> Result<Date, BadDate> {
    Ok(easter(year)?.minus(46))
}

/// Palm Sunday, the Sunday before Easter.
pub fn palm_sunday(year: u32) -> Result<Date, BadDate> {
    Ok(easter(year)?.minus(7))
}

/// Maundy (Holy) Thursday, three days before Easter.
pub fn maundy_thursday(year: u32) -> Result<Date, BadDate> {
    Ok(easter(year)?.minus(3))
}

/// Good Friday, two days before Easter.
pub fn good_friday(year: u32) -> Result<Date, BadDate> {
    Ok(easter(year)?.minus(2))
}

/// Holy Saturday, the day before Easter.
pub fn holy_saturday(year: u32) -> Result<Date, BadDate> {
    Ok(easter(year)?.minus(1))
}

/// The Ascension of the Lord, the Thursday 39 days after Easter.
pub fn ascension(year: u32) -> Result<Date, BadDate> {
    Ok(easter(year)?.plus(39))
}

/// Pentecost, the Sunday 49 days after Easter.
pub fn pentecost(year: u32) -> Result<Date, BadDate> {
    Ok(easter(year)?.plus(49))
}

/// Trinity Sunday, the Sunday after Pentecost.
pub fn trinity_sunday(year: u32) -> Result<Date, BadDate> {
    Ok(easter(year)?.plus(56))
}

/// Advent Sunday, the First Sunday of Advent: the fourth Sunday before Christmas Day,
/// which is also the Sunday nearest St Andrew's Day (November 30), from November 27 to
/// December 3.
pub fn advent_sunday(year: u32) -> Result<Date, BadDate> {
    Ok(Date::new(year, 12, 24)?.sunday_on_or_before().minus(21))
}

/// Christ the King, the last Sunday before Advent.
pub fn christ_the_king(year: u32) -> Result<Date, BadDate> {
    Ok(advent_sunday(year)?.minus(7))
}

/// The Holy Family: the Sunday between December 26 and 31, or December 30 when
/// Christmas Day is a Sunday and there is none.
pub fn holy_family(year: u32) -> Result<Date, BadDate> {
    let c = christmas(year)?;
    if c.weekday() == 0 {
        Date::new(year, 12, 30)
    } else {
        Ok(c.sunday_after())
    }
}

/// The Sunday lectionary cycle for a liturgical year (named for the calendar year it ends
/// in): `"A"` when the year leaves remainder 1 when divided by 3, `"B"` for 2, `"C"` for 0.
pub fn sunday_cycle(liturgical_year: u32) -> &'static str {
    match liturgical_year % 3 {
        1 => "A",
        2 => "B",
        _ => "C",
    }
}

/// The weekday lectionary cycle for a liturgical year: `"I"` in odd years, `"II"` in even
/// ones.
pub fn weekday_cycle(liturgical_year: u32) -> &'static str {
    if liturgical_year % 2 == 1 {
        "I"
    } else {
        "II"
    }
}

/// The liturgical year a date belongs to, named for the calendar year it ends in:
/// a date on or after Advent Sunday belongs to the next year.
pub fn liturgical_year(d: Date) -> Result<u32, BadDate> {
    if d < advent_sunday(d.year)? {
        Ok(d.year)
    } else {
        Ok(d.year + 1)
    }
}

/// The principal celebrations of a calendar year, in date order.
pub fn celebrations(year: u32) -> Result<Vec<Celebration>, BadDate> {
    use Color::{Red, Violet, White};
    let e = easter(year)?;
    let c = |key, name, date, color| Celebration {
        key,
        name,
        date,
        color,
    };
    Ok(vec![
        c(
            "mary_mother_of_god",
            "Solemnity of Mary, Mother of God",
            Date::new(year, 1, 1)?,
            Some(White),
        ),
        c(
            "epiphany",
            "Epiphany of the Lord",
            epiphany(year)?,
            Some(White),
        ),
        c(
            "baptism_of_the_lord",
            "Baptism of the Lord",
            baptism_of_the_lord(year)?,
            Some(White),
        ),
        c("ash_wednesday", "Ash Wednesday", e.minus(46), Some(Violet)),
        c("palm_sunday", "Palm Sunday", e.minus(7), Some(Red)),
        c(
            "maundy_thursday",
            "Maundy Thursday",
            e.minus(3),
            Some(White),
        ),
        c("good_friday", "Good Friday", e.minus(2), Some(Red)),
        c("holy_saturday", "Holy Saturday", e.minus(1), None),
        c("easter", "Easter Sunday", e, Some(White)),
        c(
            "ascension",
            "Ascension of the Lord",
            e.plus(39),
            Some(White),
        ),
        c("pentecost", "Pentecost", e.plus(49), Some(Red)),
        c("trinity_sunday", "Trinity Sunday", e.plus(56), Some(White)),
        c(
            "christ_the_king",
            "Christ the King",
            christ_the_king(year)?,
            Some(White),
        ),
        c(
            "advent_sunday",
            "First Sunday of Advent",
            advent_sunday(year)?,
            Some(Violet),
        ),
        c("christmas", "Christmas Day", christmas(year)?, Some(White)),
        c(
            "holy_family",
            "Holy Family",
            holy_family(year)?,
            Some(White),
        ),
    ])
}

/// The seasons that cover January 1 to December 31 of `year`, in order.
pub fn seasons(year: u32) -> Result<Vec<SeasonSpan>, BadDate> {
    let e = easter(year)?;
    let ash = e.minus(46);
    let pent = e.plus(49);
    let baptism = baptism_of_the_lord(year)?;
    let advent = advent_sunday(year)?;
    let xmas = christmas(year)?;
    let span = |season, start, end| SeasonSpan { season, start, end };
    Ok(vec![
        span(Season::Christmas, Date::new(year, 1, 1)?, baptism),
        span(Season::OrdinaryTime, baptism.plus(1), ash.minus(1)),
        span(Season::Lent, ash, e.minus(4)),
        span(Season::Triduum, e.minus(3), e.minus(1)),
        span(Season::Easter, e, pent),
        span(Season::OrdinaryTime, pent.plus(1), advent.minus(1)),
        span(Season::Advent, advent, xmas.minus(1)),
        span(Season::Christmas, xmas, Date::new(year, 12, 31)?),
    ])
}

/// Everything the library computes for one calendar year.
pub fn church_year(year: u32) -> Result<ChurchYear, BadDate> {
    Ok(ChurchYear {
        year,
        easter: easter(year)?,
        orthodox_easter: orthodox_easter(year)?,
        celebrations: celebrations(year)?,
        seasons: seasons(year)?,
        liturgical_year: year,
        sunday_cycle: sunday_cycle(year),
        weekday_cycle: weekday_cycle(year),
        next_sunday_cycle: sunday_cycle(year + 1),
    })
}

/// The season a date falls in.
pub fn season_of(d: Date) -> Result<Season, BadDate> {
    Ok(seasons(d.year)?
        .into_iter()
        .find(|span| span.start <= d && d <= span.end)
        .map_or(Season::OrdinaryTime, |span| span.season))
}
