use churchyear::{days_in_month, is_leap_year, parse_date, parse_year, Date};

fn ymd(year: u32, month: u32, day: u32) -> Date {
    Date { year, month, day }
}

#[test]
fn leap_years_follow_the_gregorian_century_rule() {
    assert!(is_leap_year(2024) && is_leap_year(2000) && is_leap_year(1600));
    assert!(!is_leap_year(2026) && !is_leap_year(1900) && !is_leap_year(2100));
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2100, 2), 28);
    assert_eq!(days_in_month(2000, 2), 29);
    assert_eq!(days_in_month(2026, 13), 0);
}

#[test]
fn days_and_weekdays_round_trip() {
    assert_eq!(Date::new(1970, 1, 1).unwrap().weekday(), 4);
    assert_eq!(Date::new(2026, 12, 25).unwrap().weekday(), 5);
    assert_eq!(Date::new(2026, 12, 27).unwrap().weekday(), 0);
    let leap = Date::new(2024, 2, 29).unwrap();
    assert_eq!(Date::from_days(leap.to_days()), leap);
    assert_eq!(ymd(2024, 2, 28).plus(1), leap);
    assert_eq!(ymd(2026, 2, 28).plus(1), ymd(2026, 3, 1));
    assert_eq!(ymd(2027, 1, 1).minus(1), ymd(2026, 12, 31));
    assert_eq!(ymd(2026, 12, 5).iso(), "2026-12-05");
    assert_eq!(ymd(1583, 1, 9).to_string(), "1583-01-09");
    // Every day of the supported range survives a round trip through its day count.
    let first = ymd(1583, 1, 1).to_days();
    let last = ymd(9999, 12, 31).to_days();
    let mut prev = Date::from_days(first);
    for n in first + 1..=last {
        let d = Date::from_days(n);
        assert_eq!(d.to_days(), n);
        assert_eq!(Date::new(d.year, d.month, d.day), Ok(d));
        assert!(prev < d);
        prev = d;
    }
}

#[test]
fn parsing_accepts_real_dates_only() {
    assert_eq!(parse_date("2026-12-25"), Ok(ymd(2026, 12, 25)));
    assert_eq!(parse_date("2024-02-29"), Ok(ymd(2024, 2, 29)));
    assert_eq!(parse_date("2000-02-29"), Ok(ymd(2000, 2, 29)));
    assert_eq!("2026-12-25".parse::<Date>(), Ok(ymd(2026, 12, 25)));
    for bad in [
        "2026-02-29",
        "2100-02-29",
        "2026-13-01",
        "2026-00-10",
        "2026-04-31",
        "2026-01-00",
        "2026-1-5",
        "26-01-05",
        "2026/01/05",
        "abcd-ef-gh",
        "2026-01-0x",
        "",
        "2026-01-05-",
        "+026-01-05",
        "1582-12-31",
        "2026-12-25T00:00",
    ] {
        assert!(parse_date(bad).is_err(), "{bad:?} should not parse");
    }
    let message = |input: &str| parse_date(input).unwrap_err().message;
    assert_eq!(
        message("2026-02-29"),
        "day 29 is not in February 2026, which has 28 days"
    );
    assert_eq!(message("2026-13-01"), "month 13 is not 1 to 12");
    assert_eq!(message("1582-12-31"), "year 1582 is outside 1583 to 9999");
    assert_eq!(message("2026-1-5"), "\"2026-1-5\" is not a YYYY-MM-DD date");
    assert_eq!(message("abcd-ef-gh"), "\"abcd-ef-gh\" has a non-digit year");
    assert_eq!(message("2026-01-0x"), "\"2026-01-0x\" has a non-digit day");
}

#[test]
fn parsing_years_checks_the_range() {
    assert_eq!(parse_year("2026"), Ok(2026));
    assert_eq!(parse_year("1583"), Ok(1583));
    assert_eq!(parse_year("9999"), Ok(9999));
    for bad in ["1582", "0000", "26", "20266", "20x6", "", "-2026", " 2026"] {
        assert!(parse_year(bad).is_err(), "{bad:?} should not parse");
    }
    assert_eq!(
        parse_year("20x6").unwrap_err().message,
        "\"20x6\" is not a four-digit year"
    );
    assert!(Date::new(10000, 1, 1).is_err());
}
