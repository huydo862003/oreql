use super::*;

#[test]
fn duckdb__expr__at_time_zone__should_parse() {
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
