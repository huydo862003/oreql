use super::*;

#[test]
fn tsql__sin__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SIN(x)",
    r#"(CallExpression
  (Identifier "SIN")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__cos__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "COS(x)",
    r#"(CallExpression
  (Identifier "COS")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__radians__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "RADIANS(180)",
    r#"(CallExpression
  (Identifier "RADIANS")
  (LParen "(")
  (NumberLiteral
    (Number "180"))
  (RParen ")"))"#
  );
}
