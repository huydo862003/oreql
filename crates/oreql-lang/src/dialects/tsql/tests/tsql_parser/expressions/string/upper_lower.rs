use super::*;

#[test]
fn tsql__upper__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "UPPER(name)",
    r#"(CallExpression
  (Identifier "UPPER")
  (LParen "(")
  (Identifier "name")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__lower__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "LOWER(name)",
    r#"(CallExpression
  (Identifier "LOWER")
  (LParen "(")
  (Identifier "name")
  (RParen ")"))"#
  );
}
