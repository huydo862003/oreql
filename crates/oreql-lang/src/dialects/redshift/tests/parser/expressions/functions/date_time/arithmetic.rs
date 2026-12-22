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
