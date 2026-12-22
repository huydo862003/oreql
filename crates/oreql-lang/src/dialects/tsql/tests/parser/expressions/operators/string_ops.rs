use super::*;

/// LEN - T-SQL string length (not LENGTH)

#[test]
fn tsql__operators__len__should_parse() {
  assert_expression!(
    TsqlDialect,
    "LEN(name)",
    r#"(CallExpression
  (Identifier "LEN")
  (LParen "(")
  (Identifier "name")
  (RParen ")"))"#
  );
}
