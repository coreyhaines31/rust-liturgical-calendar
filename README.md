# rust-liturgical-calendar

Rust library that computes Western church-year dates and seasons for a given year.

This is the Rust version of [blood-liturgical-calendar](https://github.com/coreyhaines31/blood-liturgical-calendar), with the same behavior, command-line interface and JSON output. There is also a Go version, [go-liturgical-calendar](https://github.com/coreyhaines31/go-liturgical-calendar).

`churchyear` computes Easter, the movable and principal fixed celebrations, the seasons, the liturgical colors, and the Sunday (A, B, C) and weekday (I, II) lectionary cycles for any year from 1583 to 9999. It also describes a single date: its season, the name of its Sunday or weekday (for example "Third Sunday of Advent"), its week and its color. Everything is computed with integer arithmetic.

**It works with dates only and contains no Bible text.** It bundles no tables or data files, no readings and no Bible translation. It makes no network calls and has no accounts, analytics or telemetry.

It has two parts, both in one Cargo package named `churchyear`:

- a **library** (`src/lib.rs`) that other Rust code can depend on.
- a **command**, `churchyear` (`src/main.rs`), with text and `--json` output.

## Build

You need Rust 1.85 or later (the minimum supported version, set as `rust-version` in `Cargo.toml`).

```sh
cargo build --release          # builds target/release/churchyear
cargo test                     # runs the tests, with no network access
sh tools/smoke.sh              # smoke-tests the release binary
cargo install --path .         # installs churchyear into ~/.cargo/bin
```

## Dependencies

The library and command use [serde](https://serde.rs) (with `derive`) and [serde_json](https://github.com/serde-rs/json) to write and read the JSON reports. Everything else uses only the standard library. `Cargo.lock` is committed so builds use the same versions.

## Run the command

```text
churchyear [--json] <year>
churchyear [--json] --date <YYYY-MM-DD>
```

```sh
churchyear 2026                     # the 2026 calendar: Easter, celebrations, seasons, cycles
churchyear --date 2026-12-25        # what the church year says about one date
churchyear --json 2027              # the 2027 calendar as JSON
churchyear --json --date 2026-12-13
churchyear 2026-12-13               # a bare YYYY-MM-DD argument works too
churchyear --help
```

```text
$ churchyear --date 2026-12-13
2026-12-13 (Sunday)
  Name:     Third Sunday of Advent
  Season:   Advent
  Week:     3
  Color:    violet (or rose)
  Year:     liturgical year 2027, Sunday cycle B, weekday cycle I
```

`churchyear --json --date` prints `date`, `weekday`, `season` (a key such as `ordinary_time`), `season_name`, `name`, `celebration` (a key such as `easter`, or `null`), `week` (or `null`), `color`, `alt_color`, `liturgical_year`, `sunday_cycle` and `weekday_cycle`. `churchyear --json <year>` prints `year`, `liturgical_year`, `liturgical_year_start`, `easter`, `orthodox_easter`, the cycles, a `celebrations` list (`key`, `name`, `date`, `weekday`, `color`) and a `seasons` list (`season`, `name`, `start`, `end`, `color`). A color is `null` where no single color applies.

The command exits with status 0 on success, 1 for a date or year that does not exist or is out of range (such as `2026-02-29` or `1582`), and 2 for a usage error such as an unknown option.

## Use the library

Add the package as a dependency, for example from a Git commit:

```toml
[dependencies]
churchyear = { git = "https://github.com/coreyhaines31/rust-liturgical-calendar", rev = "<commit SHA>" }
```

Then call it:

```rust
use churchyear::{advent_sunday, day_report, describe, easter, parse_date, BadDate, Color, Season};

fn main() -> Result<(), BadDate> {
    let easter = easter(2026)?; // 2026-04-05
    let advent = advent_sunday(2026)?; // 2026-11-29
    let day = describe(parse_date("2026-12-13")?)?;
    assert_eq!(day.name, "Third Sunday of Advent");
    assert_eq!(day.season, Season::Advent);
    assert_eq!((day.color, day.alt_color), (Some(Color::Violet), Some(Color::Rose)));
    assert_eq!(day.sunday_cycle, "B");
    println!("{easter} {advent} {}", day.name);

    // The JSON-ready reports serialize with serde.
    let report = day_report(parse_date("2026-12-25")?)?;
    assert_eq!(report.celebration.as_deref(), Some("christmas"));

    // A date that does not exist is an error with a message that says why.
    let err = parse_date("2026-02-29").unwrap_err();
    assert_eq!(err.message, "day 29 is not in February 2026, which has 28 days");
    Ok(())
}
```

The main entry points:

| Function | Returns |
|---|---|
| `easter(year)`, `orthodox_easter(year)`, `julian_easter(year)` | Western Easter; Orthodox Easter as a Gregorian date; Orthodox Easter as a Julian date |
| `ash_wednesday`, `palm_sunday`, `maundy_thursday`, `good_friday`, `holy_saturday`, `ascension`, `pentecost`, `trinity_sunday` | The days counted from Easter (−46, −7, −3, −2, −1, +39, +49, +56) |
| `advent_sunday`, `christ_the_king`, `christmas`, `holy_family`, `epiphany`, `baptism_of_the_lord` | The fixed and Sunday-anchored celebrations |
| `celebrations(year)`, `seasons(year)`, `church_year(year)` | A year's celebrations, its seasons from January 1 to December 31, or both together with the cycles |
| `season_of(date)`, `describe(date)`, `liturgical_year(date)` | A date's season; its full `Day` description; the liturgical year it belongs to |
| `sunday_cycle(ly)`, `weekday_cycle(ly)` | `"A"`, `"B"` or `"C"`; `"I"` or `"II"` |
| `year_report(year)`, `day_report(date)` | Serde-serializable structs, as the command prints with `--json` |
| `Date::new`, `parse_date` (or `str::parse::<Date>`), `parse_year`, `is_leap_year`, `Date::plus`, `Date::minus`, `Date::weekday`, `Date::iso` (or `Display`) | Gregorian date helpers. Dates compare in calendar order. |

Functions that take a year or date return `Err(BadDate { message })` for a year outside 1583 to 9999 or a date that does not exist. `BadDate` implements `std::error::Error`.

## Conventions

Calendars differ between traditions. This library follows the **post-1969 Roman Rite (General Roman Calendar)**. For the dates it computes, the Revised Common Lectionary used by many Anglican, Lutheran and other Protestant churches follows the same pattern. Where traditions differ, the Roman choice is used:

- **Western Easter** uses the Anonymous Gregorian algorithm as given by Meeus ("Astronomical Algorithms", 1991), after Jones and Butcher (1876).
- **Advent Sunday** is the fourth Sunday before Christmas Day. That is always the Sunday nearest St Andrew's Day (November 30), between November 27 and December 3.
- **Epiphany** is kept on January 6. It is not moved to a Sunday, as some national conferences move it.
- **The Baptism of the Lord** is the first Sunday after January 6 (January 7 to 13), and it closes Christmastide. Some churches that keep Epiphany on a Sunday move the Baptism to the Monday after; this library does not.
- **The Ascension** is on Thursday, 39 days after Easter, not moved to the following Sunday.
- **Seasons:** Advent runs from Advent Sunday to December 24. Christmastide runs from December 25 to the Baptism of the Lord. Lent runs from Ash Wednesday to the Wednesday of Holy Week. The Paschal Triduum covers Maundy Thursday to Holy Saturday. Eastertide runs from Easter Sunday through Pentecost. Ordinary Time covers the rest of the year. The Easter Vigil, on the evening of Holy Saturday, is not modelled separately.
- **Weeks:** Ordinary Time is numbered the Roman way, so its last week before Advent is always the 34th. After Pentecost, the weeks resume at whatever number makes that true, and some numbers are skipped. The days from Ash Wednesday to the following Saturday are "after Ash Wednesday" (week 0). Palm Sunday week is "Holy Week", the week after Easter Sunday is "in the Octave of Easter", and Pentecost carries no week number.
- **Colors** follow the Roman Missal's General Instruction (no. 346). Advent and Lent are violet, Christmastide and Eastertide white, and Ordinary Time green. Palm Sunday, Good Friday and Pentecost are red. Ash Wednesday is violet, and Maundy Thursday, Easter, Ascension, Trinity Sunday, Christ the King and the Christmas feasts are white. Rose is given as a permitted alternative (`alt_color`) on the Third Sunday of Advent and the Fourth Sunday of Lent. The Triduum as a season and Holy Saturday as a day have no single color (`null`). Other traditions use other colors (for example blue for Advent, or purple instead of violet), so treat these as the Roman defaults.
- **Lectionary cycles:** a liturgical year starts on Advent Sunday and is named for the calendar year it ends in. The Sunday cycle is A when that year divided by 3 leaves remainder 1, B for 2, and C for 0, so 2026 is A and 2027 is B. The Roman weekday cycle is I in odd years and II in even years. The Revised Common Lectionary uses the same Sunday letters.
- **Celebrations included:** Mary, Mother of God (January 1), Epiphany, the Baptism of the Lord, Ash Wednesday, Palm Sunday, Maundy Thursday, Good Friday, Holy Saturday, Easter, Ascension, Pentecost, Trinity Sunday, Christ the King, Advent Sunday, Christmas Day and the Holy Family. The Holy Family falls on the Sunday between December 26 and 31, or on December 30 when Christmas Day is a Sunday.

### Eastern Orthodox dates

**Only Orthodox Easter is included.** `orthodox_easter(year)` computes Pascha with Meeus's Julian algorithm and converts it to the Gregorian calendar through day counts. For example, it gives 2026-04-12 and 2027-05-02. The library does not compute the rest of the Orthodox calendar: no Orthodox seasons, fasts, feasts, colors or week names.

## Limits of v1

- Years 1583 to 9999 only, in the proleptic Gregorian calendar. Earlier years used the Julian calendar in the West and are refused.
- One calendar convention (Roman Rite, shared by the Revised Common Lectionary for these dates). It has no options for Epiphany or Ascension on Sunday, or for Anglican or Lutheran names such as "Sundays after Trinity" or "Sundays after Epiphany".
- No saints' days, other fixed feasts, or transfers when a feast collides with a Sunday or with Holy Week. For example, the Annunciation and St Joseph are not included. Only the celebrations listed above name a day.
- No readings. For appointed readings by date, as references, see [rust-lectionary](https://github.com/coreyhaines31/rust-lectionary).
- English names only.

## Tests

`cargo test` runs 35 local tests and the README example, with no network access. They check:

- the known Easter dates 2024-03-31, 2025-04-20, 2026-04-05, 2027-03-28 and 2038-04-25, plus other years and both range ends, and that every Easter from 1583 to 9999 is a Sunday between March 22 and April 25
- Orthodox Easter for known years
- Advent Sunday (2026-11-29, and its earliest and latest dates), and that every year's Advent Sunday is within three days of November 30
- Ash Wednesday and Pentecost, including Ash Wednesday counted back over a leap day
- season boundaries, and that each year's seasons cover January 1 to December 31 without gaps
- day names, weeks, colors and cycles
- leap years, including 1900, 2000 and 2100, and day-count round trips for every date from 1583 to 9999
- invalid dates, years and command-line arguments, with their messages and exit statuses, both through the argument parser and by running the built binary

`tools/smoke.sh` runs the release binary through a few known answers and its exit statuses; CI runs it after the build.

While this was built, the command's output was compared byte for byte (stdout, stderr and exit status) with the Blood version's for every year from 1583 to 9999 as text and JSON, for about 5,500 dates, and for about 55 invalid or unusual argument lists, with no differences. That check needs the Blood toolchain and is not part of the test suite.

## Data source and license

This library bundles **no data**: every date is computed by the algorithms named above, so there is no third-party data license to record. It contains no calendar tables, no lectionary tables, and no Bible text. The code is MIT licensed; see [LICENSE](LICENSE).

## Related

[Scholion Bible](https://scholionbible.com) is a free study Bible.

## Other Rust church libraries

- [rust-versification](https://github.com/coreyhaines31/rust-versification): a versification mapper that converts Bible references between numbering systems
- [rust-cross-references](https://github.com/coreyhaines31/rust-cross-references): looks up public-domain Treasury of Scripture Knowledge cross references for a verse
- [rust-strongs](https://github.com/coreyhaines31/rust-strongs): looks up public-domain Strong's Hebrew and Greek dictionary entries by number
- [rust-lectionary](https://github.com/coreyhaines31/rust-lectionary): returns the appointed readings for a date from the 1871 revision of the 1662 Book of Common Prayer Table of Lessons, as references
