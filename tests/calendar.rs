use churchyear::*;

fn ymd(year: u32, month: u32, day: u32) -> Date {
    Date { year, month, day }
}

#[test]
fn advent_sunday_is_the_fourth_sunday_before_christmas() {
    assert_eq!(advent_sunday(2026), Ok(ymd(2026, 11, 29)));
    assert_eq!(advent_sunday(2025), Ok(ymd(2025, 11, 30)));
    assert_eq!(advent_sunday(2027), Ok(ymd(2027, 11, 28)));
    assert_eq!(advent_sunday(2022), Ok(ymd(2022, 11, 27)));
    // Christmas Day on a Monday puts Advent Sunday on December 3, its latest date.
    assert_eq!(advent_sunday(2023), Ok(ymd(2023, 12, 3)));
    // Christmas Day on a Sunday: the Sunday before is the Fourth Sunday of Advent.
    assert_eq!(advent_sunday(2022).unwrap().plus(21), ymd(2022, 12, 18));
}

#[test]
fn advent_sunday_is_the_sunday_nearest_st_andrews_day_in_every_year() {
    for year in MIN_YEAR..=MAX_YEAR {
        let a = advent_sunday(year).unwrap();
        let gap = days_between(ymd(year, 11, 30), a);
        assert!(a.weekday() == 0 && (-3..=3).contains(&gap), "Advent {a}");
        let to_christmas = days_between(a, ymd(year, 12, 25));
        assert!((22..=28).contains(&to_christmas), "Advent {a}");
    }
}

#[test]
fn ash_wednesday_is_46_days_before_easter_across_leap_days() {
    assert_eq!(ash_wednesday(2024), Ok(ymd(2024, 2, 14)));
    assert_eq!(ash_wednesday(2025), Ok(ymd(2025, 3, 5)));
    assert_eq!(ash_wednesday(2026), Ok(ymd(2026, 2, 18)));
    assert_eq!(ash_wednesday(2027), Ok(ymd(2027, 2, 10)));
    assert_eq!(ash_wednesday(2038), Ok(ymd(2038, 3, 10)));
    // Easter 2008 was March 23, so Ash Wednesday counted back over February 29.
    assert_eq!(ash_wednesday(2008), Ok(ymd(2008, 2, 6)));
    // 2100 is not a leap year; 2000 was.
    assert_eq!(ash_wednesday(2100), Ok(ymd(2100, 2, 10)));
    assert_eq!(ash_wednesday(2000), Ok(ymd(2000, 3, 8)));
    assert_eq!(ash_wednesday(2026).unwrap().weekday(), 3);
}

#[test]
fn pentecost_and_the_other_days_that_follow_easter() {
    assert_eq!(pentecost(2024), Ok(ymd(2024, 5, 19)));
    assert_eq!(pentecost(2025), Ok(ymd(2025, 6, 8)));
    assert_eq!(pentecost(2026), Ok(ymd(2026, 5, 24)));
    assert_eq!(pentecost(2027), Ok(ymd(2027, 5, 16)));
    assert_eq!(pentecost(2038), Ok(ymd(2038, 6, 13)));
    assert_eq!(ascension(2026), Ok(ymd(2026, 5, 14)));
    assert_eq!(ascension(2026).unwrap().weekday(), 4);
    assert_eq!(trinity_sunday(2026), Ok(ymd(2026, 5, 31)));
    assert_eq!(palm_sunday(2026), Ok(ymd(2026, 3, 29)));
    assert_eq!(maundy_thursday(2026), Ok(ymd(2026, 4, 2)));
    assert_eq!(good_friday(2026), Ok(ymd(2026, 4, 3)));
    assert_eq!(holy_saturday(2026), Ok(ymd(2026, 4, 4)));
}

#[test]
fn christmas_epiphany_baptism_holy_family_and_christ_the_king() {
    assert_eq!(christmas(2026), Ok(ymd(2026, 12, 25)));
    assert_eq!(epiphany(2026), Ok(ymd(2026, 1, 6)));
    assert_eq!(baptism_of_the_lord(2026), Ok(ymd(2026, 1, 11)));
    // January 6 on a Sunday: the Baptism is the next Sunday, not the same day.
    assert_eq!(baptism_of_the_lord(2019), Ok(ymd(2019, 1, 13)));
    assert_eq!(baptism_of_the_lord(2024), Ok(ymd(2024, 1, 7)));
    assert_eq!(holy_family(2026), Ok(ymd(2026, 12, 27)));
    assert_eq!(holy_family(2022), Ok(ymd(2022, 12, 30)));
    assert_eq!(christ_the_king(2026), Ok(ymd(2026, 11, 22)));
}

#[test]
fn seasons_cover_each_year_without_gaps() {
    for year in MIN_YEAR..=MAX_YEAR {
        let spans = seasons(year).unwrap();
        assert_eq!(spans[0].start, ymd(year, 1, 1));
        assert_eq!(spans[spans.len() - 1].end, ymd(year, 12, 31));
        for pair in spans.windows(2) {
            assert_eq!(pair[1].start, pair[0].end.plus(1), "{year}");
            assert!(pair[1].start <= pair[1].end, "{year}");
        }
    }
}

#[test]
fn season_boundaries_in_2026_and_early_2027() {
    use Season::*;
    for ((year, month, day), want) in [
        ((2026, 1, 1), Christmas),
        ((2026, 1, 11), Christmas),
        ((2026, 1, 12), OrdinaryTime),
        ((2026, 2, 17), OrdinaryTime),
        ((2026, 2, 18), Lent),
        ((2026, 4, 1), Lent),
        ((2026, 4, 2), Triduum),
        ((2026, 4, 4), Triduum),
        ((2026, 4, 5), Easter),
        ((2026, 5, 24), Easter),
        ((2026, 5, 25), OrdinaryTime),
        ((2026, 11, 28), OrdinaryTime),
        ((2026, 11, 29), Advent),
        ((2026, 12, 24), Advent),
        ((2026, 12, 25), Christmas),
        ((2027, 1, 10), Christmas),
        ((2027, 1, 11), OrdinaryTime),
        // Leap day 2024 falls in Lent (Ash Wednesday was February 14).
        ((2024, 2, 29), Lent),
    ] {
        let d = ymd(year, month, day);
        assert_eq!(season_of(d), Ok(want), "{d}");
    }
}

#[test]
fn sunday_and_weekday_cycles() {
    assert_eq!(sunday_cycle(2026), "A");
    assert_eq!(sunday_cycle(2027), "B");
    assert_eq!(sunday_cycle(2025), "C");
    assert_eq!(weekday_cycle(2026), "II");
    assert_eq!(weekday_cycle(2027), "I");
    assert_eq!(liturgical_year(ymd(2026, 11, 28)), Ok(2026));
    assert_eq!(liturgical_year(ymd(2026, 11, 29)), Ok(2027));
    assert_eq!(liturgical_year(ymd(2026, 12, 31)), Ok(2027));
    let cy = church_year(2026).unwrap();
    assert_eq!(
        (cy.sunday_cycle, cy.weekday_cycle, cy.next_sunday_cycle),
        ("A", "II", "B")
    );
    assert_eq!(cy.easter, ymd(2026, 4, 5));
    assert_eq!(cy.orthodox_easter, ymd(2026, 4, 12));
    assert!(church_year(1582).is_err() && church_year(10000).is_err());
}

#[test]
fn celebrations_are_in_date_order_with_their_colors() {
    let cs = celebrations(2026).unwrap();
    assert_eq!(cs.len(), 16);
    for pair in cs.windows(2) {
        assert!(
            pair[0].date < pair[1].date,
            "{} before {}",
            pair[0].key,
            pair[1].key
        );
    }
    let color = |key: &str| cs.iter().find(|c| c.key == key).unwrap().color;
    assert_eq!(color("pentecost"), Some(Color::Red));
    assert_eq!(color("holy_saturday"), None);
    assert_eq!(color("ash_wednesday"), Some(Color::Violet));
    // Christmas on a Sunday: Holy Family falls on Friday December 30, still after Christmas.
    let late = celebrations(2022).unwrap();
    let last = late.last().unwrap();
    assert_eq!((last.key, last.date), ("holy_family", ymd(2022, 12, 30)));
}

#[test]
fn seasons_have_their_colors() {
    assert_eq!(Season::Advent.color(), Some(Color::Violet));
    assert_eq!(Season::Christmas.color(), Some(Color::White));
    assert_eq!(Season::OrdinaryTime.color(), Some(Color::Green));
    assert_eq!(Season::Lent.color(), Some(Color::Violet));
    assert_eq!(Season::Triduum.color(), None);
    assert_eq!(Season::Easter.color(), Some(Color::White));
    assert_eq!(Season::OrdinaryTime.key(), "ordinary_time");
    assert_eq!(Season::Christmas.name(), "Christmastide");
    assert_eq!(Color::Violet.name(), "violet");
}
