use churchyear::{day_report, parse_date, year_report, DayReport, YearReport};

#[test]
fn the_year_report_round_trips_through_json() {
    let rep = year_report(2027).unwrap();
    assert_eq!((rep.year, rep.easter.as_str()), (2027, "2027-03-28"));
    assert_eq!(rep.orthodox_easter, "2027-05-02");
    assert_eq!(
        (rep.sunday_cycle.as_str(), rep.next_sunday_cycle.as_str()),
        ("B", "C")
    );
    assert_eq!(rep.liturgical_year_start, "2026-11-29");
    assert_eq!(rep.seasons.len(), 8);
    assert_eq!(
        (
            rep.seasons[2].season.as_str(),
            rep.seasons[2].start.as_str()
        ),
        ("lent", "2027-02-10")
    );
    let pentecost = rep
        .celebrations
        .iter()
        .find(|c| c.key == "pentecost")
        .unwrap();
    assert_eq!(pentecost.date, "2027-05-16");
    assert_eq!(pentecost.color.as_deref(), Some("red"));
    assert_eq!(pentecost.weekday, "Sunday");
    let json = serde_json::to_string_pretty(&rep).unwrap();
    assert_eq!(serde_json::from_str::<YearReport>(&json).unwrap(), rep);
}

#[test]
fn the_year_report_reaches_back_to_advent_before_the_first_year() {
    // 1582 is out of range, but 1583's liturgical year began on its Advent Sunday.
    assert_eq!(
        year_report(1583).unwrap().liturgical_year_start,
        "1582-11-28"
    );
    assert_eq!(year_report(9999).unwrap().next_liturgical_year, 10000);
    assert!(year_report(1582).is_err() && year_report(10000).is_err());
}

#[test]
fn the_day_report_uses_null_for_missing_values() {
    let rep = day_report(parse_date("2026-12-13").unwrap()).unwrap();
    assert_eq!(rep.name, "Third Sunday of Advent");
    assert_eq!((rep.season.as_str(), rep.week), ("advent", Some(3)));
    assert_eq!(rep.color.as_deref(), Some("violet"));
    assert_eq!(rep.alt_color.as_deref(), Some("rose"));
    assert_eq!(rep.celebration, None);
    let json = serde_json::to_string_pretty(&rep).unwrap();
    assert!(json.contains("\"celebration\": null"));
    assert_eq!(serde_json::from_str::<DayReport>(&json).unwrap(), rep);

    let saturday = day_report(parse_date("2026-04-04").unwrap()).unwrap();
    assert_eq!((saturday.color, saturday.week), (None, None));
    assert_eq!(saturday.celebration.as_deref(), Some("holy_saturday"));
}
