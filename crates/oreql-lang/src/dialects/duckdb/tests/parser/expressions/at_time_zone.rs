use super::*;

/// DuckDB `expr AT TIME ZONE zone` for timezone conversion
#[test]
fn duckdb__expressions__at_time_zone__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "ts AT TIME ZONE 'UTC'",
    r#"(AtTimeZoneExpression
  (Identifier "ts")
  (Whitespace " ")
  (KeywordAt "AT")
  (Whitespace " ")
  (KeywordTime "TIME")
  (Whitespace " ")
  (KeywordZone "ZONE")
  (TimeZoneSpecification
    (StringLiteral
      (Whitespace " ")
      (String "'UTC'"))))"#
  );
}
