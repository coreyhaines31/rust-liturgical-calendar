//! `churchyear`: prints a year's church calendar, or what the church year says about one date.

use std::io::Write;
use std::process::ExitCode;

use churchyear::{day_report, parse_date, parse_year, year_report, Date, DayReport, YearReport};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The help text. Like the Blood version's, it ends without a final newline.
const USAGE: &str = "\
Usage: churchyear [--json] <year>
       churchyear [--json] --date <YYYY-MM-DD>

Computes the Western church year (Roman Rite conventions, shared by the Revised
Common Lectionary) for a year from 1583 to 9999, or describes one date.

  <year>               Easter, Orthodox Easter, the principal celebrations and the
                       seasons of that calendar year, with their colors and cycles
  --date <YYYY-MM-DD>  The season, day name, week, color and cycles of one date
                       (a bare YYYY-MM-DD argument works too)

Options:
  --json        Print the result as JSON
  -h, --help    Show this help
  --version     Show the version

Exit status: 0 on success, 1 for a date or year that does not exist or is out
of range, 2 for a usage error.";

/// What the command line asked for.
#[derive(Debug, PartialEq, Eq)]
enum Command {
    Year {
        year: u32,
        json: bool,
    },
    Day {
        date: Date,
        json: bool,
    },
    Help,
    Version,
    /// Arguments the command does not understand: exit status 2.
    Usage(String),
    /// A well-formed request for a date or year that does not exist or is out of range:
    /// exit status 1.
    Invalid(String),
}

/// What the command prints and the status it exits with.
#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    stdout: String,
    stderr: String,
    code: u8,
}

fn looks_like_date(a: &str) -> bool {
    a.len() >= 8 && a.contains('-')
}

/// Parses command-line arguments (without the program name).
fn parse_args<I>(args: I) -> Command
where
    I: IntoIterator,
    I::Item: Into<String>,
{
    let usage = |message: &str| Command::Usage(message.to_string());
    let mut args = args.into_iter().map(Into::into);
    let mut json = false;
    let mut date_text = String::new();
    let mut year_text = String::new();
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => return Command::Help,
            "--version" => return Command::Version,
            "--json" => {
                json = true;
                continue;
            }
            _ => {}
        }
        let value = if a == "--date" {
            match args.next() {
                Some(v) => Some(v),
                None => return usage("--date needs a YYYY-MM-DD date"),
            }
        } else {
            a.strip_prefix("--date=").map(str::to_string)
        };
        if value.is_none() && a.starts_with('-') && a.len() > 1 {
            return Command::Usage(format!("unknown option {a}"));
        }
        if !date_text.is_empty() || !year_text.is_empty() {
            return usage("give one year or one date");
        }
        match value {
            Some(v) if v.is_empty() => return usage("--date needs a YYYY-MM-DD date"),
            Some(v) => date_text = v,
            None if looks_like_date(&a) => date_text = a,
            None => year_text = a,
        }
    }
    if !date_text.is_empty() {
        return match parse_date(&date_text) {
            Ok(date) => Command::Day { date, json },
            Err(e) => Command::Invalid(e.message),
        };
    }
    if year_text.is_empty() {
        return usage("missing a year or --date");
    }
    match parse_year(&year_text) {
        Ok(year) => Command::Year { year, json },
        Err(e) => Command::Invalid(e.message),
    }
}

fn color_text(c: &Option<String>) -> &str {
    c.as_deref().unwrap_or("(no single color)")
}

/// The plain-text calendar for a year.
fn render_year(rep: &YearReport) -> String {
    let mut out = format!(
        "Church year {} (Western; Roman Rite conventions)\n\n\
         Liturgical year {}: Sunday cycle {}, weekday cycle {} (began {})\n\
         Liturgical year {}: Sunday cycle {}, begins on Advent Sunday\n\n\
         Easter:          {}\n\
         Orthodox Easter: {} (Julian computus, given as a Gregorian date)\n\n\
         Celebrations\n",
        rep.year,
        rep.liturgical_year,
        rep.sunday_cycle,
        rep.weekday_cycle,
        rep.liturgical_year_start,
        rep.next_liturgical_year,
        rep.next_sunday_cycle,
        rep.easter,
        rep.orthodox_easter,
    );
    for c in &rep.celebrations {
        out += &format!(
            "  {}  {}  {:<34} {}\n",
            c.date,
            &c.weekday[..3],
            c.name,
            color_text(&c.color)
        );
    }
    out += "\nSeasons\n";
    for s in &rep.seasons {
        out += &format!(
            "  {} to {}  {:<16} {}\n",
            s.start,
            s.end,
            s.name,
            color_text(&s.color)
        );
    }
    out
}

/// The plain-text description of one date.
fn render_day(rep: &DayReport) -> String {
    let mut out = format!("{} ({})\n", rep.date, rep.weekday);
    out += &format!("  Name:     {}\n", rep.name);
    out += &format!("  Season:   {}\n", rep.season_name);
    if let Some(w) = rep.week {
        out += &format!("  Week:     {w}\n");
    }
    let mut color = color_text(&rep.color).to_string();
    if let Some(alt) = &rep.alt_color {
        color += &format!(" (or {alt})");
    }
    out += &format!("  Color:    {color}\n");
    out += &format!(
        "  Year:     liturgical year {}, Sunday cycle {}, weekday cycle {}\n",
        rep.liturgical_year, rep.sunday_cycle, rep.weekday_cycle
    );
    out
}

fn ok(stdout: String) -> Outcome {
    Outcome {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}

fn fail(message: &str, code: u8) -> Outcome {
    Outcome {
        stdout: String::new(),
        stderr: format!("churchyear: {message}\n"),
        code,
    }
}

fn to_json<T: serde::Serialize>(value: &T) -> String {
    // The reports hold only strings, numbers and options, which always serialize.
    serde_json::to_string_pretty(value).expect("reports serialize") + "\n"
}

/// The output and exit status for a parsed command.
fn run(cmd: Command) -> Outcome {
    match cmd {
        Command::Help => ok(USAGE.to_string()),
        Command::Version => ok(format!("churchyear {VERSION}\n")),
        Command::Usage(message) => fail(&format!("{message}\n{USAGE}"), 2),
        Command::Invalid(message) => fail(&message, 1),
        Command::Year { year, json } => match year_report(year) {
            Ok(rep) if json => ok(to_json(&rep)),
            Ok(rep) => ok(render_year(&rep)),
            Err(e) => fail(&e.message, 1),
        },
        Command::Day { date, json } => match day_report(date) {
            Ok(rep) if json => ok(to_json(&rep)),
            Ok(rep) => ok(render_day(&rep)),
            Err(e) => fail(&e.message, 1),
        },
    }
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned());
    let outcome = run(parse_args(args));
    // A closed stdout or stderr (as in `churchyear 2026 | head`) is not an error worth
    // reporting; the exit status still says what happened.
    if !outcome.stdout.is_empty() {
        let _ = std::io::stdout().write_all(outcome.stdout.as_bytes());
    }
    if !outcome.stderr.is_empty() {
        let _ = writeln!(std::io::stderr(), "{}", outcome.stderr.trim());
    }
    ExitCode::from(outcome.code)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn christmas() -> Date {
        Date {
            year: 2026,
            month: 12,
            day: 25,
        }
    }

    fn is_usage(cmd: Command) -> bool {
        matches!(cmd, Command::Usage(_))
    }

    fn is_invalid(cmd: Command) -> bool {
        matches!(cmd, Command::Invalid(_))
    }

    #[test]
    fn command_line_arguments() {
        let none: [&str; 0] = [];
        assert_eq!(
            parse_args(["2026"]),
            Command::Year {
                year: 2026,
                json: false
            }
        );
        assert_eq!(
            parse_args(["--json", "2027"]),
            Command::Year {
                year: 2027,
                json: true
            }
        );
        let day = |json| Command::Day {
            date: christmas(),
            json,
        };
        assert_eq!(parse_args(["--date", "2026-12-25"]), day(false));
        assert_eq!(parse_args(["--date=2026-12-25", "--json"]), day(true));
        assert_eq!(parse_args(["2026-12-25"]), day(false));
        assert_eq!(parse_args(["-h"]), Command::Help);
        assert_eq!(parse_args(["2026", "--help"]), Command::Help);
        assert_eq!(parse_args(["--version"]), Command::Version);
        assert!(is_usage(parse_args(none)));
        assert!(is_usage(parse_args(["--json"])));
        assert!(is_usage(parse_args(["--date"])));
        assert!(is_usage(parse_args(["--date="])));
        assert!(is_usage(parse_args(["--nope", "2026"])));
        assert!(is_usage(parse_args(["2026", "2027"])));
        assert!(is_usage(parse_args(["--date", "2026-12-25", "2026"])));
        assert!(is_usage(parse_args(["2026", "--date", "2026-12-25"])));
        assert!(is_usage(parse_args(["-2026"])));
        assert!(is_invalid(parse_args(["--date", "2026-02-30"])));
        assert!(is_invalid(parse_args(["1582"])));
        assert!(is_invalid(parse_args(["twenty"])));
        assert!(is_invalid(parse_args(["-"])));
        assert_eq!(
            parse_args(["--date", "--json"]),
            Command::Invalid("\"--json\" is not a YYYY-MM-DD date".to_string())
        );
    }

    #[test]
    fn usage_messages_name_the_problem() {
        let message = |args: &[&str]| match parse_args(args.iter().copied()) {
            Command::Usage(m) => m,
            other => panic!("{args:?} gave {other:?}"),
        };
        assert_eq!(message(&[]), "missing a year or --date");
        assert_eq!(message(&["--nope", "2026"]), "unknown option --nope");
        assert_eq!(message(&["2026", "--nope"]), "unknown option --nope");
        assert_eq!(message(&["2026", "2027"]), "give one year or one date");
        assert_eq!(message(&["--date"]), "--date needs a YYYY-MM-DD date");
        assert_eq!(message(&["--date="]), "--date needs a YYYY-MM-DD date");
        assert_eq!(message(&["2026", "--date="]), "give one year or one date");
    }

    #[test]
    fn exit_status_and_streams() {
        let out = run(parse_args(["2026"]));
        assert_eq!(out.code, 0);
        assert!(out.stderr.is_empty());
        assert!(out.stdout.contains("  2026-04-05  Sun  Easter Sunday"));
        assert!(out
            .stdout
            .contains("  2026-11-29  Sun  First Sunday of Advent"));
        assert!(out.stdout.contains("Orthodox Easter: 2026-04-12"));
        assert!(out
            .stdout
            .contains("Sunday cycle A, weekday cycle II (began 2025-11-30)"));
        assert!(out
            .stdout
            .contains("  2026-02-18 to 2026-04-01  Lent             violet"));
        assert!(out
            .stdout
            .contains("  2026-04-04  Sat  Holy Saturday                      (no single color)"));

        let bad = run(parse_args(["--date", "2026-02-29"]));
        assert_eq!(bad.code, 1);
        assert!(bad.stdout.is_empty());
        assert!(bad.stderr.contains("day 29 is not in February 2026"));

        let usage = run(parse_args(["--bogus"]));
        assert_eq!(usage.code, 2);
        assert!(usage.stderr.contains("unknown option --bogus"));
        assert!(usage.stderr.contains("Usage:"));

        let help = run(Command::Help);
        assert_eq!(help.code, 0);
        assert!(help.stdout.contains("--json"));
        assert_eq!(run(Command::Version).stdout, "churchyear 0.1.0\n");
    }

    #[test]
    fn the_day_report_as_text_and_json() {
        let text = run(parse_args(["--date", "2026-12-13"]));
        assert_eq!(text.code, 0);
        assert_eq!(
            text.stdout,
            "2026-12-13 (Sunday)\n  Name:     Third Sunday of Advent\n  Season:   Advent\n  \
             Week:     3\n  Color:    violet (or rose)\n  Year:     liturgical year 2027, \
             Sunday cycle B, weekday cycle I\n"
        );
        let json = run(parse_args(["--json", "--date", "2026-12-13"]));
        let rep: DayReport = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(rep.name, "Third Sunday of Advent");
        assert_eq!((rep.season.as_str(), rep.week), ("advent", Some(3)));
        assert_eq!(rep.color.as_deref(), Some("violet"));
        assert_eq!(rep.alt_color.as_deref(), Some("rose"));
        assert_eq!(rep.celebration, None);
        assert_eq!(
            (rep.liturgical_year, rep.sunday_cycle.as_str()),
            (2027, "B")
        );
        let saturday = run(parse_args(["--json", "2026-04-04"]));
        assert!(saturday.stdout.contains("\"color\": null"));
        // Holy Saturday has no week and no single color.
        let text = run(parse_args(["2026-04-04"])).stdout;
        assert!(!text.contains("Week:"));
        assert!(text.contains("  Color:    (no single color)\n"));
    }

    #[test]
    fn the_year_report_as_json() {
        let out = run(parse_args(["--json", "2027"]));
        assert_eq!(out.code, 0);
        assert!(out.stdout.ends_with("}\n"));
        let rep: YearReport = serde_json::from_str(&out.stdout).unwrap();
        assert_eq!(rep.year, 2027);
        assert_eq!(rep.easter, "2027-03-28");
        assert_eq!(rep.orthodox_easter, "2027-05-02");
        assert_eq!(rep.liturgical_year_start, "2026-11-29");
        assert_eq!(rep.seasons.len(), 8);
        assert_eq!(rep.seasons[2].season, "lent");
        assert_eq!(rep.seasons[2].start, "2027-02-10");
        let pentecost = rep
            .celebrations
            .iter()
            .find(|c| c.key == "pentecost")
            .unwrap();
        assert_eq!(pentecost.date, "2027-05-16");
        assert_eq!(pentecost.color.as_deref(), Some("red"));
        assert_eq!(pentecost.weekday, "Sunday");
    }
}
