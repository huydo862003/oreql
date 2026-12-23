use super::*;

#[test]
fn redshift__dateadd__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "DATEADD(day, 7, dt)",
    r#"(CallExpression
  (Identifier "DATEADD")
  (LParen "(")
  (Identifier "day")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "7"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "dt")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__datediff__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "DATEDIFF(day, start_date, end_date)",
    r#"(CallExpression
  (Identifier "DATEDIFF")
  (LParen "(")
  (Identifier "day")
  (Comma ",")
  (Whitespace " ")
  (Identifier "start_date")
  (Comma ",")
  (Whitespace " ")
  (Identifier "end_date")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__add_months__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ADD_MONTHS(hire_date, 6)",
    r#"(CallExpression
  (Identifier "ADD_MONTHS")
  (LParen "(")
  (Identifier "hire_date")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "6"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__last_day__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "LAST_DAY(hire_date)",
    r#"(CallExpression
  (Identifier "LAST_DAY")
  (LParen "(")
  (Identifier "hire_date")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__months_between__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "MONTHS_BETWEEN(end_date, start_date)",
    r#"(CallExpression
  (Identifier "MONTHS_BETWEEN")
  (LParen "(")
  (Identifier "end_date")
  (Comma ",")
  (Whitespace " ")
  (Identifier "start_date")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__at_time_zone__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col AT TIME ZONE 'UTC'",
    r#"(AtTimeZoneExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordAt "AT")
  (Whitespace " ")
  (KeywordTimeZone "TIME ZONE")
  (TimeZoneSpecification
    (StringLiteral
      (Whitespace " ")
      (String "'UTC'"))))"#
  );
}

#[test]
fn redshift__next_day__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "NEXT_DAY(col, 'MON')",
    r#"(CallExpression
  (Identifier "NEXT_DAY")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'MON'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__from_unixtime__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "FROM_UNIXTIME(col)",
    r#"(CallExpression
  (Identifier "FROM_UNIXTIME")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__unix_timestamp__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "UNIX_TIMESTAMP(col)",
    r#"(CallExpression
  (Identifier "UNIX_TIMESTAMP")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
