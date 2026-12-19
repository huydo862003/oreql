use super::*;

#[test]
fn tsql__expressions__upper__should_parse() {
  assert_expression!(
    TsqlDialect,
    "UPPER(name)",
    r#"(FunctionCall
  (Identifier "UPPER")
  (LParen "(")
  (Identifier "name")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__lower__should_parse() {
  assert_expression!(
    TsqlDialect,
    "LOWER(name)",
    r#"(FunctionCall
  (Identifier "LOWER")
  (LParen "(")
  (Identifier "name")
  (RParen ")"))"#
  );
}
