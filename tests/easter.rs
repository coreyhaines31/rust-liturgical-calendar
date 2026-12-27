use churchyear::{easter, julian_easter, julian_to_gregorian, orthodox_easter, Date};
use churchyear::{MAX_YEAR, MIN_YEAR};

fn ymd(year: u32, month: u32, day: u32) -> Date {
    Date { year, month, day }
}

#[test]
fn western_easter_matches_known_dates() {
    for (year, month, day) in [
        (2024, 3, 31),
        (2025, 4, 20),
        (2026, 4, 5),
        (2027, 3, 28),
        (2038, 4, 25),
        (2000, 4, 23),
        (2008, 3, 23),
        (2011, 4, 24),
        (1943, 4, 25),
        (1583, 4, 10),
        (2100, 3, 28),
        (2285, 3, 22),
        (9999, 3, 28),
    ] {
        assert_eq!(easter(year), Ok(ymd(year, month, day)), "Easter {year}");
    }
}

#[test]
fn western_easter_is_always_a_sunday_from_march_22_to_april_25() {
    for year in MIN_YEAR..=MAX_YEAR {
        let e = easter(year).unwrap();
        assert_eq!(e.weekday(), 0, "Easter {year}");
        assert!(
            e.month == 3 && e.day >= 22 || e.month == 4 && e.day <= 25,
            "Easter {year} is {e}"
        );
    }
}

#[test]
fn orthodox_easter_matches_known_dates_in_the_gregorian_calendar() {
    for (year, month, day) in [
        (2024, 5, 5),
        (2025, 4, 20),
        (2026, 4, 12),
        (2027, 5, 2),
        (2028, 4, 16),
        (2010, 4, 4),
        (2000, 4, 30),
        (1900, 4, 22),
    ] {
        assert_eq!(
            orthodox_easter(year),
            Ok(ymd(year, month, day)),
            "Pascha {year}"
        );
    }
    assert_eq!(julian_easter(2026), Ok(ymd(2026, 3, 30)));
    assert_eq!(julian_to_gregorian(ymd(1582, 10, 5)), ymd(1582, 10, 15));
    assert_eq!(julian_to_gregorian(ymd(2100, 2, 29)), ymd(2100, 3, 14));
}

#[test]
fn easter_rejects_years_outside_the_gregorian_range() {
    assert!(easter(1582).is_err());
    assert!(easter(10000).is_err());
    assert!(orthodox_easter(0).is_err());
    assert!(julian_easter(1582).is_err());
}
