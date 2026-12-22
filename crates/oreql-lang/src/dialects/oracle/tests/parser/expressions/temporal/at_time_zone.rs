use super::*;

#[test]
fn oracle__at_time_zone__col__should_parse() {
  assert_expression!(
    OracleDialect,
    "created_at AT TIME ZONE 'UTC'",
    r#"(AtTimeZoneExpression
  (Identifier "created_at")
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

#[test]
fn oracle__at_time_zone__func__should_parse() {
  assert_expression!(
    OracleDialect,
    "SYSDATE AT TIME ZONE 'America/New_York'",
    r#"(AtTimeZoneExpression
  (Identifier "SYSDATE")
  (Whitespace " ")
  (KeywordAt "AT")
  (Whitespace " ")
  (KeywordTime "TIME")
  (Whitespace " ")
  (KeywordZone "ZONE")
  (TimeZoneSpecification
    (StringLiteral
      (Whitespace " ")
      (String "'America/New_York'"))))"#
  );
}
