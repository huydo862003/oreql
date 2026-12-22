use super::*;

#[test]
fn tsql__datepart__basic__should_parse() {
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
fn tsql__expressions__date__datepart_datename__alt__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATENAME(year, GETDATE())",
    r#"(CallExpression
  (Identifier "DATENAME")
  (LParen "(")
  (Identifier "year")
  (Comma ",")
  (CallExpression
    (Whitespace " ")
    (Identifier "GETDATE")
    (LParen "(")
    (RParen ")"))
  (RParen ")"))"#
  );
}
