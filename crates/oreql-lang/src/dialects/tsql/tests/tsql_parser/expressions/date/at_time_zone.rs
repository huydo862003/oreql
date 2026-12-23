use super::*;

#[test]
fn tsql__at_time_zone__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "dt AT TIME ZONE 'UTC'",
    r#"(AtTimeZoneExpression
  (Identifier "dt")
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
