use super::*;

#[test]
fn tsql__expressions__sin__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SIN(x)",
    r#"(FunctionCall
  (Identifier "SIN")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__cos__should_parse() {
  assert_expression!(
    TsqlDialect,
    "COS(x)",
    r#"(FunctionCall
  (Identifier "COS")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__radians__should_parse() {
  assert_expression!(
    TsqlDialect,
    "RADIANS(180)",
    r#"(FunctionCall
  (Identifier "RADIANS")
  (LParen "(")
  (NumberLiteral
    (Number "180"))
  (RParen ")"))"#
  );
}
