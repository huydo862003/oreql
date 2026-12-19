use super::*;

#[test]
fn tsql__expressions__datepart__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATEPART(year, dt)",
    r#"(CallExpression
  (Identifier "DATEPART")
  (LParen "(")
  (Identifier "year")
  (Comma ",")
  (Whitespace " ")
  (Identifier "dt")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__datename__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATENAME(month, dt)",
    r#"(CallExpression
  (Identifier "DATENAME")
  (LParen "(")
  (Identifier "month")
  (Comma ",")
  (Whitespace " ")
  (Identifier "dt")
  (RParen ")"))"#
  );
}
