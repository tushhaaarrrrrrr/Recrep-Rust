use recrep::validation::{numeric, text};

#[test]
fn minecraft_username_validation_accepts_expected_values() {
    assert!(text::validate_minecraft_username("Steve_123").is_ok());
    assert!(text::validate_minecraft_username("ab").is_err());
    assert!(text::validate_minecraft_username("bad name").is_err());
}

#[test]
fn sanitize_input_removes_control_and_collapses_whitespace() {
    let out = text::sanitize_input("  hello\u{200B}\n\tworld  ");
    assert_eq!(out, "hello world");
}

#[test]
fn multiline_sanitization_keeps_structure_safely() {
    let out = text::sanitize_multiline_input("line1\r\n\n\nline2\n\u{200B}line3");
    assert!(out.contains("line1"));
    assert!(out.contains("line2"));
    assert!(out.contains("line3"));
    assert!(!out.contains("\u{200B}"));
}

#[test]
fn mention_parser_extracts_ids() {
    let ids = text::parse_discord_mention_ids("<@123> hello <@!456> <@789>");
    assert_eq!(ids, vec![123, 456, 789]);
}

#[test]
fn numeric_validation_bounds_are_enforced() {
    assert!(numeric::validate_i64(5, "plots", 0, 10).is_ok());
    assert!(numeric::validate_i64(-1, "plots", 0, 10).is_err());
    assert!(numeric::validate_f64(5.0, "amount", 0.0, 10.0).is_ok());
    assert!(numeric::validate_f64(f64::NAN, "amount", 0.0, 10.0).is_err());
}
