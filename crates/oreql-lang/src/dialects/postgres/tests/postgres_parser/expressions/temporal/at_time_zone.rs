use super::*;

#[test]
fn postgres__at_time_zone__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "col AT TIME ZONE 'UTC'",
    r#"(AtTimeZoneExpression
  (Identifier "col")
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
