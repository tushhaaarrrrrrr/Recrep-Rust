use recrep::services::payment_calc::*;

#[test]
fn parse_hours_handles_documented_formats() {
    assert!((parse_hours("3 hours") - 3.0).abs() < 1e-6);
    assert!((parse_hours("90 minutes") - 1.5).abs() < 1e-6);
    assert!((parse_hours("1h 30m") - 1.5).abs() < 1e-6);
    assert!((parse_hours("2h30m") - 2.5).abs() < 1e-6);
    assert!((parse_hours("10pm to 4:30am IST") - 6.5).abs() < 1e-6);
    assert!((parse_hours("<t:1775462400:s> to <t:1775480400:s>") - 5.0).abs() < 1e-6);
    assert!((parse_hours("(1 hour for grinding) + 2 hours") - 2.0).abs() < 1e-6);
    assert!((parse_hours("~3 hours") - 3.0).abs() < 1e-6);
}

#[test]
fn due_date_math_is_month_end_safe() {
    let start = time::Date::from_calendar_date(2025, time::Month::January, 31).unwrap();
    let feb = add_months(start, 1);
    assert_eq!(feb.month(), time::Month::February);
    assert!(feb.day() == 28 || feb.day() == 29);
    assert_eq!(next_due_date("weekly", 2, start).unwrap(), start + time::Duration::weeks(2));
}

#[test]
fn rates_and_multipliers_follow_defaults() {
    let bonus = BonusConfig::default();
    assert_eq!(recruitment_rate(1, &bonus), 7000);
    assert_eq!(demolition_rate(&bonus), 4000);
    assert_eq!(eviction_rate(&bonus), 2000);
    assert_eq!(scroll_rate("legendary", &bonus), 50000);
    assert!((building_complexity_multiplier(10.0) - 1.1).abs() < 1e-6);
    assert!((invoice_commission_rate(12, &bonus) - 0.14).abs() < 1e-6);
    assert_eq!(recruitment_milestone_bonus(50, "May 2026", &bonus), 1_000_000);
    assert_eq!(recruitment_milestone_bonus(100, "April 2026", &bonus), 5_000_000);
}
