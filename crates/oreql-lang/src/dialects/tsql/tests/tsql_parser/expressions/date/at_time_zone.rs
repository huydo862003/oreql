use super::*;

#[test]
fn tsql__expressions__at_time_zone__should_parse() {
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
  (StringLiteral
    (Whitespace " ")
    (String "'UTC'")))"#
  );
}
