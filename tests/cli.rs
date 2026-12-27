//! Runs the built `churchyear` binary and checks its streams and exit statuses.

use std::process::Command;

fn churchyear(args: &[&str]) -> (String, String, i32) {
    let out = Command::new(env!("CARGO_BIN_EXE_churchyear"))
        .args(args)
        .output()
        .expect("run churchyear");
    (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
        out.status.code().expect("exit status"),
    )
}

#[test]
fn success_prints_to_stdout_and_exits_0() {
    let (out, err, code) = churchyear(&["2026"]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(out.contains("2026-04-05  Sun  Easter Sunday"));
    let (out, _, code) = churchyear(&["--date", "2026-12-25"]);
    assert_eq!(code, 0);
    assert!(out.contains("Name:     Christmas Day"));
    let (out, _, code) = churchyear(&["--json", "2027"]);
    assert_eq!(code, 0);
    assert!(out.contains("\"easter\": \"2027-03-28\""));
    let (out, _, code) = churchyear(&["--json", "--date", "2026-11-29"]);
    assert_eq!(code, 0);
    assert!(out.contains("\"name\": \"First Sunday of Advent\""));
    let (out, _, code) = churchyear(&["--version"]);
    assert_eq!((out.as_str(), code), ("churchyear 0.1.0\n", 0));
    let (out, err, code) = churchyear(&["--help"]);
    assert_eq!((err.as_str(), code), ("", 0));
    assert!(out.starts_with("Usage: churchyear [--json] <year>\n"));
}

#[test]
fn a_date_or_year_that_does_not_exist_exits_1() {
    for (args, message) in [
        (
            &["2026-02-29"][..],
            "day 29 is not in February 2026, which has 28 days",
        ),
        (
            &["--date", "2026-02-30"],
            "day 30 is not in February 2026, which has 28 days",
        ),
        (&["1582"], "year 1582 is outside 1583 to 9999"),
        (
            &["--json", "10000-01-01"],
            "\"10000-01-01\" is not a YYYY-MM-DD date",
        ),
        (&["nonsense"], "\"nonsense\" is not a four-digit year"),
    ] {
        let (out, err, code) = churchyear(args);
        assert_eq!(code, 1, "{args:?}");
        assert_eq!(out, "", "{args:?}");
        assert_eq!(err, format!("churchyear: {message}\n"), "{args:?}");
    }
}

#[test]
fn a_usage_error_exits_2_with_the_usage() {
    for (args, message) in [
        (&["--bogus"][..], "unknown option --bogus"),
        (&[], "missing a year or --date"),
        (&["--json"], "missing a year or --date"),
        (&["--date"], "--date needs a YYYY-MM-DD date"),
        (&["2026", "2027"], "give one year or one date"),
    ] {
        let (out, err, code) = churchyear(args);
        assert_eq!(code, 2, "{args:?}");
        assert_eq!(out, "", "{args:?}");
        assert!(
            err.starts_with(&format!("churchyear: {message}\nUsage: churchyear")),
            "{args:?}: {err}"
        );
        assert!(err.ends_with("2 for a usage error.\n"), "{args:?}");
    }
}
