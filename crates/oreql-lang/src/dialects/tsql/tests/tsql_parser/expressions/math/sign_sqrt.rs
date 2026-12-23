use super::*;

#[test]
fn tsql__sign__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SIGN(val)",
    r#"(CallExpression
  (Identifier "SIGN")
  (LParen "(")
  (Identifier "val")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__sqrt__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SQRT(val)",
    r#"(CallExpression
  (Identifier "SQRT")
  (LParen "(")
  (Identifier "val")
  (RParen ")"))"#
  );
}
