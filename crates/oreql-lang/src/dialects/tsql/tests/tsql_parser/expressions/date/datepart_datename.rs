use super::*;

#[test]
fn tsql__expressions__datepart__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATEPART(year, dt)",
    r#"(FunctionCall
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
    r#"(FunctionCall
  (Identifier "DATENAME")
  (LParen "(")
  (Identifier "month")
  (Comma ",")
  (Whitespace " ")
  (Identifier "dt")
  (RParen ")"))"#
  );
}
