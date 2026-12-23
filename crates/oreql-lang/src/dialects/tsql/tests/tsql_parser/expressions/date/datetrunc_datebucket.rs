use super::*;

#[test]
fn tsql__datetrunc__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATETRUNC(month, dt)",
    r#"(CallExpression
  (Identifier "DATETRUNC")
  (LParen "(")
  (Identifier "month")
  (Comma ",")
  (Whitespace " ")
  (Identifier "dt")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__date_bucket__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATE_BUCKET(week, 1, dt)",
    r#"(CallExpression
  (Identifier "DATE_BUCKET")
  (LParen "(")
  (Identifier "week")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "dt")
  (RParen ")"))"#
  );
}
