use super::*;

/// T-SQL AT TIME ZONE expression: convert datetime to timezone
#[test]
fn tsql__select__at_time_zone__should_parse() {
  assert_expression!(
    TsqlDialect,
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

/// T-SQL AT TIME ZONE with chain conversion
#[test]
fn tsql__select__at_time_zone_chain__should_parse() {
  assert_expression!(
    TsqlDialect,
    "col AT TIME ZONE 'Eastern Standard Time' AT TIME ZONE 'UTC'",
    r#"(AtTimeZoneExpression
  (AtTimeZoneExpression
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
        (String "'Eastern Standard Time'"))))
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
