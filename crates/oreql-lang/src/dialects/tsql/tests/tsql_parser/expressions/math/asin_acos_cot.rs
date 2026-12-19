use super::*;

#[test]
fn tsql__expressions__asin__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ASIN(x)",
    r#"(CallExpression
  (Identifier "ASIN")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__acos__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ACOS(x)",
    r#"(CallExpression
  (Identifier "ACOS")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__cot__should_parse() {
  assert_expression!(
    TsqlDialect,
    "COT(x)",
    r#"(CallExpression
  (Identifier "COT")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}
