use churchyear::{advent_sunday, describe, ordinal, parse_date, Color, Date, Day, Season};

fn day_on(text: &str) -> Day {
    describe(parse_date(text).unwrap()).unwrap()
}

#[test]
fn sunday_and_weekday_names() {
    for (date, want) in [
        ("2026-11-29", "First Sunday of Advent"),
        ("2026-12-13", "Third Sunday of Advent"),
        ("2026-12-24", "Thursday of the Fourth Week of Advent"),
        ("2026-12-25", "Christmas Day"),
        ("2026-12-26", "Second Day in the Octave of Christmas"),
        ("2026-12-27", "Holy Family"),
        ("2026-12-31", "Seventh Day in the Octave of Christmas"),
        ("2027-01-01", "Solemnity of Mary, Mother of God"),
        ("2027-01-03", "Second Sunday after Christmas"),
        ("2027-01-04", "Monday of Christmastide"),
        ("2027-01-06", "Epiphany of the Lord"),
        ("2027-01-08", "Friday after Epiphany"),
        ("2027-01-10", "Baptism of the Lord"),
        ("2026-01-12", "Monday of the First Week in Ordinary Time"),
        ("2026-01-18", "Second Sunday in Ordinary Time"),
        ("2026-02-17", "Tuesday of the Sixth Week in Ordinary Time"),
        ("2026-02-18", "Ash Wednesday"),
        ("2026-02-19", "Thursday after Ash Wednesday"),
        ("2026-02-22", "First Sunday of Lent"),
        ("2026-03-15", "Fourth Sunday of Lent"),
        ("2026-03-29", "Palm Sunday"),
        ("2026-04-01", "Wednesday of Holy Week"),
        ("2026-04-02", "Maundy Thursday"),
        ("2026-04-03", "Good Friday"),
        ("2026-04-04", "Holy Saturday"),
        ("2026-04-05", "Easter Sunday"),
        ("2026-04-06", "Monday in the Octave of Easter"),
        ("2026-04-12", "Second Sunday of Easter"),
        ("2026-04-21", "Tuesday of the Third Week of Easter"),
        ("2026-05-14", "Ascension of the Lord"),
        ("2026-05-17", "Seventh Sunday of Easter"),
        ("2026-05-24", "Pentecost"),
        ("2026-05-31", "Trinity Sunday"),
        ("2026-11-22", "Christ the King"),
        (
            "2026-11-28",
            "Saturday of the Thirty-fourth Week in Ordinary Time",
        ),
    ] {
        assert_eq!(day_on(date).name, want, "{date}");
    }
}

#[test]
fn ordinary_time_resumes_after_pentecost_so_the_last_week_is_the_34th() {
    // 2026: weeks 1 to 6 before Lent, then week 8 from the Monday after Pentecost.
    assert_eq!(day_on("2026-05-25").week, 8);
    assert_eq!(day_on("2026-06-07").name, "Tenth Sunday in Ordinary Time");
    // 2024 had Easter on March 31 and Pentecost on May 19.
    assert_eq!(day_on("2024-05-20").week, 7);
    assert_eq!(day_on("2024-11-24").week, 34);
    // Every Ordinary Time day of 2000 to 2100 is in weeks 1 to 34, and the Saturday
    // before Advent Sunday is always in week 34.
    for year in 2000..=2100 {
        let first = Date::new(year, 1, 1).unwrap();
        for k in 0..365 {
            let day = describe(first.plus(k)).unwrap();
            if day.season == Season::OrdinaryTime {
                assert!((1..=34).contains(&day.week), "{}", day.date);
            }
        }
        let saturday = advent_sunday(year).unwrap().minus(1);
        assert_eq!(describe(saturday).unwrap().week, 34, "{saturday}");
    }
}

#[test]
fn every_day_of_every_year_has_a_name() {
    for year in [1583, 2026, 9999] {
        let first = Date::new(year, 1, 1).unwrap();
        let last = Date::new(year, 12, 31).unwrap();
        let mut d = first;
        while d <= last {
            let day = describe(d).unwrap();
            assert!(!day.name.is_empty() && !day.name.starts_with(' '), "{d}");
            d = d.plus(1);
        }
    }
}

#[test]
fn colors_of_days() {
    assert_eq!(day_on("2026-12-13").alt_color, Some(Color::Rose));
    assert_eq!(day_on("2026-12-13").color, Some(Color::Violet));
    assert_eq!(day_on("2026-03-15").alt_color, Some(Color::Rose));
    assert_eq!(day_on("2026-03-22").alt_color, None);
    assert_eq!(day_on("2026-12-06").alt_color, None);
    assert_eq!(day_on("2026-03-29").color, Some(Color::Red));
    assert_eq!(day_on("2026-04-03").color, Some(Color::Red));
    assert_eq!(day_on("2026-04-04").color, None);
    assert_eq!(day_on("2026-05-24").color, Some(Color::Red));
    assert_eq!(day_on("2026-05-31").color, Some(Color::White));
    assert_eq!(day_on("2026-07-14").color, Some(Color::Green));
    assert_eq!(day_on("2026-12-29").color, Some(Color::White));
}

#[test]
fn weeks_celebrations_and_cycles_of_a_day() {
    let gaudete = day_on("2026-12-13");
    assert_eq!(
        (gaudete.season, gaudete.week, gaudete.weekday),
        (Season::Advent, 3, 0)
    );
    assert_eq!(
        (
            gaudete.liturgical_year,
            gaudete.sunday_cycle,
            gaudete.weekday_cycle
        ),
        (2027, "B", "I")
    );
    let easter_day = day_on("2026-04-05");
    assert_eq!(easter_day.celebration, Some("easter"));
    assert_eq!(easter_day.week, 1);
    assert_eq!(day_on("2026-05-24").week, 0);
    assert_eq!(day_on("2026-02-20").week, 0);
    assert_eq!(day_on("2026-12-25").week, 0);
    assert_eq!(day_on("2026-12-25").celebration, Some("christmas"));
    assert_eq!(day_on("2026-07-14").celebration, None);
    let leap = day_on("2024-02-29");
    assert_eq!(leap.name, "Thursday of the Second Week of Lent");
    assert_eq!(leap.sunday_cycle, "B");
    assert!(describe(Date {
        year: 1582,
        month: 12,
        day: 31
    })
    .is_err());
}

#[test]
fn ordinal_words() {
    assert_eq!(ordinal(1), "First");
    assert_eq!(ordinal(12), "Twelfth");
    assert_eq!(ordinal(20), "Twentieth");
    assert_eq!(ordinal(21), "Twenty-first");
    assert_eq!(ordinal(30), "Thirtieth");
    assert_eq!(ordinal(34), "Thirty-fourth");
    assert_eq!(ordinal(39), "Thirty-ninth");
}
